use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use solar_positioning::{Horizon, Location, SolarEvents, delta_t};

use crate::{BadiDateError, BadiMonth, Coordinates, statics::*};

/// Validate a Badi year, month, and day
pub(crate) fn validate(year: u16, month: BadiMonth, day: u16) -> Result<(), BadiDateError> {
    if !(1..=LAST_YEAR_SUPPORTED).contains(&year) {
        return Err(BadiDateError::DateNotSupported);
    }
    month.validate()?;
    let max_day = month.number_of_days(year);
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

/// Day of March on which Naw-Rúz falls in the given Gregorian year.
fn naw_ruz_day_of_march(gregorian_year: i32) -> u32 {
    let specifics = u16::try_from(gregorian_year - YEAR_ZERO_IN_GREGORIAN)
        .ok()
        .and_then(|badi_year| YEAR_SPECIFICS.get(&badi_year));
    match specifics {
        Some(specifics) if !specifics.naw_ruz_on_march_21 => 20,
        _ => 21,
    }
}

/// Computes the sunset time of the current Badi year exactly at or before the given local datetime.
pub(crate) fn get_sunset_of_last_naw_ruz(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    for gregorian_year in [date.year(), date.year() - 1] {
        let naw_ruz =
            NaiveDate::from_ymd_opt(gregorian_year, 3, naw_ruz_day_of_march(gregorian_year))
                .ok_or(BadiDateError::DateNotSupported)?;
        let naw_ruz_sunset =
            get_last_sunset(coordinates, local_datetime(tz, naw_ruz, NaiveTime::MIN))?;
        if naw_ruz_sunset <= date {
            return Ok(naw_ruz_sunset);
        }
    }
    Err(BadiDateError::DateNotSupported)
}

// Computes the number of days in Ayyám-i-Há of the given Badi (B.E.) year
pub(crate) fn get_number_of_ayyamiha_days(year: u16) -> u16 {
    let specifics = YEAR_SPECIFICS.get(&year);
    if let Some(specifics) = specifics {
        if specifics.leapday { 5 } else { 4 }
    } else {
        let greg_year: i32 = i32::from(year) + YEAR_ONE_IN_GREGORIAN;
        let is_leap_year = greg_year % 4 == 0 && greg_year % 100 != 0 || greg_year % 400 == 0;
        if is_leap_year { 5 } else { 4 }
    }
}

/// Julian day of the Unix epoch, 1970-01-01 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

const SECONDS_PER_DAY: f64 = 86_400.0;

/// The moment as a Julian day, in UT (UTC standing in for UT1).
fn julian_day(moment: &DateTime<Tz>) -> f64 {
    let seconds = moment.timestamp() as f64 + f64::from(moment.timestamp_subsec_nanos()) / 1e9;
    UNIX_EPOCH_JULIAN_DAY + seconds / SECONDS_PER_DAY
}

/// The moment at a Julian day in UT.
fn from_julian_day(julian_day: f64) -> Result<DateTime<Utc>, BadiDateError> {
    let seconds = (julian_day - UNIX_EPOCH_JULIAN_DAY) * SECONDS_PER_DAY;
    let whole = seconds.floor();
    let nanos = ((seconds - whole) * 1e9).clamp(0.0, 999_999_999.0) as u32;
    DateTime::from_timestamp(whole as i64, nanos).ok_or_else(|| {
        BadiDateError::CalculationFailed(format!("Julian day {julian_day} is out of range"))
    })
}

fn calculation_failed(error: solar_positioning::Error) -> BadiDateError {
    BadiDateError::CalculationFailed(error.to_string())
}

/// The sunset on the local `date` in `tz` ("When a day begins" in
/// `docs/design.md`): the Sun's centre 50′ below a sea-level horizon, from
/// `solar-positioning`. 18:00 on the clock instead with no coordinates,
/// above 66° north or south, or when the sun does not set that day.
pub(crate) fn get_sunset(
    coordinates: &Option<Coordinates>,
    tz: Tz,
    date: NaiveDate,
) -> Result<DateTime<Tz>, BadiDateError> {
    let fallback = local_datetime(tz, date, START_OF_DAY_FALLBACK);
    let Some(coordinates) = coordinates else {
        return Ok(fallback);
    };
    let &Coordinates {
        latitude,
        longitude,
    } = coordinates;
    if !(-66. ..=66.).contains(&latitude) {
        return Ok(fallback);
    }
    let next_date = date.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    let start = julian_day(&local_datetime(tz, date, NaiveTime::MIN));
    let end = julian_day(&local_datetime(tz, next_date, NaiveTime::MIN));
    let decimal_year = f64::from(date.year()) + (f64::from(date.ordinal0()) + 0.5) / 365.25;
    let delta_t = delta_t::estimate(decimal_year).map_err(calculation_failed)?;
    let sunset = SolarEvents::new()
        .next_set_from_julian(
            start,
            end,
            Location {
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

// Computes the next sunset after the passed local DateTime
pub(crate) fn get_next_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = get_sunset(coordinates, tz, today)?;
    if date < sunset {
        return Ok(sunset);
    }
    let tomorrow = today.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    get_sunset(coordinates, tz, tomorrow)
}

/// Computes the previous sunset exactly at or before the passed local DateTime
pub(crate) fn get_last_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = get_sunset(coordinates, tz, today)?;
    if date >= sunset {
        return Ok(sunset);
    }
    let yesterday = today.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
    get_sunset(coordinates, tz, yesterday)
}

pub(crate) fn month_and_day_from_doy(
    year: u16,
    doy: u16,
) -> Result<(BadiMonth, u16), BadiDateError> {
    if !(1..=LAST_YEAR_SUPPORTED).contains(&year) {
        return Err(BadiDateError::DateNotSupported);
    }
    let ayyamiha_days = get_number_of_ayyamiha_days(year);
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
pub(crate) fn day_of_year(year: u16, month: &BadiMonth, day: u16) -> u16 {
    match *month {
        BadiMonth::Month(month) => match month.cmp(&19) {
            std::cmp::Ordering::Less => 19 * u16::from(month.saturating_sub(1)) + day,
            _ => {
                let ayyamiha_days = get_number_of_ayyamiha_days(year);
                AYYAMIHA_DAY_0 + ayyamiha_days + day
            }
        },
        BadiMonth::AyyamIHa => AYYAMIHA_DAY_0 + day,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone, Timelike, Utc};
    use chrono_tz::Asia::Tehran;

    use super::get_sunset;
    use crate::Coordinates;

    // "When a day begins" in docs/design.md: Ṭihrán, 20 March 2026,
    // sunset at 14:45:56 Universal Time, not rounded.
    #[test]
    fn tehran_sunset_20_march_2026() {
        let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
        let sunset = get_sunset(&Some(Coordinates::TEHRAN), Tehran, date)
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
        let start = get_sunset(&Some(near_arctic_circle), oslo, date).unwrap();
        assert_eq!(start, oslo.with_ymd_and_hms(2026, 6, 21, 18, 0, 0).unwrap());
    }

    // Above 66° the day begins at 18:00 even when the sun sets.
    #[test]
    fn above_66_degrees_begins_at_18_00() {
        let oslo = chrono_tz::Europe::Oslo;
        let date = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
        for latitude in [66.1, -66.1] {
            let place = Coordinates::new(latitude, 14.0).unwrap();
            let start = get_sunset(&Some(place), oslo, date).unwrap();
            assert_eq!(start, oslo.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap());
        }
        let at_66 = Coordinates::new(66.0, 14.0).unwrap();
        let sunset = get_sunset(&Some(at_66), oslo, date).unwrap();
        assert_ne!(
            sunset,
            oslo.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap()
        );
    }

    // A failure in the astronomy is an error, never a silent 18:00.
    #[test]
    fn sunset_outside_the_astronomy_range_is_err() {
        let date = NaiveDate::from_ymd_opt(7000, 3, 20).unwrap();
        assert!(get_sunset(&Some(Coordinates::TEHRAN), Tehran, date).is_err());
    }
}
