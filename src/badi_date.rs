//! [`BadiDate`]. As in chrono, a method that produces another type
//! lives in that type's module: `and_time` in `badi_date_time.rs`;
//! `start`, `end`, `sunrise`, `solar_noon` and `midnight` in
//! `badi_moment.rs`; `format` in `format.rs` and `parse_from_str` in
//! `format/read.rs`.

use std::{fmt, str::FromStr};

use jiff::{Span, civil::Date};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    BadiDateError, BadiDateLike, BadiMonth, BadiWeekday,
    badi_year::{LAST_YEAR_SUPPORTED, ayyamiha_days, check_year, naw_ruz, year_and_day_of_year},
};

#[cfg(test)]
mod tests;

/// The day of the year on which Ayyám-i-Há begins: after 18 months of 19
/// days.
const AYYAMIHA_DAY_1: u16 = 18 * 19 + 1;

/// A date in the Badí‘ calendar, with no location: like Jiff's
/// `civil::Date` ("Types" in `docs/design.md`). Sorted in calendar order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialOrd, PartialEq, Serialize)]
pub struct BadiDate {
    year: u16,
    month: BadiMonth,
    day: u16,
    #[serde(skip)]
    day_of_year: u16,
    #[serde(skip)]
    weekday: BadiWeekday,
}

/// The Gregorian day on which the Badí‘ day ends.
fn ends_on(year: u16, day_of_year: u16) -> Date {
    naw_ruz(year)
        .expect("a validated Badí‘ date must have Naw-Rúz in the year table")
        .checked_add(Span::new().days(day_of_year.saturating_sub(1)))
        .expect("a validated Badí‘ date must fit in Jiff's date range")
}

/// Deserializes through [`BadiDate::new`], so the date is checked and `day_of_year` is set
impl<'de> Deserialize<'de> for BadiDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Fields {
            year: u16,
            month: BadiMonth,
            day: u16,
        }
        let Fields { year, month, day } = Fields::deserialize(deserializer)?;
        Self::new(year, month, day).map_err(serde::de::Error::custom)
    }
}

impl BadiDate {
    /// The date `day` `month` `year`. [`BadiDateError::DayInvalid`] if the
    /// month has no such day, and [`BadiDateError::DateNotSupported`]
    /// outside the supported years.
    pub fn new(year: u16, month: BadiMonth, day: u16) -> Result<Self, BadiDateError> {
        check_year(year, LAST_YEAR_SUPPORTED)?;
        let days = month.number_of_days(year)?;
        if !(1..=days).contains(&day) {
            return Err(BadiDateError::DayInvalid {
                month,
                day,
                days_in_month: days,
            });
        }
        let day_of_year = match month {
            BadiMonth::AyyamIHa => AYYAMIHA_DAY_1 - 1 + day,
            BadiMonth::Ala => AYYAMIHA_DAY_1 - 1 + ayyamiha_days(year)? + day,
            month => 19 * (u16::from(month.number()) - 1) + day,
        };
        let weekday = BadiWeekday::from(ends_on(year, day_of_year).weekday());
        Ok(Self {
            year,
            month,
            day,
            day_of_year,
            weekday,
        })
    }

    /// The date from its year and 1-based day of the year (Naw-Rúz is 1),
    /// equivalent to constructing a Jiff `civil::Date` from its day of the year.
    /// [`BadiDateError::DayOfYearInvalid`] past the end of the year, and
    /// [`BadiDateError::DateNotSupported`] outside the supported years.
    pub fn from_day_of_year(year: u16, day_of_year: u16) -> Result<Self, BadiDateError> {
        check_year(year, LAST_YEAR_SUPPORTED)?;
        let ayyamiha = ayyamiha_days(year)?;
        let days_in_year = AYYAMIHA_DAY_1 - 1 + ayyamiha + 19;
        if !(1..=days_in_year).contains(&day_of_year) {
            return Err(BadiDateError::DayOfYearInvalid {
                day_of_year,
                days_in_year,
            });
        }
        let (month, day) = if day_of_year < AYYAMIHA_DAY_1 {
            let month = BadiMonth::try_from(((day_of_year - 1) / 19 + 1) as u8)?;
            (month, (day_of_year - 1) % 19 + 1)
        } else if day_of_year < AYYAMIHA_DAY_1 + ayyamiha {
            (BadiMonth::AyyamIHa, day_of_year - (AYYAMIHA_DAY_1 - 1))
        } else {
            (
                BadiMonth::Ala,
                day_of_year - (AYYAMIHA_DAY_1 - 1 + ayyamiha),
            )
        };
        Self::new(year, month, day)
    }

    /// Walks through the days from this date: forward to the last supported
    /// day, or backward with `rev()` to the first.
    pub fn iter_days(&self) -> BadiDateDaysIterator {
        BadiDateDaysIterator { value: Some(*self) }
    }
}

/// The days from a date, one at a time ([`BadiDate::iter_days`]).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct BadiDateDaysIterator {
    value: Option<BadiDate>,
}

impl Iterator for BadiDateDaysIterator {
    type Item = BadiDate;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.value.take()?;
        self.value = match current.next_day() {
            Ok(next) => Some(next),
            Err(BadiDateError::DateNotSupported) => None,
            Err(error) => {
                unreachable!("only the end of the supported range can stop a day walk: {error}")
            }
        };
        Some(current)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // The days up to the Naw-Rúz after the last supported year.
        let days = self.value.map_or(0, |date| {
            let end = naw_ruz(LAST_YEAR_SUPPORTED + 1)
                .expect("Naw-Rúz after the last supported year must be in the year table");
            i64::from((end - Date::from(date)).get_days())
        });
        let days = usize::try_from(days).expect("the supported day count must fit in usize");
        (days, Some(days))
    }
}

impl ExactSizeIterator for BadiDateDaysIterator {}

impl DoubleEndedIterator for BadiDateDaysIterator {
    fn next_back(&mut self) -> Option<Self::Item> {
        let current = self.value.take()?;
        self.value = match current.previous_day() {
            Ok(previous) => Some(previous),
            Err(BadiDateError::DateNotSupported) => None,
            Err(error) => unreachable!(
                "only the start of the supported range can stop a reverse day walk: {error}"
            ),
        };
        Some(current)
    }
}

impl std::iter::FusedIterator for BadiDateDaysIterator {}

impl BadiDateLike for BadiDate {
    fn date(&self) -> BadiDate {
        *self
    }

    fn with_date(&self, date: BadiDate) -> Result<Self, BadiDateError> {
        Ok(date)
    }

    fn year(&self) -> u16 {
        self.year
    }

    fn month(&self) -> BadiMonth {
        self.month
    }

    fn day(&self) -> u16 {
        self.day
    }

    fn day_of_year(&self) -> u16 {
        self.day_of_year
    }

    fn weekday(&self) -> BadiWeekday {
        self.weekday
    }
}

/// The Gregorian day on which the Badí‘ date ends; it begins at sunset the
/// evening before ("Conversions" in `docs/design.md`).
impl From<BadiDate> for Date {
    fn from(date: BadiDate) -> Self {
        ends_on(date.year, date.day_of_year)
    }
}

/// The Badí‘ date that ends on the Gregorian day. Outside the supported
/// range, [`BadiDateError::DateNotSupported`].
impl TryFrom<Date> for BadiDate {
    type Error = BadiDateError;

    fn try_from(date: Date) -> Result<Self, Self::Error> {
        let days = i64::from((date - naw_ruz(1)?).get_days());
        let (year, day_of_year) = year_and_day_of_year(days)?;
        Self::from_day_of_year(year, day_of_year)
    }
}

#[cfg(feature = "chrono-compat")]
impl From<BadiDate> for chrono::NaiveDate {
    fn from(date: BadiDate) -> Self {
        let date = Date::from(date);
        Self::from_ymd_opt(date.year().into(), date.month() as u32, date.day() as u32)
            .expect("a supported Jiff Gregorian date must be valid in Chrono")
    }
}

#[cfg(feature = "chrono-compat")]
impl TryFrom<chrono::NaiveDate> for BadiDate {
    type Error = BadiDateError;

    fn try_from(date: chrono::NaiveDate) -> Result<Self, Self::Error> {
        use chrono::Datelike;

        let year = i16::try_from(date.year()).map_err(|_| BadiDateError::DateNotSupported)?;
        let date = Date::new(year, date.month() as i8, date.day() as i8)
            .map_err(BadiDateError::from_jiff_range)?;
        Self::try_from(date)
    }
}

impl fmt::Display for BadiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:0>3}-{:0>2}-{:0>2}",
            self.year,
            self.month.number(),
            self.day,
        )
    }
}

/// The number in `part` if it is 1 digit up to `width` digits.
fn digits<T: FromStr>(part: Option<&str>, width: usize) -> Option<T> {
    part.filter(|part| {
        (1..=width).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
    })
    .and_then(|part| part.parse().ok())
}

/// Reads the plain text form that `Display` writes, such as `"183-14-05"`:
/// the year, the month (0 for Ayyám-i-Há) and the day, each from 1 digit up
/// to its width (4, 2, 2). Text in another form is
/// [`BadiDateError::DateTextInvalid`]; a date the calendar doesn't have is
/// the error of [`BadiDate::new`].
impl FromStr for BadiDate {
    type Err = BadiDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.split('-');
        let (Some(year), Some(month), Some(day), None) = (
            digits::<u16>(parts.next(), 4),
            digits::<u8>(parts.next(), 2),
            digits::<u16>(parts.next(), 2),
            parts.next(),
        ) else {
            return Err(BadiDateError::DateTextInvalid(text.to_string()));
        };
        Self::new(year, BadiMonth::try_from(month)?, day)
    }
}
