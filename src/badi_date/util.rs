use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use solar_positioning::{Horizon, Location as SolarLocation, SolarEvents, delta_t};

use crate::{
    BadiDateError, BadiMonth, Coordinates, Location,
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

/// The Badí' year in progress at `date`, and the sunset that began it.
pub(crate) fn get_sunset_of_last_naw_ruz(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<(u16, DateTime<Tz>), BadiDateError> {
    let tz = date.timezone();
    let year = u16::try_from(date.year() - YEAR_ZERO_IN_GREGORIAN)
        .map_err(|_| BadiDateError::DateNotSupported)?;
    for year in [year, year.saturating_sub(1)] {
        let naw_ruz = naw_ruz(year)?;
        let naw_ruz_sunset =
            get_last_sunset(coordinates, local_datetime(tz, naw_ruz, NaiveTime::MIN))?;
        if naw_ruz_sunset <= date {
            return Ok((year, naw_ruz_sunset));
        }
    }
    Err(BadiDateError::DateNotSupported)
}

fn calculation_failed(error: solar_positioning::Error) -> BadiDateError {
    BadiDateError::CalculationFailed(error.to_string())
}

/// The sunset at `location` in the evening of its local `date` ("When a day
/// begins" in `docs/design.md`): the Sun's centre 50′ below a sea-level
/// horizon, from `solar-positioning`. 18:00 on the place's clock instead
/// above 66° north or south, or when the sun does not set that evening.
///
/// The evening runs from noon to noon the next day, so a sunset just after
/// midnight (Fairbanks in June, 00:47) belongs to the evening before, as
/// SunCalc counts a day's sunset from its solar noon.
pub fn get_sunset(location: &Location, date: NaiveDate) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = location.time_zone();
    let fallback = local_datetime(tz, date, START_OF_DAY_FALLBACK);
    let Coordinates {
        latitude,
        longitude,
    } = location.coordinates();
    if !(-66. ..=66.).contains(&latitude) {
        return Ok(fallback);
    }
    let next_date = date.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    let start = julian_day(&local_datetime(tz, date, NOON));
    let end = julian_day(&local_datetime(tz, next_date, NOON));
    let delta_t = delta_t_seconds(start)?;
    let sunset = SolarEvents::new()
        .next_set_from_julian(
            start,
            end,
            SolarLocation {
                latitude,
                longitude,
            },
            delta_t,
            Horizon::SunriseSunset,
        )
        .map_err(calculation_failed)?;
    match sunset {
        Some(sunset) => Ok(from_julian_day(sunset)?.with_timezone(&tz)),
        None => Ok(fallback),
    }
}

/// `get_sunset`, or 18:00 on the clock with no coordinates. Only for
/// `LocalBadiDate`, until it is removed.
fn sunset_or_fallback(
    coordinates: &Option<Coordinates>,
    tz: Tz,
    date: NaiveDate,
) -> Result<DateTime<Tz>, BadiDateError> {
    match coordinates {
        Some(coordinates) => get_sunset(&Location::new(*coordinates, tz), date),
        None => Ok(local_datetime(tz, date, START_OF_DAY_FALLBACK)),
    }
}

// Computes the next sunset after the passed local DateTime
pub(crate) fn get_next_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = sunset_or_fallback(coordinates, tz, today)?;
    if date < sunset {
        return Ok(sunset);
    }
    let tomorrow = today.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    sunset_or_fallback(coordinates, tz, tomorrow)
}

/// Computes the previous sunset exactly at or before the passed local DateTime
pub(crate) fn get_last_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = sunset_or_fallback(coordinates, tz, today)?;
    if date >= sunset {
        return Ok(sunset);
    }
    let yesterday = today.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
    sunset_or_fallback(coordinates, tz, yesterday)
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
        let sunset = get_sunset(&Location::TEHRAN, date)
            .unwrap()
            .with_timezone(&Utc);
        let second = Utc.with_ymd_and_hms(2026, 3, 20, 14, 45, 56).unwrap();
        assert!(
            second <= sunset && sunset < second + chrono::TimeDelta::seconds(1),
            "{sunset}"
        );
        assert_ne!(sunset.nanosecond(), 0, "not rounded");
    }

    // The sun does not set at 65.9° N in late June: the Sun's centre stays
    // above 50′ below the horizon. The day begins at 18:00 on the clock.
    #[test]
    fn no_sunset_begins_at_18_00() {
        let oslo = chrono_tz::Europe::Oslo;
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let near_arctic_circle = Coordinates::new(65.9, 14.0).unwrap();
        let start = get_sunset(&Location::new(near_arctic_circle, oslo), date).unwrap();
        assert_eq!(start, oslo.with_ymd_and_hms(2026, 6, 21, 18, 0, 0).unwrap());
    }

    // Above 66° the day begins at 18:00 even when the sun sets.
    #[test]
    fn above_66_degrees_begins_at_18_00() {
        let oslo = chrono_tz::Europe::Oslo;
        let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
        for latitude in [66.1, -66.1] {
            let place = Coordinates::new(latitude, 14.0).unwrap();
            let start = get_sunset(&Location::new(place, oslo), date).unwrap();
            assert_eq!(start, oslo.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap());
        }
        let at_66 = Coordinates::new(66.0, 14.0).unwrap();
        let sunset = get_sunset(&Location::new(at_66, oslo), date).unwrap();
        assert_ne!(
            sunset,
            oslo.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap()
        );
    }

    // A failure in the astronomy is an error, never a silent 18:00.
    #[test]
    fn sunset_outside_the_astronomy_range_is_err() {
        let date = NaiveDate::from_ymd_opt(7000, 3, 20).unwrap();
        assert!(get_sunset(&Location::TEHRAN, date).is_err());
    }
}
