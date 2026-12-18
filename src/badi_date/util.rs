use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use solar_positioning::{Horizon, Location as SolarLocation, SolarEvents, delta_t};

use crate::{
    BadiDateError, BadiMonth, Coordinates, Location, NaiveBadiDate,
    badi_date::clock_regions::{clock_region, clock_sunrise, clock_time, uses_clock},
    badi_year::ayyamiha_days,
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
    month.validate()?;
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
/// The evening runs from noon to noon the next day, so a sunset just after
/// midnight (a ship at 55° S, 100° W keeping UTC−2, in December, about
/// 01:20) belongs to the evening before, as
/// SunCalc counts a day's sunset from its solar noon.
///
/// A day the location's clock skipped (Samoa, Friday 30 December 2011) has no
/// evening: its sunset is the one before, so the Badí‘ date that would end
/// on it never happens there.
pub fn get_sunset(location: Location, date: NaiveDate) -> Result<DateTime<Tz>, BadiDateError> {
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
    // The evening runs to the next noon the clock shows, across a skipped
    // day.
    let next_date = next_day_shown(tz, date)?;
    let start = noon(tz, date)?;
    let end = noon(tz, next_date)?;
    solar_crossing(location.coordinates(), Crossing::Set, &start, &end)?.ok_or_else(|| {
        BadiDateError::CalculationFailed(format!(
            "no sunset at {latitude}, {longitude} between noon on {date} and noon on {next_date} ({tz})"
        ))
    })
}

/// The sunrise during the Badí‘ `date` at `location`, as badiDate gives it:
/// the real sunrise between the sunsets that begin and end the date. In the
/// regions where the Bahá’ís keep clock times, the clock time
/// (`clock_sunrise`); elsewhere beyond 60° north or south, 06:00 on the
/// location's clock.
pub(crate) fn get_sunrise(
    location: Location,
    date: &NaiveBadiDate,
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
    let begins_on = ending_on
        .pred_opt()
        .ok_or(BadiDateError::DateNotSupported)?;
    let start = get_sunset(location, begins_on)?;
    let end = get_sunset(location, ending_on)?;
    solar_crossing(coordinates, Crossing::Rise, &start, &end)?.ok_or_else(|| {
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

/// Noon on `date` on the clock in `tz`, which must show it once.
fn noon(tz: Tz, date: NaiveDate) -> Result<DateTime<Tz>, BadiDateError> {
    tz.from_local_datetime(&date.and_time(NOON))
        .single()
        .ok_or_else(|| {
            BadiDateError::CalculationFailed(format!("noon on {date} is not one moment in {tz}"))
        })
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
        Ok((BadiMonth::Month(month), day))
    } else if doy < AYYAMIHA_DAY_1 + ayyamiha_days {
        Ok((BadiMonth::AyyamIHa, doy - AYYAMIHA_DAY_0))
    } else {
        let day: u16 = doy - (AYYAMIHA_DAY_0 + ayyamiha_days);
        Ok((BadiMonth::Month(19), day))
    }
}

// Computes the absolute 1-based day of the year given Badi year/month/day
pub(crate) fn day_of_year(year: u16, month: &BadiMonth, day: u16) -> Result<u16, BadiDateError> {
    Ok(match *month {
        BadiMonth::Month(month) => match month.cmp(&19) {
            std::cmp::Ordering::Less => 19 * u16::from(month.saturating_sub(1)) + day,
            _ => AYYAMIHA_DAY_0 + ayyamiha_days(year)? + day,
        },
        BadiMonth::AyyamIHa => AYYAMIHA_DAY_0 + day,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone, Timelike, Utc};

    use super::get_sunset;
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

    // A failure in the astronomy is an error, never a silent 18:00.
    #[test]
    fn sunset_outside_the_astronomy_range_is_err() {
        let date = NaiveDate::from_ymd_opt(7000, 3, 20).unwrap();
        assert!(get_sunset(Location::TEHRAN, date).is_err());
    }
}
