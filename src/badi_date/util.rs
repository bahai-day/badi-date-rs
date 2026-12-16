use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::Tz;

use crate::{statics::*, BadiDateError, BadiMonth, Coordinates};

/// Validate a Badi year, month, and day
pub(crate) fn validate(year: u8, month: BadiMonth, day: u16) -> Result<(), BadiDateError> {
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
    let specifics = u8::try_from(gregorian_year - YEAR_ZERO_IN_GREGORIAN)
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
pub(crate) fn get_number_of_ayyamiha_days(year: u8) -> u16 {
    let specifics = YEAR_SPECIFICS.get(&year);
    if let Some(specifics) = specifics {
        if specifics.leapday {
            5
        } else {
            4
        }
    } else {
        let greg_year: i32 = i32::from(year) + YEAR_ONE_IN_GREGORIAN;
        let is_leap_year = greg_year % 4 == 0 && greg_year % 100 != 0 || greg_year % 400 == 0;
        if is_leap_year {
            5
        } else {
            4
        }
    }
}

/// Computes the sunset occuring on the given local `date` in `tz`
/// Passing `coordinates` as `None` will return `START_OF_DAY_FALLBACK` in `Tz` timezone
pub(crate) fn get_sunset(
    coordinates: &Option<Coordinates>,
    tz: Tz,
    date: NaiveDate,
) -> DateTime<Tz> {
    let fallback = local_datetime(tz, date, START_OF_DAY_FALLBACK);
    let Some(coordinates) = coordinates else {
        return fallback;
    };
    let &Coordinates {
        latitude,
        longitude,
    } = coordinates;
    if !(-66. ..=66.).contains(&latitude) {
        return fallback;
    }
    let Some(solar_coordinates) = sunrise::Coordinates::new(latitude, longitude) else {
        return fallback;
    };
    let Some(sunset) =
        sunrise::SolarDay::new(solar_coordinates, date).event_time(sunrise::SolarEvent::Sunset)
    else {
        return fallback;
    };
    sunset.with_timezone(&tz)
}

// Computes the next sunset after the passed local DateTime
pub(crate) fn get_next_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = get_sunset(coordinates, tz, today);
    if date < sunset {
        return Ok(sunset);
    }
    let tomorrow = today.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
    Ok(get_sunset(coordinates, tz, tomorrow))
}

/// Computes the previous sunset exactly at or before the passed local DateTime
pub(crate) fn get_last_sunset(
    coordinates: &Option<Coordinates>,
    date: DateTime<Tz>,
) -> Result<DateTime<Tz>, BadiDateError> {
    let tz = date.timezone();
    let today = date.date_naive();
    let sunset = get_sunset(coordinates, tz, today);
    if date >= sunset {
        return Ok(sunset);
    }
    let yesterday = today.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
    Ok(get_sunset(coordinates, tz, yesterday))
}

pub(crate) fn month_and_day_from_doy(
    year: u8,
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
pub(crate) fn day_of_year(year: u8, month: &BadiMonth, day: u16) -> u16 {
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
