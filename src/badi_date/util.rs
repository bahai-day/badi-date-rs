use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use solar_positioning::{
    Horizon, Location as SolarLocation, SolarEvents, SolarPositions, delta_t, time::JulianDate,
};

use crate::{
    BadiDateError, BadiMonth, Coordinates, Location, NaiveBadiDate,
    badi_date::clock_regions::{clock_region, clock_sunrise, clock_time, uses_clock},
    badi_year::{ayyamiha_days, naw_ruz},
    statics::*,
};

/// Seconds in a day.
const DAY_SECONDS: f64 = 86_400.0;

/// Julian day of the Unix epoch, 1970-01-01 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

/// Julian day of J2000.0, 2000-01-01 12:00.
const J2000: f64 = 2_451_545.0;

/// The moment as a Julian day, in UT (UTC standing in for UT1).
fn julian_day<T: TimeZone>(moment: &DateTime<T>) -> f64 {
    let seconds = moment.timestamp() as f64 + f64::from(moment.timestamp_subsec_nanos()) / 1e9;
    UNIX_EPOCH_JULIAN_DAY + seconds / DAY_SECONDS
}

/// The moment at a Julian day in UT.
fn from_julian_day(julian_day: f64) -> Result<DateTime<Utc>, BadiDateError> {
    let seconds = (julian_day - UNIX_EPOCH_JULIAN_DAY) * DAY_SECONDS;
    let whole = seconds.floor();
    let nanos = ((seconds - whole) * 1e9).clamp(0.0, 999_999_999.0) as u32;
    DateTime::from_timestamp(whole as i64, nanos).ok_or_else(|| {
        BadiDateError::CalculationFailed(format!("Julian day {julian_day} is out of range"))
    })
}

/// ΔT (TT − UT) in seconds at a Julian day in UT, from `solar-positioning`.
/// An error from the start of the year 3000, where its estimate ends.
fn delta_t_seconds(julian_day: f64) -> Result<f64, BadiDateError> {
    let decimal_year = 2000.0 + (julian_day - J2000) / 365.25;
    delta_t::estimate(decimal_year).map_err(calculation_failed)
}

/// Validate a Badi year, month, and day
pub(crate) fn validate(year: u16, month: BadiMonth, day: u16) -> Result<(), BadiDateError> {
    if !(1..=LAST_YEAR_SUPPORTED).contains(&year) {
        return Err(BadiDateError::DateNotSupported);
    }
    let max_day = month.number_of_days(year)?;
    if day < 1 || day > max_day {
        let err = BadiDateError::DayInvalid(month, day, max_day);
        return Err(err);
    }
    Ok(())
}

/// The moment `time` on `date` in `tz`. If a daylight-saving change skips
/// that time, the first valid time after it. Never fails: as a last resort,
/// reads `date` and `time` as UTC.
pub(crate) fn local_datetime(tz: Tz, date: NaiveDate, time: NaiveTime) -> DateTime<Tz> {
    let naive = date.and_time(time);
    (0..=96_i64)
        .find_map(|quarter_hours| {
            let shifted = naive.checked_add_signed(TimeDelta::try_minutes(15 * quarter_hours)?)?;
            tz.from_local_datetime(&shifted).earliest()
        })
        .unwrap_or_else(|| tz.from_utc_datetime(&naive))
}

/// Whether the clock in `tz` shows `date` at all. A zone that moved across
/// the date line skipped a whole day: Samoa's clocks went from Thursday
/// 29 December 2011 to Saturday 31 December.
fn clock_shows(tz: Tz, date: NaiveDate) -> bool {
    !matches!(
        tz.from_local_datetime(&date.and_time(NOON)),
        MappedLocalTime::None
    )
}

/// The first day after `date` that the clock in `tz` shows.
pub(crate) fn next_day_shown(tz: Tz, date: NaiveDate) -> Result<NaiveDate, BadiDateError> {
    let mut next = date.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    while !clock_shows(tz, next) {
        next = next.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    }
    Ok(next)
}

fn calculation_failed(error: solar_positioning::Error) -> BadiDateError {
    BadiDateError::CalculationFailed(error.to_string())
}

/// When the Badí‘ day begins at `location` in the evening of its local
/// `date` ("When a day begins" in `docs/design.md`): sunset, the Sun's
/// centre 50′ below a sea-level horizon, from `solar-positioning`. In the
/// regions where the Bahá’ís keep clock times, as badiDate maps them, the
/// clock time instead; elsewhere beyond 60° north or south, 18:00 on the
/// location's clock.
///
/// The evening runs from the solar noon nearest noon on the clock to the
/// next (`solar_noon`), as SunCalc counts a day's sunset from its solar
/// noon. So a sunset just after midnight (a ship at 55° S, 100° W keeping
/// UTC−2, in December, about 01:20) belongs to the evening before, and on a
/// clock far from the Sun's time (Dhaka on UTC, sunset near 12:00) each
/// evening still has one sunset.
///
/// A day the location's clock skipped (Samoa, Friday 30 December 2011) has no
/// evening: its sunset is the one before, so the Badí‘ date that would end
/// on it never happens there.
///
/// Evenings before 20 March 1844, whose sunset begins 1 Bahá 1 BE, are
/// [`BadiDateError::DateNotSupported`] ("Supported range" in
/// `docs/design.md`).
pub fn get_sunset(location: Location, date: NaiveDate) -> Result<DateTime<Tz>, BadiDateError> {
    // The first evening is the one that begins 1 Bahá 1 BE.
    if Some(date) < naw_ruz(1)?.pred_opt() {
        return Err(BadiDateError::DateNotSupported);
    }
    let tz = location.time_zone();
    if !clock_shows(tz, date) {
        let day_before = date.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
        return get_sunset(location, day_before);
    }
    let Coordinates {
        latitude,
        longitude,
    } = location.coordinates();
    match clock_region(&location.coordinates())? {
        Some(region) if uses_clock(region, date) => return clock_time(region, tz, date),
        None if latitude.abs() > CLOCK_LATITUDE => {
            return Ok(local_datetime(tz, date, START_OF_DAY_FALLBACK));
        }
        _ => {}
    }
    // The evening runs to the solar noon of the next day the clock shows,
    // across a skipped day.
    let next_date = next_day_shown(tz, date)?;
    let start = solar_noon(tz, date, longitude)?;
    let end = solar_noon(tz, next_date, longitude)?;
    sunset_between(location.coordinates(), &start, &end)?.ok_or_else(|| {
        BadiDateError::CalculationFailed(format!(
            "no sunset at {latitude}, {longitude} between the solar noons of {date} and {next_date} ({tz})"
        ))
    })
}

/// The sunrise during the Badí‘ `date` at `location`, as badiDate gives it:
/// the real sunrise between `start` and `end`, the sunsets that begin and
/// end the date. In the regions where the Bahá’ís keep clock times, the
/// clock time (`clock_sunrise`); elsewhere beyond 60° north or south, 06:00
/// on the location's clock.
pub(crate) fn get_sunrise(
    location: Location,
    date: &NaiveBadiDate,
    start: &DateTime<Tz>,
    end: &DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = location.time_zone();
    let coordinates = location.coordinates();
    let ending_on = NaiveDate::from(date.clone());
    match clock_region(&coordinates)? {
        Some(region) => {
            if let Some(sunrise) = clock_sunrise(region, tz, date, ending_on)? {
                return Ok(sunrise);
            }
        }
        None if coordinates.latitude.abs() > CLOCK_LATITUDE => {
            return Ok(local_datetime(tz, ending_on, SUNRISE_FALLBACK));
        }
        None => {}
    }
    solar_crossing(coordinates, Crossing::Rise, start, end)?.ok_or_else(|| {
        BadiDateError::CalculationFailed(format!(
            "no sunrise at {}, {} during {date} ({tz})",
            coordinates.latitude, coordinates.longitude
        ))
    })
}

/// Which crossing of the horizon.
#[derive(Clone, Copy)]
enum Crossing {
    Rise,
    Set,
}

/// The Sun's first rise or set at `coordinates` after `start`, up to and
/// including `end`: its centre 50′ below a sea-level horizon, from
/// `solar-positioning`. On `start`'s clock.
fn solar_crossing(
    coordinates: Coordinates,
    crossing: Crossing,
    start: &DateTime<Tz>,
    end: &DateTime<Tz>,
) -> Result<Option<DateTime<Tz>>, BadiDateError> {
    let start_day = julian_day(start);
    let end_day = julian_day(end);
    let delta_t = delta_t_seconds(start_day)?;
    let location = SolarLocation {
        latitude: coordinates.latitude,
        longitude: coordinates.longitude,
    };
    let events = SolarEvents::new();
    let horizon = Horizon::SunriseSunset;
    let found = match crossing {
        Crossing::Rise => {
            events.next_rise_from_julian(start_day, end_day, location, delta_t, horizon)
        }
        Crossing::Set => {
            events.next_set_from_julian(start_day, end_day, location, delta_t, horizon)
        }
    }
    .map_err(calculation_failed)?;
    found
        .map(|day| Ok(from_julian_day(day)?.with_timezone(&start.timezone())))
        .transpose()
}

/// How far the Sun's centre is above the sunset horizon (50′ below a
/// sea-level horizon), in degrees, at `coordinates` at Julian day
/// `julian_day` (UT): SPA from `solar-positioning`, unrefracted and
/// topocentric, as its sunset search uses.
fn sun_above_horizon(
    coordinates: Coordinates,
    julian_day: f64,
    delta_t: f64,
) -> Result<f64, BadiDateError> {
    let time = JulianDate::new(julian_day, delta_t).map_err(calculation_failed)?;
    let location = SolarLocation {
        latitude: coordinates.latitude,
        longitude: coordinates.longitude,
    };
    let position = SolarPositions::new()
        .at_from_julian(time, location, 0.0, None)
        .map_err(calculation_failed)?;
    Ok(position.elevation_angle() - Horizon::SunriseSunset.elevation_angle())
}

/// How far from the textbook sunset the precise one may be: 20 minutes, as
/// a fraction of a day. The textbook sunset is within 3 minutes of the
/// precise one to 60° north and south, 2015 to 2800.
const GUESS_MARGIN: f64 = 20.0 / 1440.0;

/// The second point of the first straight line: 30 seconds after the
/// guess, as a fraction of a day.
const FIRST_STEP: f64 = 30.0 / DAY_SECONDS;

/// The search stops when a step is shorter than this: 0.01 seconds, as a
/// fraction of a day.
const STEP_PRECISION: f64 = 0.01 / DAY_SECONDS;

/// Straight lines before the search gives up.
const MAX_STEPS: usize = 8;

/// The Sun's first set at `coordinates` after `start`, up to and including
/// `end` (`solar_crossing`). To 60° north and south, from the textbook
/// sunset (`estimated_sunset`) by `sunset_near`; if that finds none in the
/// range, the whole range by `solar_crossing`.
fn sunset_between(
    coordinates: Coordinates,
    start: &DateTime<Tz>,
    end: &DateTime<Tz>,
) -> Result<Option<DateTime<Tz>>, BadiDateError> {
    let from = julian_day(start);
    if coordinates.latitude.abs() <= CLOCK_LATITUDE
        && let Some(guess) = estimated_sunset(coordinates, from - GUESS_MARGIN)
        && let Some(sunset) = sunset_near(coordinates, guess, delta_t_seconds(from)?)?
    {
        let sunset = from_julian_day(sunset)?.with_timezone(&start.timezone());
        if *start < sunset && sunset <= *end {
            return Ok(Some(sunset));
        }
    }
    solar_crossing(coordinates, Crossing::Set, start, end)
}

/// The sunset within 20 minutes of `guess` (Julian day, UT) at
/// `coordinates`: straight lines through the Sun's exact heights
/// (`sun_above_horizon`), each from the last two points to where it
/// crosses the horizon, until a step is under 0.01 seconds. Near sunset the
/// Sun sinks at an almost steady rate, so a few heights are enough.
/// `None` if the Sun is not setting there or the steps do not settle.
fn sunset_near(
    coordinates: Coordinates,
    guess: f64,
    delta_t: f64,
) -> Result<Option<f64>, BadiDateError> {
    let (mut before, mut last) = (guess, guess + FIRST_STEP);
    let mut height_before = sun_above_horizon(coordinates, before, delta_t)?;
    let mut height = sun_above_horizon(coordinates, last, delta_t)?;
    for _ in 0..MAX_STEPS {
        // Setting: the height falls as time goes on.
        let slope = (height - height_before) / (last - before);
        if slope >= 0.0 || !slope.is_finite() {
            return Ok(None);
        }
        let next = last - height / slope;
        if (next - guess).abs() > GUESS_MARGIN {
            return Ok(None);
        }
        if (next - last).abs() < STEP_PRECISION {
            return Ok(Some(next));
        }
        (before, height_before) = (last, height);
        last = next;
        height = sun_above_horizon(coordinates, last, delta_t)?;
    }
    Ok(None)
}

/// The first sunset at `coordinates` from Julian day `from` (UT), by the
/// sunrise equation (https://en.wikipedia.org/wiki/Sunrise_equation, the
/// textbook formula SunCalc uses), with the perihelion's drift against the
/// equinox added: 1.71954° a century, the difference between the Sun's mean
/// longitude and mean anomaly rates in Meeus, "Astronomical Algorithms",
/// 2nd ed., chapter 25. `None` where the Sun does not set.
fn estimated_sunset(coordinates: Coordinates, from: f64) -> Option<f64> {
    let Coordinates {
        latitude,
        longitude,
    } = coordinates;
    let day = (from - J2000).floor();
    // Days in turn until one's sunset is at or after `from`: the first is
    // always before it and the fourth always after.
    (-1..=2)
        .find_map(|offset| {
            let j_star = day + f64::from(offset) - longitude / 360.0;
            let anomaly = (357.5291 + 0.985_600_28 * j_star).rem_euclid(360.0);
            let m = anomaly.to_radians();
            let centre = 1.9148 * m.sin() + 0.02 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin();
            let perihelion = 102.9372 + 1.719_54 / 36_525.0 * j_star;
            let ecliptic_longitude = (anomaly + centre + 180.0 + perihelion).to_radians();
            let transit =
                J2000 + j_star + 0.0053 * m.sin() - 0.0069 * (2.0 * ecliptic_longitude).sin();
            let sin_declination = ecliptic_longitude.sin() * 23.4397_f64.to_radians().sin();
            let cos_declination = (1.0 - sin_declination * sin_declination).sqrt();
            let phi = latitude.to_radians();
            let cos_hour_angle = ((-0.833_f64).to_radians().sin() - phi.sin() * sin_declination)
                / (phi.cos() * cos_declination);
            if !(-1.0..=1.0).contains(&cos_hour_angle) {
                return Some(None);
            }
            let sunset = transit + cos_hour_angle.acos().to_degrees() / 360.0;
            (sunset >= from).then_some(Some(sunset))
        })
        .flatten()
}

/// The mean solar noon at `longitude` nearest to noon on `date` on the
/// clock in `tz`: when the mean Sun crosses the meridian, without the
/// equation of time (within 17 minutes of the true one). Each evening's
/// sunset is looked for from one to the next, as SunCalc counts a day's
/// sunset from its solar noon; the clock only picks which day.
pub(crate) fn solar_noon(
    tz: Tz,
    date: NaiveDate,
    longitude: f64,
) -> Result<DateTime<Tz>, BadiDateError> {
    let clock_noon = julian_day(&local_datetime(tz, date, NOON));
    // J2000 is noon at Greenwich; the meridian at `longitude` sees it
    // `longitude / 360` of a day earlier.
    let days = (clock_noon - J2000 + longitude / 360.0).round();
    Ok(from_julian_day(J2000 + days - longitude / 360.0)?.with_timezone(&tz))
}

/// The last day before `date` that the clock in `tz` shows.
pub(crate) fn previous_day_shown(tz: Tz, date: NaiveDate) -> Result<NaiveDate, BadiDateError> {
    let mut previous = date.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
    while !clock_shows(tz, previous) {
        previous = previous.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
    }
    Ok(previous)
}

pub(crate) fn month_and_day_from_doy(
    year: u16,
    doy: u16,
) -> Result<(BadiMonth, u16), BadiDateError> {
    if !(1..=LAST_YEAR_SUPPORTED).contains(&year) {
        return Err(BadiDateError::DateNotSupported);
    }
    let ayyamiha_days = ayyamiha_days(year)?;
    let days_in_year = AYYAMIHA_DAY_0 + ayyamiha_days + 19;
    if !(1..=days_in_year).contains(&doy) {
        return Err(BadiDateError::DayOfYearInvalid {
            day_of_year: doy,
            days_in_year,
        });
    }
    let doy_0 = doy - 1;
    if doy < AYYAMIHA_DAY_1 {
        let month = (doy_0 / 19 + 1) as u8;
        let day = doy_0 % 19 + 1;
        Ok((BadiMonth::try_from(month)?, day))
    } else if doy < AYYAMIHA_DAY_1 + ayyamiha_days {
        Ok((BadiMonth::AyyamIHa, doy - AYYAMIHA_DAY_0))
    } else {
        let day: u16 = doy - (AYYAMIHA_DAY_0 + ayyamiha_days);
        Ok((BadiMonth::Ala, day))
    }
}

// Computes the absolute 1-based day of the year given Badi year/month/day
pub(crate) fn day_of_year(year: u16, month: &BadiMonth, day: u16) -> Result<u16, BadiDateError> {
    Ok(match *month {
        BadiMonth::AyyamIHa => AYYAMIHA_DAY_0 + day,
        BadiMonth::Ala => AYYAMIHA_DAY_0 + ayyamiha_days(year)? + day,
        month => 19 * u16::from(month.number().saturating_sub(1)) + day,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate, TimeZone, Timelike, Utc};
    use chrono_tz::Tz;

    use super::{
        Crossing, DAY_SECONDS, GUESS_MARGIN, delta_t_seconds, estimated_sunset, get_sunset,
        julian_day, solar_crossing, solar_noon, sun_above_horizon, sunset_between, sunset_near,
    };
    use crate::{Coordinates, Location};

    // "When a day begins" in docs/design.md: Ṭihrán, 20 March 2026,
    // sunset at 14:45:56 Universal Time, not rounded.
    #[test]
    fn tehran_sunset_20_march_2026() {
        let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
        let sunset = get_sunset(Location::TEHRAN, date)
            .unwrap()
            .with_timezone(&Utc);
        let second = Utc.with_ymd_and_hms(2026, 3, 20, 14, 45, 56).unwrap();
        assert!(
            second <= sunset && sunset < second + chrono::TimeDelta::seconds(1),
            "{sunset}"
        );
        assert_ne!(sunset.nanosecond(), 0, "not rounded");
    }

    // Murmansk (69° N) is outside the clock regions but beyond 60°: the
    // day begins at 18:00 on the clock, also when the sun does not set.
    #[test]
    fn no_sunset_begins_at_18_00() {
        let moscow = chrono_tz::Europe::Moscow;
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let murmansk = Coordinates::new(68.9585, 33.0827).unwrap();
        let start = get_sunset(Location::new(murmansk, moscow), date).unwrap();
        assert_eq!(
            start,
            moscow.with_ymd_and_hms(2026, 6, 21, 18, 0, 0).unwrap()
        );
    }

    // Beyond 60° south the day begins at 18:00 even when the sun sets.
    #[test]
    fn far_south_begins_at_18_00() {
        let utc = chrono_tz::UTC;
        let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
        let antarctic_coast = Coordinates::new(-67.0, 14.0).unwrap();
        let start = get_sunset(Location::new(antarctic_coast, utc), date).unwrap();
        assert_eq!(start, utc.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap());
    }

    /// Solar noon at `location`, on each 7th day of `year`, with the
    /// precise sunset from the full search to the next solar noon.
    fn full_search_sunsets(
        year: i32,
        location: Location,
    ) -> impl Iterator<Item = (DateTime<Tz>, DateTime<Tz>)> {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let tz = location.time_zone();
        (0..365).step_by(7).map(move |day| {
            let date = first + chrono::TimeDelta::days(day);
            let longitude = location.coordinates().longitude;
            let start = solar_noon(tz, date, longitude).unwrap();
            let end = solar_noon(tz, date.succ_opt().unwrap(), longitude).unwrap();
            let sunset = solar_crossing(location.coordinates(), Crossing::Set, &start, &end)
                .unwrap()
                .unwrap();
            (start, sunset)
        })
    }

    /// Every 10° of latitude to 60° north and south, every 45° of
    /// longitude, each on the whole-hour zone of its longitude.
    fn grid() -> impl Iterator<Item = Location> {
        (-6..=6).flat_map(|latitude| {
            (-4..4).map(move |step| {
                let longitude = f64::from(step * 45);
                let coordinates = Coordinates::new(f64::from(latitude * 10), longitude).unwrap();
                // Etc/GMT zones count hours west as positive.
                let tz: Tz = format!("Etc/GMT{:+}", -step * 3).parse().unwrap();
                Location::new(coordinates, tz)
            })
        })
    }

    // The textbook sunset lands within a few minutes of the precise one
    // from the table's first year to the end of the crate's range.
    #[test]
    fn estimated_sunset_is_within_minutes() {
        for year in [2015, 2064, 2800] {
            for location in grid() {
                for (start, sunset) in full_search_sunsets(year, location) {
                    let precise = julian_day(&sunset);
                    let guess = estimated_sunset(location.coordinates(), precise - 0.5).unwrap();
                    let minutes = (guess - precise).abs() * 1440.0;
                    assert!(minutes < 4.0, "{location:?} {start}: {minutes} min");
                }
            }
        }
    }

    // The sunset is where the Sun's centre crosses the horizon: above it
    // 20 ms before, below it 20 ms after.
    #[test]
    fn sunset_is_where_the_sun_crosses() {
        let margin = 0.02 / DAY_SECONDS;
        for year in [2015, 2064, 2800] {
            for location in grid() {
                let coordinates = location.coordinates();
                for (start, _) in full_search_sunsets(year, location) {
                    // The search itself, so a point inside a clock region
                    // (60° N, 135° W is in Canada's) is still checked.
                    let end = start + chrono::TimeDelta::days(1);
                    let sunset = sunset_between(coordinates, &start, &end).unwrap().unwrap();
                    let sunset = julian_day(&sunset);
                    let delta_t = delta_t_seconds(sunset).unwrap();
                    let before = sun_above_horizon(coordinates, sunset - margin, delta_t).unwrap();
                    let after = sun_above_horizon(coordinates, sunset + margin, delta_t).unwrap();
                    // Seconds off: the height over its rate of change.
                    let off = 0.02 * (before + after) / (before - after);
                    assert!(before > 0.0 && after < 0.0, "{location:?} {start}: {off} s");
                }
            }
        }
    }

    // To 60° north and south the search from the guess finds every sunset
    // itself, without falling back to the full search.
    #[test]
    fn search_from_the_guess_finds_every_sunset() {
        for year in [2015, 2064, 2800] {
            for location in grid() {
                let coordinates = location.coordinates();
                for (start, sunset) in full_search_sunsets(year, location) {
                    let from = julian_day(&start);
                    let guess = estimated_sunset(coordinates, from - GUESS_MARGIN).unwrap();
                    let found = sunset_near(coordinates, guess, delta_t_seconds(from).unwrap())
                        .unwrap()
                        .unwrap_or_else(|| panic!("{location:?} {start}: none"));
                    let gap = (found - julian_day(&sunset)).abs() * DAY_SECONDS;
                    assert!(gap <= 0.11, "{location:?} {start}: {gap} s");
                }
            }
        }
    }

    // Where the sun does not set, there is no guess.
    #[test]
    fn no_estimate_without_a_sunset() {
        let north_pole = Coordinates::new(89.0, 0.0).unwrap();
        let june = julian_day(&Utc.with_ymd_and_hms(2026, 6, 21, 12, 0, 0).unwrap());
        assert_eq!(estimated_sunset(north_pole, june), None);
    }

    // A failure in the astronomy is an error, never a silent 18:00.
    #[test]
    fn sunset_outside_the_astronomy_range_is_err() {
        let date = NaiveDate::from_ymd_opt(7000, 3, 20).unwrap();
        assert!(get_sunset(Location::TEHRAN, date).is_err());
    }
}
