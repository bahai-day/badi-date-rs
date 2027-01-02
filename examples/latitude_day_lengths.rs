//! How latitude changes sunrise, sunset, and day length across summer and winter.
//!
//! Uses `Location::real_sunrise` and `Location::real_sunset`, which return
//! astronomical sunrise and sunset (Sun's centre 50′ below a sea-level horizon)
//! even where the crate otherwise applies a clock region or fixed-time rule.
//!
//! With no arguments it compares 30°, 60° and 66° north. You can also pass
//! latitudes or a range:
//!
//! ```text
//! cargo run --example latitude_day_lengths
//! cargo run --example latitude_day_lengths -- 45 62 70
//! cargo run --example latitude_day_lengths -- --from 58 --to 70 --step 2
//! cargo run --example latitude_day_lengths -- -30 -60 -66 --year 2026
//! cargo run --example latitude_day_lengths -- --help
//! ```
//!
//! Clock times are **local mean solar time** (longitude 0°, read on a
//! Coordinated Universal Time (UTC) clock):
//! solar noon is about 12:00, with no time-zone offset and no daylight saving
//! time (DST), and
//! up to ~17 minutes of equation-of-time difference from true noon.
//! Day and
//! night lengths do not depend on longitude; local clock times shift by the
//! time-zone and DST offsets.

use badi_date::prelude::*;
use jiff::{
    Span, Timestamp, ZonedDateTime,
    civil::{Date, date},
    tz::TimeZone,
};
use solar_positioning::{Horizon, Location as SunLocation, SolarPositions, time::JulianDate};

const DEFAULT_LATITUDES: [f64; 3] = [30.0, 60.0, 66.0];
const DEFAULT_YEAR: i32 = 2027;
const MAX_ROWS: usize = 100;

struct Args {
    latitudes: Vec<f64>,
    year: i32,
}

struct SolsticeDay {
    date: Date,
    sunrise: Option<ZonedDateTime>,
    sunset: Option<ZonedDateTime>,
    day_hours: f64,
}

struct ContinuousSpan {
    hours: f64,
    start: Timestamp,
    end: Timestamp,
}

struct LatitudeSummary {
    latitude: f64,
    summer: SolsticeDay,
    winter: SolsticeDay,
    longest_daylight_run: Option<ContinuousSpan>,
    longest_dark_run: Option<ContinuousSpan>,
}

fn usage() {
    println!(
        "Compare sunrise, sunset, day length, and day-length swing by latitude.

Usage:
  cargo run --example latitude_day_lengths -- [LATITUDES...] [OPTIONS]

Arguments:
  LATITUDES...        One or more latitudes in degrees (between -90 and 90), space- or
                      comma-separated. Positive = north, negative = south.
                      Default: 30 60 66 (when no latitudes or range given).

Options:
  --lat <LIST>        Additional latitudes, comma-separated (repeatable).
  --from <DEG>        Start of a latitude range (requires --to).
  --to <DEG>          End of a latitude range, inclusive (requires --from).
  --step <DEG>        Step for the range (default: 1.0, must be > 0).
  --year <YEAR>       Gregorian year to compute (default: {DEFAULT_YEAR}).
  -h, --help          Show this help."
    );
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut latitudes = Vec::new();
    let mut from = None;
    let mut to = None;
    let mut step = 1.0;
    let mut year = DEFAULT_YEAR;
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                usage();
                return Ok(None);
            }
            "--" => {}
            "--lat" => {
                let value = args.next().ok_or("--lat needs a value")?;
                for part in value.split(',') {
                    let lat = part
                        .trim()
                        .parse::<f64>()
                        .map_err(|_| format!("not a latitude: {part:?}"))?;
                    latitudes.push(lat);
                }
            }
            "--from" => {
                from = Some(
                    args.next()
                        .ok_or("--from needs a value")?
                        .parse::<f64>()
                        .map_err(|_| "bad --from value")?,
                );
            }
            "--to" => {
                to = Some(
                    args.next()
                        .ok_or("--to needs a value")?
                        .parse::<f64>()
                        .map_err(|_| "bad --to value")?,
                );
            }
            "--step" => {
                step = args
                    .next()
                    .ok_or("--step needs a value")?
                    .parse::<f64>()
                    .map_err(|_| "bad --step value")?;
            }
            "--year" => {
                year = args
                    .next()
                    .ok_or("--year needs a value")?
                    .parse::<i32>()
                    .map_err(|_| "bad --year value")?;
            }
            other => {
                for part in other.split(',') {
                    let lat = part
                        .parse::<f64>()
                        .map_err(|_| format!("unrecognized argument {other:?} (try --help)"))?;
                    latitudes.push(lat);
                }
            }
        }
    }

    if from.is_some() || to.is_some() {
        let (mut a, mut b) = match (from, to) {
            (Some(a), Some(b)) => (a, b),
            _ => return Err("--from and --to must be used together".into()),
        };
        if !step.is_finite() || step <= 0.0 {
            return Err("--step must be greater than 0".into());
        }
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        let count = ((b - a) / step).floor() as usize + 1;
        if count > MAX_ROWS {
            return Err(format!(
                "range has {count} rows; keep it to {MAX_ROWS} or fewer (use a larger --step)"
            ));
        }
        for i in 0..count {
            let lat = (a + i as f64 * step).min(b);
            latitudes.push((lat * 1000.0).round() / 1000.0);
        }
    }

    if latitudes.is_empty() {
        latitudes.extend(DEFAULT_LATITUDES);
    }
    let mut unique: Vec<f64> = Vec::new();
    for lat in latitudes {
        if !unique.iter().any(|u| (*u - lat).abs() < 1e-9) {
            unique.push(lat);
        }
    }
    let latitudes = unique;

    for &lat in &latitudes {
        if !lat.is_finite() || lat <= -90.0 || lat >= 90.0 {
            return Err(format!("latitude {lat} is outside (-90, 90) exclusive"));
        }
    }
    if latitudes.len() > MAX_ROWS {
        return Err(format!(
            "too many latitudes ({}); maximum is {MAX_ROWS}",
            latitudes.len()
        ));
    }
    if !(2000..=2999).contains(&year) {
        return Err("year must be between 2000 and 2999".into());
    }
    Ok(Some(Args { latitudes, year }))
}

/// Hours from `t` to `u` (can be fractional).
fn hours_between(t: Timestamp, u: Timestamp) -> f64 {
    u.as_second() as f64 - t.as_second() as f64
}

/// Whether the Sun is above the sunset horizon at `at`.
fn sun_above_horizon(lat: f64, at: Timestamp) -> bool {
    let unix_epoch_jd = 2_440_587.5;
    let days = at.as_second() as f64 / 86_400.0 + f64::from(at.subsec_nanosecond()) / 8.64e13;
    let jd = unix_epoch_jd + days;
    let decimal_year = 2000.0 + (jd - 2_451_545.0) / 365.25;
    let dt = solar_positioning::delta_t::estimate(decimal_year).unwrap_or(69.0);
    let position = SolarPositions::new()
        .at_from_julian(
            JulianDate::new(jd, dt).expect("valid Julian date"),
            SunLocation {
                latitude: lat,
                longitude: 0.0,
            },
            0.0,
            None,
        )
        .expect("valid solar position");
    position.elevation_angle() > Horizon::SunriseSunset.elevation_angle()
}

/// Sunrise and sunset bracketing `day`'s solar noon, and the daylight between them.
/// On a midnight-sun day `day_hours` is 24.0; on a polar-night day it is 0.0.
fn solstice_day(loc: &Location, lat: f64, day: Date) -> Result<SolsticeDay, badi_date::Error> {
    let sunrise = loc.real_sunrise(day)?;
    let sunset = loc.real_sunset(day)?;
    let day_hours = match (&sunrise, &sunset) {
        (Some(r), Some(s)) if s > r => hours_between(r.timestamp(), s.timestamp()) / 3600.0,
        _ => {
            let noon = loc.solar_noon(day)?.timestamp();
            if sun_above_horizon(lat, noon) {
                24.0
            } else {
                0.0
            }
        }
    };
    Ok(SolsticeDay {
        date: day,
        sunrise,
        sunset,
        day_hours,
    })
}

/// Longest stretch of continuous daylight (one sunrise to the next sunset) and
/// continuous darkness (one sunset to the next sunrise) in a 150-day window
/// around the June or December solstice. Only non-trivial runs (> 26 hours) are kept.
fn extreme_runs(
    loc: &Location,
    solstice: Date,
) -> Result<(Option<ContinuousSpan>, Option<ContinuousSpan>), badi_date::Error> {
    let mut rises = Vec::new();
    let mut sets = Vec::new();
    for offset in -60..=60 {
        let d = solstice + Span::new().days(offset);
        if let Some(r) = loc.real_sunrise(d)? {
            rises.push(r.timestamp());
        }
        if let Some(s) = loc.real_sunset(d)? {
            sets.push(s.timestamp());
        }
    }
    rises.sort_by_key(|t: &Timestamp| t.as_second());
    sets.sort_by_key(|t: &Timestamp| t.as_second());

    let mut best_daylight = ContinuousSpan {
        hours: 0.0,
        start: Timestamp::UNIX_EPOCH,
        end: Timestamp::UNIX_EPOCH,
    };
    for &r in &rises {
        if let Some(&s) = sets.iter().find(|&&s| s > r) {
            let h = hours_between(r, s) / 3600.0;
            if h > best_daylight.hours {
                best_daylight = ContinuousSpan {
                    hours: h,
                    start: r,
                    end: s,
                };
            }
        }
    }
    let mut best_dark = ContinuousSpan {
        hours: 0.0,
        start: Timestamp::UNIX_EPOCH,
        end: Timestamp::UNIX_EPOCH,
    };
    for &s in &sets {
        if let Some(&r) = rises.iter().find(|&&r| r > s) {
            let h = hours_between(s, r) / 3600.0;
            if h > best_dark.hours {
                best_dark = ContinuousSpan {
                    hours: h,
                    start: s,
                    end: r,
                };
            }
        }
    }

    let day_run = (best_daylight.hours > 26.0).then_some(best_daylight);
    let night_run = (best_dark.hours > 26.0).then_some(best_dark);
    Ok((day_run, night_run))
}

fn summarize(lat: f64, year: i32) -> Result<LatitudeSummary, badi_date::Error> {
    let loc = Location::new(Coordinates::new(lat, 0.0)?, TimeZone::UTC);
    let (summer_center, winter_center) = if lat >= 0.0 {
        (date(year as i16, 6, 21), date(year as i16, 12, 21))
    } else {
        (date(year as i16, 12, 21), date(year as i16, 6, 21))
    };

    // The exact longest/shortest solstice day falls within a couple of days of June 21 / Dec 21.
    let pick = |center: Date, want_max: bool| -> Result<SolsticeDay, badi_date::Error> {
        let mut best: Option<(SolsticeDay, i64)> = None;
        for offset in -4..=4i64 {
            let d = center + Span::new().days(offset);
            let cand = solstice_day(&loc, lat, d)?;
            let replace = match &best {
                None => true,
                Some((prev, prev_off)) if want_max => {
                    cand.day_hours > prev.day_hours + 1e-9
                        || ((cand.day_hours - prev.day_hours).abs() <= 1e-9
                            && offset.abs() < prev_off.abs())
                }
                Some((prev, prev_off)) => {
                    cand.day_hours < prev.day_hours - 1e-9
                        || ((cand.day_hours - prev.day_hours).abs() <= 1e-9
                            && offset.abs() < prev_off.abs())
                }
            };
            if replace {
                best = Some((cand, offset));
            }
        }
        Ok(best.unwrap().0)
    };

    let summer = pick(summer_center, true)?;
    let winter = pick(winter_center, false)?;
    let (longest_daylight_run, longest_dark_run) =
        if summer.day_hours >= 23.99 || winter.day_hours <= 0.01 {
            let (day_run, _) = extreme_runs(&loc, summer.date)?;
            let (_, night_run) = extreme_runs(&loc, winter.date)?;
            (day_run, night_run)
        } else {
            (None, None)
        };

    Ok(LatitudeSummary {
        latitude: lat,
        summer,
        winter,
        longest_daylight_run,
        longest_dark_run,
    })
}

fn fmt_hm(hours: f64) -> String {
    let total_min = (hours * 60.0).round() as i64;
    format!("{}h {:02}m", total_min / 60, total_min % 60)
}

fn fmt_diff_hm(hours: f64) -> String {
    let mins = (hours * 60.0).round() as i64;
    let sign = if mins < 0 { "-" } else { "+" };
    format!("{sign}{}h {:02}m", mins.abs() / 60, mins.abs() % 60)
}

fn hm_time(z: &ZonedDateTime) -> String {
    format!("{:02}:{:02}", z.hour(), z.minute())
}

fn fmt_day_range(z: &ZonedDateTime) -> String {
    format!(
        "{:02}-{:02} {:02}:{:02}",
        z.month() as u8,
        z.day() as u8,
        z.hour(),
        z.minute()
    )
}

impl SolsticeDay {
    fn label(&self, is_summer: bool) -> (String, String) {
        let date_str = format!(
            "{:02}-{:02}",
            self.date.month() as u8,
            self.date.day() as u8
        );
        let times = match (&self.sunrise, &self.sunset) {
            (Some(r), Some(s)) => format!("{}–{}", hm_time(r), hm_time(s)),
            (None, None) if is_summer && self.day_hours >= 23.99 => "midnight sun".into(),
            (None, None) if !is_summer && self.day_hours <= 0.01 => "polar night".into(),
            (Some(r), None) if self.day_hours >= 23.99 => format!("{}–no set", hm_time(r)),
            (None, Some(s)) if self.day_hours <= 0.01 => format!("no rise–{}", hm_time(s)),
            _ => "see note".into(),
        };
        (date_str, times)
    }
}

fn main() {
    let args = match parse_args() {
        Ok(Some(args)) => args,
        Ok(None) => return,
        Err(e) => {
            eprintln!("Error: {e}\nTry --help for usage.");
            std::process::exit(2);
        }
    };
    if let Err(e) = run(args) {
        eprintln!("Calculation failed: {e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<(), badi_date::Error> {
    let mut summaries = Vec::new();
    for &lat in &args.latitudes {
        summaries.push(summarize(lat, args.year)?);
    }

    println!(
        "Day length and sunrise/sunset by latitude — {year}",
        year = args.year
    );
    println!("Times are local solar time (solar noon ≈ 12:00; no time-zone or DST offsets).");
    println!("Night length = 24h − day length. Day swing = summer day − winter day.\n");

    println!(
        "{:<8} {:<21} {:>11}  {:<21} {:>11} {:>12}",
        "Latitude",
        "Summer (rise–set)",
        "Summer day",
        "Winter (rise–set)",
        "Winter day",
        "Day swing"
    );
    println!("{}", "-".repeat(101));

    for s in &summaries {
        let (sd, st) = s.summer.label(true);
        let (wd, wt) = s.winter.label(false);
        let summer_cell = format!("{sd} {st}");
        let winter_cell = format!("{wd} {wt}");
        let hemi = if s.latitude >= 0.0 { "N" } else { "S" };
        let lat_label = if s.latitude.abs() < 1e-9 {
            "0°".to_string()
        } else {
            format!("{}° {hemi}", s.latitude.abs())
        };
        let swing = s.summer.day_hours - s.winter.day_hours;
        println!(
            "{:<8} {:<21} {:>11}  {:<21} {:>11} {:>12}",
            lat_label,
            summer_cell,
            fmt_hm(s.summer.day_hours),
            winter_cell,
            fmt_hm(s.winter.day_hours),
            fmt_diff_hm(swing)
        );
    }

    let notes: Vec<String> = summaries
        .iter()
        .flat_map(|s| {
            let hemi = if s.latitude >= 0.0 { "N" } else { "S" };
            let name = format!("{}° {hemi}", s.latitude.abs());
            let mut out = Vec::new();
            if let Some(run) = &s.longest_daylight_run {
                let start_z = run.start.to_zoned_datetime(TimeZone::UTC);
                let end_z = run.end.to_zoned_datetime(TimeZone::UTC);
                out.push(format!(
                    "{name}: midnight sun — {days:.2} days of continuous daylight without a sunset ({s1} to {e1}).",
                    days = run.hours / 24.0,
                    s1 = fmt_day_range(&start_z),
                    e1 = fmt_day_range(&end_z)
                ));
            }
            if let Some(run) = &s.longest_dark_run {
                let start_z = run.start.to_zoned_datetime(TimeZone::UTC);
                let end_z = run.end.to_zoned_datetime(TimeZone::UTC);
                out.push(format!(
                    "{name}: polar night — {days:.2} days without a sunrise ({s1} to {e1}).",
                    days = run.hours / 24.0,
                    s1 = fmt_day_range(&start_z),
                    e1 = fmt_day_range(&end_z)
                ));
            }
            out
        })
        .collect();

    if !notes.is_empty() {
        println!("\nPolar-day and polar-night stretches:");
        for note in notes {
            println!("  {note}");
        }
    }

    if summaries.len() <= 8 {
        println!("\nWhat the swing means for daily life:");
        for s in &summaries {
            let hemi = if s.latitude >= 0.0 { "N" } else { "S" };
            let name = if s.latitude.abs() < 1e-9 {
                "Equator (0°)".to_string()
            } else {
                format!("{}° {hemi}", s.latitude.abs())
            };
            let tod = |z: &ZonedDateTime| {
                f64::from(
                    i32::from(z.hour()) * 3600 + i32::from(z.minute()) * 60 + i32::from(z.second()),
                ) / 3600.0
            };
            let shift = match (
                &s.summer.sunrise,
                &s.winter.sunrise,
                &s.summer.sunset,
                &s.winter.sunset,
            ) {
                (Some(sr), Some(wr), Some(ss), Some(ws)) => format!(
                    "sunrise shifts by {} and sunset by {}",
                    fmt_hm((tod(sr) - tod(wr)).abs()),
                    fmt_hm((tod(ss) - tod(ws)).abs())
                ),
                _ => "the sun stops rising or setting for stretches".into(),
            };
            println!(
                "  {name}: day length goes from {} to {} (a {} swing); {shift}.",
                fmt_hm(s.winter.day_hours),
                fmt_hm(s.summer.day_hours),
                fmt_hm(s.summer.day_hours - s.winter.day_hours)
            );
        }
    }

    println!(
        "\nThe further from the equator, the larger the swing — up to 24h days (midnight sun) and 24h nights (polar night).\n\
         Seasons are opposite north and south (northern summer = southern winter); pass negative latitudes to compare.\n\
         Sunrise and sunset change so much at high latitudes that fixed clock times are often used instead.\n\
         (Clock times above are solar time; add your time-zone and DST offsets for wall-clock time.)\n\
         Try: cargo run --example latitude_day_lengths -- --from 55 --to 70 --step 2"
    );

    Ok(())
}
