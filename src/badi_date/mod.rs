mod badi_month;
pub use badi_month::BadiMonth;

mod badi_cycle;
pub use badi_cycle::BadiCycle;

mod year_name;
pub use year_name::YearName;

mod badi_weekday;
pub use badi_weekday::BadiWeekday;

mod names;

mod badi_date_like;
pub use badi_date_like::*;

mod clock_regions;

mod zone_locations;

mod coordinates;
pub use coordinates::*;

mod location;
pub use location::Location;

mod badi_date_time;
pub use badi_date_time::BadiDateTime;

mod naive_badi_date_time;
pub use naive_badi_date_time::NaiveBadiDateTime;

mod badi_date_ops;
pub use badi_date_ops::*;

use serde::{Deserialize, Deserializer, Serialize};

pub(crate) mod util;
pub use util::get_sunset;

use crate::{
    BadiDateError, LAST_YEAR_SUPPORTED,
    badi_year::{naw_ruz, year_and_day_of_year},
};
use util::*;

use std::fmt;

use chrono::{Datelike, Days, NaiveDate};

/// A structure that holds a date in the Badí‘ (Bahá’í) calendar without time zone or location info
#[derive(Clone, Debug, Eq, Hash, Ord, PartialOrd, PartialEq, Serialize)]
pub struct NaiveBadiDate {
    year: u16,
    month: BadiMonth,
    day: u16,
    #[serde(skip)]
    day_of_year: u16,
    #[serde(skip)]
    weekday: BadiWeekday,
}

/// The Gregorian day on which the Badí‘ day ends.
fn ends_on(year: u16, day_of_year: u16) -> Result<NaiveDate, BadiDateError> {
    naw_ruz(year)?
        .checked_add_days(Days::new(u64::from(day_of_year.saturating_sub(1))))
        .ok_or(BadiDateError::DateNotSupported)
}

/// Deserializes through [`NaiveBadiDate::new`], so the date is checked and `day_of_year` is set
impl<'de> Deserialize<'de> for NaiveBadiDate {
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

impl NaiveBadiDate {
    /// Create a new [`NaiveBadiDate`] given day, [`BadiMonth`], and year; checks for validity
    pub fn new(year: u16, month: BadiMonth, day: u16) -> Result<Self, BadiDateError> {
        validate(year, month, day)?;
        let day_of_year = day_of_year(year, &month, day)?;
        let weekday = BadiWeekday::from(ends_on(year, day_of_year)?.weekday());
        Ok(Self {
            year,
            month,
            day,
            day_of_year,
            weekday,
        })
    }

    /// Walks through the days from this date, like chrono's
    /// `NaiveDate::iter_days`: forward to the last supported day, or
    /// backward with `rev()` to the first.
    pub fn iter_days(&self) -> NaiveBadiDateDaysIterator {
        NaiveBadiDateDaysIterator {
            value: Some(self.clone()),
        }
    }
}

/// The days from a date, one at a time ([`NaiveBadiDate::iter_days`]).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NaiveBadiDateDaysIterator {
    value: Option<NaiveBadiDate>,
}

impl Iterator for NaiveBadiDateDaysIterator {
    type Item = NaiveBadiDate;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.value.take()?;
        self.value = current.next_day().ok();
        Some(current)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // The days up to the Naw-Rúz after the last supported year. That
        // Naw-Rúz is always in the year table, so the fallback is never
        // reached.
        let days = self.value.clone().map_or(0, |date| {
            naw_ruz(LAST_YEAR_SUPPORTED + 1)
                .map_or(0, |end| (end - NaiveDate::from(date)).num_days())
        });
        let days = usize::try_from(days).unwrap_or(0);
        (days, Some(days))
    }
}

impl ExactSizeIterator for NaiveBadiDateDaysIterator {}

impl DoubleEndedIterator for NaiveBadiDateDaysIterator {
    fn next_back(&mut self) -> Option<Self::Item> {
        let current = self.value.take()?;
        self.value = current.previous_day().ok();
        Some(current)
    }
}

impl std::iter::FusedIterator for NaiveBadiDateDaysIterator {}

impl BadiDateLike for NaiveBadiDate {
    fn date(&self) -> NaiveBadiDate {
        self.clone()
    }

    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError> {
        Ok(date)
    }
}

/// The Gregorian day on which the Badí‘ date ends; it begins at sunset the
/// evening before ("Conversions" in `docs/design.md`).
impl From<NaiveBadiDate> for NaiveDate {
    fn from(date: NaiveBadiDate) -> Self {
        // A `NaiveBadiDate` is always in the supported range, so this always
        // succeeds; the fallback is never reached.
        ends_on(date.year, date.day_of_year).unwrap_or(NaiveDate::MIN)
    }
}

/// The Badí‘ date that ends on the Gregorian day. Outside the supported
/// range, [`BadiDateError::DateNotSupported`].
impl TryFrom<NaiveDate> for NaiveBadiDate {
    type Error = BadiDateError;

    fn try_from(date: NaiveDate) -> Result<Self, Self::Error> {
        let (year, day_of_year) = year_and_day_of_year((date - naw_ruz(1)?).num_days())?;
        let (month, day) = month_and_day_from_doy(year, day_of_year)?;
        Self::new(year, month, day)
    }
}

impl fmt::Display for NaiveBadiDate {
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
