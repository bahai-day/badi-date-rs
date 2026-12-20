//! Day length, by default through the Fast of 2026 (2–20 March; Naw-Rúz
//! 21 March), from the same sunrise and sunset search the crate uses
//! (`solar-positioning`, `Horizon::SunriseSunset`), against 06:00–18:00 on
//! each place's real clock.
//! Run: `cargo run --example daylength -- OUT.tsv [places|sweep] [FIRST DAYS]`:
//! named places, or every 2° of latitude; from FIRST (YYYY-MM-DD) for DAYS
//! days. Writes the full table to OUT.tsv and prints a summary per place.

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use solar_positioning::{
    Horizon, Location, SolarEvents, SolarPositions, delta_t, time::JulianDate,
};

fn jd(t: DateTime<Utc>) -> f64 {
    t.timestamp() as f64 / 86_400.0 + 2_440_587.5
}

fn from_jd(day: f64) -> DateTime<Utc> {
    DateTime::from_timestamp(((day - 2_440_587.5) * 86_400.0).round() as i64, 0).unwrap()
}

fn local(tz: Tz, date: NaiveDate, h: u32) -> DateTime<Utc> {
    tz.from_local_datetime(&date.and_time(NaiveTime::from_hms_opt(h, 0, 0).unwrap()))
        .earliest()
        .unwrap()
        .with_timezone(&Utc)
}

fn hm(minutes: i64) -> String {
    let sign = if minutes < 0 { "-" } else { "+" };
    format!("{sign}{}:{:02}", minutes.abs() / 60, minutes.abs() % 60)
}

enum Day {
    Normal { rise: f64, set: f64 },
    RiseOnly(f64),
    SetOnly(f64),
    Up,
    Down,
}

fn main() {
    let out = std::env::args().nth(1).expect("output path");
    // With a second argument `sweep`: every 2° of latitude, north and south,
    // on the Greenwich meridian with UTC, a clock that keeps to the sun.
    let sweep: Vec<(String, f64, f64, Tz)> = (0..=90)
        .step_by(2)
        .map(f64::from)
        .chain((2..=90).step_by(2).map(|l: i32| -f64::from(l)))
        .map(|l| (format!("{l}°"), l, 0.0, chrono_tz::UTC))
        .collect();
    let named: [(&str, f64, f64, Tz); 20] = [
        ("Quito", -0.18, -78.47, chrono_tz::America::Guayaquil),
        ("Ṭihrán", 35.69, 51.39, chrono_tz::Asia::Tehran),
        ("London", 51.51, -0.13, chrono_tz::Europe::London),
        ("Edinburgh", 55.95, -3.19, chrono_tz::Europe::London),
        ("Oslo", 59.91, 10.75, chrono_tz::Europe::Oslo),
        ("Helsinki", 60.17, 24.94, chrono_tz::Europe::Helsinki),
        ("Anchorage", 61.22, -149.90, chrono_tz::America::Anchorage),
        ("Reykjavík", 64.15, -21.94, chrono_tz::Atlantic::Reykjavik),
        ("Fairbanks", 64.84, -147.72, chrono_tz::America::Anchorage),
        ("Tromsø", 69.65, 18.96, chrono_tz::Europe::Oslo),
        (
            "Longyearbyen",
            78.22,
            15.63,
            chrono_tz::Arctic::Longyearbyen,
        ),
        ("Alert", 82.50, -62.35, chrono_tz::America::Iqaluit),
        ("North Pole", 90.0, 0.0, chrono_tz::UTC),
        ("Cape Town", -33.92, 18.42, chrono_tz::Africa::Johannesburg),
        ("Dunedin", -45.87, 170.50, chrono_tz::Pacific::Auckland),
        (
            "Ushuaia",
            -54.80,
            -68.30,
            chrono_tz::America::Argentina::Ushuaia,
        ),
        ("Orcadas", -60.74, -44.74, chrono_tz::Etc::GMTPlus3),
        ("Rothera", -67.57, -68.13, chrono_tz::Antarctica::Rothera),
        ("McMurdo", -77.85, 166.67, chrono_tz::Antarctica::McMurdo),
        ("South Pole", -90.0, 0.0, chrono_tz::Antarctica::McMurdo),
    ];
    let places: Vec<(String, f64, f64, Tz)> = if std::env::args().nth(2).as_deref() == Some("sweep")
    {
        sweep
    } else {
        named
            .iter()
            .map(|(n, a, o, t)| (n.to_string(), *a, *o, *t))
            .collect()
    };
    let events = SolarEvents::new();
    let horizon = Horizon::SunriseSunset;
    let first = std::env::args()
        .nth(3)
        .map_or(NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(), |s| {
            s.parse().unwrap()
        });
    let days: i64 = std::env::args().nth(4).map_or(19, |s| s.parse().unwrap());
    let mut table = String::from(
        "place\tlatitude\tdate\tsunrise\tsunset\tlength\tlength-12h\tsunrise-06:00\tsunset-18:00\n",
    );
    println!("place\tlat\tlength first day\tlength last day\tsunrise−06:00\tsunset−18:00");
    for (name, latitude, longitude, tz) in places {
        let location = Location {
            latitude,
            longitude,
        };
        let mut lengths = Vec::new();
        let (mut rise_gaps, mut set_gaps) = (Vec::new(), Vec::new());
        for n in 0..days {
            let date = first + Duration::days(n);
            let year = f64::from(date.year()) + f64::from(date.ordinal0()) / 365.0;
            let dt = delta_t::estimate(year).unwrap();
            let start = jd(local(tz, date, 0));
            let end = jd(local(tz, date + Duration::days(1), 0));
            let rise = events
                .next_rise_from_julian(start, end, location, dt, horizon)
                .unwrap();
            let day = match rise {
                Some(rise) => {
                    match events
                        .next_set_from_julian(rise, rise + 1.0, location, dt, horizon)
                        .unwrap()
                    {
                        Some(set) => Day::Normal { rise, set },
                        None => Day::RiseOnly(rise),
                    }
                }
                None if let Some(set) = events
                    .next_set_from_julian(start, end, location, dt, horizon)
                    .unwrap() =>
                {
                    Day::SetOnly(set)
                }
                None => {
                    let noon = jd(local(tz, date, 12));
                    let p = SolarPositions::new()
                        .at_from_julian(JulianDate::new(noon, dt).unwrap(), location, 0.0, None)
                        .unwrap();
                    if p.elevation_angle() > horizon.elevation_angle() {
                        Day::Up
                    } else {
                        Day::Down
                    }
                }
            };
            let line = match day {
                Day::Normal { rise, set } => {
                    let length = ((set - rise) * 1440.0).round() as i64;
                    let rise_gap = ((rise - jd(local(tz, date, 6))) * 1440.0).round() as i64;
                    let set_gap = ((set - jd(local(tz, date, 18))) * 1440.0).round() as i64;
                    lengths.push(length);
                    rise_gaps.push(rise_gap);
                    set_gaps.push(set_gap);
                    format!(
                        "{}\t{}\t{}h{:02}\t{}\t{}\t{}",
                        from_jd(rise).with_timezone(&tz).format("%H:%M %Z"),
                        from_jd(set).with_timezone(&tz).format("%d %H:%M %Z"),
                        length / 60,
                        length % 60,
                        hm(length - 720),
                        hm(rise_gap),
                        hm(set_gap)
                    )
                }
                Day::RiseOnly(rise) => {
                    lengths.push(1440);
                    let at = from_jd(rise).with_timezone(&tz).format("%H:%M %Z");
                    format!("{at}\t-\trises, no sunset for months\t\t\t")
                }
                Day::SetOnly(set) => {
                    lengths.push(((set - start) * 1440.0).round() as i64);
                    let at = from_jd(set).with_timezone(&tz).format("%H:%M %Z");
                    format!("-\t{at}\tsets, after months up\t\t\t")
                }
                Day::Up => {
                    lengths.push(1440);
                    "-\t-\tsun up all day\t\t\t".into()
                }
                Day::Down => {
                    lengths.push(0);
                    "-\t-\tsun down all day\t\t\t".into()
                }
            };
            table.push_str(&format!("{name}\t{latitude}\t{date}\t{line}\n"));
        }
        let len = |m: i64| format!("{}h{:02}", m / 60, m % 60);
        let range = |v: &[i64]| match (v.iter().min(), v.iter().max()) {
            (Some(a), Some(b)) => format!("{} to {}", hm(*a), hm(*b)),
            _ => "-".into(),
        };
        println!(
            "{name}\t{latitude}\t{}\t{}\t{}\t{}",
            len(lengths[0]),
            len(lengths[lengths.len() - 1]),
            range(&rise_gaps),
            range(&set_gaps)
        );
    }
    std::fs::write(out, table).unwrap();
}
