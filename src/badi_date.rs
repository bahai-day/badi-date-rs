//! [`BadiDate`]. A method that produces another type lives in that type's
//! module: `and_time` in `badi_date_time.rs`;
//! `start`, `end`, `sunrise`, `solar_noon` and `standard_midnight` in
//! `badi_moment.rs`; `format` in `format.rs` and `parse_from_str` in
//! `format/read.rs`.

use std::{fmt, str::FromStr};

use jiff::{Span, civil::Date};
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    BadiArithmetic, BadiDateError, BadiDateLike, BadiMonth, BadiWeekday,
    badi_year::{
        LAST_YEAR_SUPPORTED, ayyamiha_days, ayyamiha_days_in, days_to_naw_ruz, naw_ruz,
        year_and_day_of_year,
    },
};

#[cfg(test)]
mod tests;

/// The day of the year on which Ayyám-i-Há begins: after 18 months of 19
/// days.
const AYYAMIHA_DAY_1: u16 = 18 * 19 + 1;

/// A calendar date in the Badí‘ calendar, without a time of day or location.
///
/// This is the Badí‘ counterpart to [`jiff::civil::Date`]. Values are ordered
/// chronologically. See also [`BadiDateTime`](crate::BadiDateTime) (date +
/// wall-clock time) and [`BadiMoment`](crate::BadiMoment) (exact instant at a
/// [`Location`](crate::Location)).
///
/// # Formatting and parsing
///
/// `Display` formats a date as `YYY-MM-DD` (zero-padded, with `00` for
/// Ayyám-i-Há), such as `"183-14-05"`. `FromStr` parses the same format, and
/// with the `serde` feature, serde saves and reads it. For other saved forms,
/// see the `badi_date::serde` module.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialOrd, PartialEq)]
pub struct BadiDate {
    year: u16,
    month: BadiMonth,
    day: u16,
    day_of_year: u16,
    weekday: BadiWeekday,
}

/// The Gregorian day on which the Badí‘ day ends.
fn ends_on(year: u16, day_of_year: u16) -> Date {
    naw_ruz(year)
        .expect("a validated Badí‘ date must have Naw-Rúz in the year table")
        .checked_add(Span::new().days(day_of_year.saturating_sub(1)))
        .expect("a validated Badí‘ date must fit in Jiff's date range")
}

/// Saved as [`text`](crate::serde::text).
#[cfg(feature = "serde")]
impl Serialize for BadiDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::serde::text::serialize(self, serializer)
    }
}

/// Read as [`text`](crate::serde::text).
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for BadiDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::serde::text::deserialize(deserializer)
    }
}

impl BadiDate {
    /// Creates a Badí‘ date from a year (1–1155 BE), month, and day.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNotSupported`] if `year` is outside 1–1155 BE.
    /// - [`BadiDateError::DayInvalid`] if `day` is outside `1..=19` (or
    ///   `1..=4` / `1..=5` for [`BadiMonth::AyyamIHa`]).
    pub fn new(year: u16, month: BadiMonth, day: u16) -> Result<Self, BadiDateError> {
        let days_in_month = month.number_of_days(year)?;
        Self::checked(year, month, day).ok_or(BadiDateError::DayInvalid {
            month,
            day,
            days_in_month,
        })
    }

    /// Returns Naw-Rúz (1 Bahá), the first day of `year` (1–1155 BE).
    ///
    /// For the other Holy Days, see
    /// [`BahaiHolyDay::badi_date`](crate::BahaiHolyDay::badi_date).
    ///
    /// ```
    /// use badi_date::{BadiDate, BadiMonth};
    ///
    /// assert_eq!(BadiDate::naw_ruz(183)?, BadiDate::new(183, BadiMonth::Baha, 1)?);
    /// # Ok::<(), badi_date::BadiDateError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if `year` is outside 1–1155 BE.
    pub fn naw_ruz(year: u16) -> Result<Self, BadiDateError> {
        Self::new(year, BadiMonth::Baha, 1)
    }

    /// Returns a day of Ayyám-i-Há in `year` (1–1155 BE). `day` is `1..=4`,
    /// or `1..=5` in a year that has 5.
    ///
    /// ```
    /// use badi_date::{BadiDate, BadiMonth};
    ///
    /// assert_eq!(BadiDate::ayyamiha(182, 5)?, BadiDate::new(182, BadiMonth::AyyamIHa, 5)?);
    /// # Ok::<(), badi_date::BadiDateError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Same as [`Self::new`].
    pub fn ayyamiha(year: u16, day: u16) -> Result<Self, BadiDateError> {
        Self::new(year, BadiMonth::AyyamIHa, day)
    }

    /// Creates a Badí‘ date from fixed values in your code. For values that
    /// might be invalid, such as user input, use [`Self::new`].
    ///
    /// ```
    /// use badi_date::{BadiDate, BadiMonth};
    ///
    /// const START: BadiDate = BadiDate::constant(181, BadiMonth::Baha, 1);
    /// ```
    ///
    /// In a `const`, an invalid date does not compile. Bahá has 19 days:
    ///
    /// ```compile_fail,E0080
    /// use badi_date::{BadiDate, BadiMonth};
    ///
    /// const START: BadiDate = BadiDate::constant(181, BadiMonth::Baha, 20);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics when [`BadiDate::new`] would return an error.
    pub const fn constant(year: u16, month: BadiMonth, day: u16) -> Self {
        match Self::checked(year, month, day) {
            Some(date) => date,
            None => panic!("invalid date"),
        }
    }

    /// The date with its day of the year and weekday, or `None` if the year
    /// is not supported or the day is not in the month. `const`, for
    /// [`Self::new`] and [`Self::constant`] to share.
    const fn checked(year: u16, month: BadiMonth, day: u16) -> Option<Self> {
        if year == 0 || year > LAST_YEAR_SUPPORTED || day == 0 || day > month.days_in(year) {
            return None;
        }
        let days_before_month = match month {
            BadiMonth::AyyamIHa => AYYAMIHA_DAY_1 - 1,
            BadiMonth::Ala => AYYAMIHA_DAY_1 - 1 + ayyamiha_days_in(year),
            month => 19 * (month.number() as u16 - 1),
        };
        let day_of_year = days_before_month + day;
        // 1 Bahá 1 BE ended on 21 March 1844, a Thursday: Istijlál.
        let days_after_first = days_to_naw_ruz(year) + day_of_year as i64 - 1;
        let weekday = (BadiWeekday::Istijlal.number() as i64 - 1 + days_after_first) % 7;
        Some(Self {
            year,
            month,
            day,
            day_of_year,
            weekday: BadiWeekday::ALL[weekday as usize],
        })
    }

    /// Creates a Badí‘ date from a year (1–1155 BE) and 1-based day of the
    /// year, where Naw-Rúz (1 Bahá) is day `1`.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNotSupported`] if `year` is outside 1–1155 BE.
    /// - [`BadiDateError::DayOfYearInvalid`] if `day_of_year` is `0` or past
    ///   the last day of `year` (`365` or `366`).
    pub fn from_day_of_year(year: u16, day_of_year: u16) -> Result<Self, BadiDateError> {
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

    /// Returns an iterator over consecutive days starting from this date.
    ///
    /// Iterating forward stops at the last supported date (19 ‘Alá’ 1155 BE).
    /// Call `.rev()` to iterate backward to 1 Bahá 1 BE.
    pub fn iter_days(&self) -> BadiDateDaysIterator {
        BadiDateDaysIterator { value: Some(*self) }
    }
}

/// An iterator over consecutive [`BadiDate`] values, created by
/// [`BadiDate::iter_days`].
///
/// Implements [`DoubleEndedIterator`] and [`FusedIterator`](std::iter::FusedIterator),
/// so `.rev()` walks backward through the calendar. Does not implement
/// `ExactSizeIterator` because the number of remaining days depends on
/// whether it is iterated forward or backward.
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
}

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

    fn checked_add<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, BadiDateError> {
        let amount = amount.into();
        amount
            .move_date(*self)?
            .plus_days(amount.whole_days_of_time()?)
    }

    fn checked_add_gregorian<A: Into<BadiArithmetic>>(
        &self,
        amount: A,
    ) -> Result<Self, BadiDateError> {
        amount
            .into()
            .move_gregorian_date(Date::from(*self))?
            .try_into()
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
/// evening before.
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
        use crate::error::InRange;
        use chrono::Datelike;

        let year = i16::try_from(date.year()).map_err(|_| BadiDateError::DateNotSupported)?;
        let date = Date::new(year, date.month() as i8, date.day() as i8).in_range()?;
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
pub(crate) fn digits<T: FromStr>(part: Option<&str>, width: usize) -> Option<T> {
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
