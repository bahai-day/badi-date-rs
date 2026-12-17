use serde::{Deserialize, Serialize};

use crate::{
    BadiDateError, BadiDateLike, BadiMonth, LAST_YEAR_SUPPORTED,
    badi_year::{days_before_year, year_and_day_of_year},
};

/// Determines resulting day in a returned [`BadiDateLike`][`crate::BadiDateLike`] copy when adding/subtracting [`BadiMonth`]s
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum DayChangeAction {
    /// Take the minimum of `self.day` and number of days in **resulting** [`BadiMonth`]
    #[default]
    Keep,
    /// Change to first day of the **resulting** [`BadiMonth`]
    FirstInMonth,
    /// Change to last day of the **resulting** [`BadiMonth`]
    LastInMonth,
}

/// Provides methods to return a modified copy of a [`BadiDateLike`].
/// Each returns [`BadiDateError::DateNotSupported`] if the result would fall
/// outside the supported years.
pub trait BadiDateOps<T>
where
    T: BadiDateLike,
{
    /// Returns new [`BadiDateLike`] of the next Feast (day 1 of next [`BadiMonth`]; **skips** [`BadiMonth::AyyamIHa`])
    fn next_feast(&self) -> Result<T, BadiDateError>;
    /// Returns new [`BadiDateLike`] of the previous Feast (day 1 of [`BadiMonth::Month`] -- `self.month` is kept if `self.day` > 1), **skips** [`BadiMonth::AyyamIHa`])
    /// If `self.day` == 1, returns `self`.
    fn previous_or_current_feast(&self) -> Result<T, BadiDateError>;
    /// Returns new [`BadiDateLike`] of the previous Feast (day 1 of [`BadiMonth::Month`] -- `self.month` is kept if `self.day` > 1), **skips** [`BadiMonth::AyyamIHa`])
    /// If `self.day` == 1, returns the previous month's Feast.
    fn previous_feast(&self) -> Result<T, BadiDateError>;
    /// Returns new [`BadiDateLike`] of the next Naw Ruz (day 1 of `BadiMonth::Month(1)` of next `year`)
    fn next_naw_ruz(&self) -> Result<T, BadiDateError>;
    /// Returns new [`BadiDateLike`] of the previous Naw Ruz (day 1 of `BadiMonth::Month(1)` -- `self.year` is kept if `self` > current Naw Ruz)
    fn previous_naw_ruz(&self) -> Result<T, BadiDateError>;
    /// Returns new [`BadiDateLike`] with number of days added (subtracted if negative) (increments `month` and `year` accordingly; **includes** [`BadiMonth::AyyamIHa`])
    fn add_days(&self, days: i32) -> Result<T, BadiDateError>;
    /// Add (subtract if months negative) number of `months` to [`BadiDateLike`]
    /// * `day_change_action` - determines the resulting day (see [`DayChangeAction`])
    /// * `skip_ayyamiha` - whether to skip over the "month" of Ayyám-i-Há
    fn add_months(
        &self,
        months: i32,
        day_change_action: DayChangeAction,
        skip_ayyamiha: bool,
    ) -> Result<T, BadiDateError>;
    /// Add (subtract if negative) a number of `years`, keeping the month and
    /// day. 5 Ayyám-i-Há becomes 4 Ayyám-i-Há in a year that has 4.
    fn add_years(&self, years: i32) -> Result<T, BadiDateError>;
    /// Convenience method to goto previous Badi month
    fn previous_month(&self, skip_ayyamiha: bool) -> Result<T, BadiDateError>;
    /// Convenience method to goto next Badi month
    fn next_month(&self, skip_ayyamiha: bool) -> Result<T, BadiDateError>;
    /// Convenience method to goto previous Badi day
    fn previous_day(&self) -> Result<T, BadiDateError>;
    /// Convenience method to goto next Badi day
    fn next_day(&self) -> Result<T, BadiDateError>;
}

/// The year after `year`, if supported
fn next_year(year: u16) -> Result<u16, BadiDateError> {
    year.checked_add(1)
        .filter(|year| *year <= LAST_YEAR_SUPPORTED)
        .ok_or(BadiDateError::DateNotSupported)
}

/// The year before `year`, if supported
fn previous_year(year: u16) -> Result<u16, BadiDateError> {
    year.checked_sub(1)
        .filter(|year| *year >= 1)
        .ok_or(BadiDateError::DateNotSupported)
}

impl<T> BadiDateOps<T> for T
where
    T: BadiDateLike,
{
    fn next_feast(&self) -> Result<T, BadiDateError> {
        self.add_months(1, DayChangeAction::FirstInMonth, true)
    }

    fn previous_feast(&self) -> Result<T, BadiDateError> {
        if self.is_feast() || self.month() == BadiMonth::AyyamIHa {
            self.add_months(-1, DayChangeAction::FirstInMonth, true)
        } else {
            self.with_day(1)
        }
    }

    fn previous_or_current_feast(&self) -> Result<T, BadiDateError> {
        if self.is_feast() {
            Ok(self.clone())
        } else {
            self.previous_feast()
        }
    }

    fn next_day(&self) -> Result<T, BadiDateError> {
        self.add_days(1)
    }

    fn previous_day(&self) -> Result<T, BadiDateError> {
        self.add_days(-1)
    }

    fn next_month(&self, skip_ayyamiha: bool) -> Result<T, BadiDateError> {
        self.add_months(1, DayChangeAction::Keep, skip_ayyamiha)
    }

    fn previous_month(&self, skip_ayyamiha: bool) -> Result<T, BadiDateError> {
        self.add_months(-1, DayChangeAction::Keep, skip_ayyamiha)
    }

    fn add_months(
        &self,
        months: i32,
        day_change_action: DayChangeAction,
        skip_ayyamiha: bool,
    ) -> Result<T, BadiDateError> {
        if months == 0 {
            return Ok(self.clone());
        }
        // Count months from the start of 0 BE: 20 a year (Ayyám-i-Há is the
        // 19th), or 19 when skipping it. Skipping from Ayyám-i-Há, it counts
        // as Mulk going forward and as ‘Alá’ going back.
        let per_year: i64 = if skip_ayyamiha { 19 } else { 20 };
        let index: i64 = match self.month() {
            BadiMonth::Month(month) if month <= 18 => i64::from(month) - 1,
            BadiMonth::AyyamIHa if skip_ayyamiha && months > 0 => 17,
            BadiMonth::AyyamIHa => 18,
            BadiMonth::Month(_) => per_year - 1,
        };
        let count = i64::from(self.year()) * per_year + index + i64::from(months);
        let year = u16::try_from(count.div_euclid(per_year))
            .ok()
            .filter(|year| (1..=LAST_YEAR_SUPPORTED).contains(year))
            .ok_or(BadiDateError::DateNotSupported)?;
        let month = match count.rem_euclid(per_year) {
            index if index < 18 => BadiMonth::Month(index as u8 + 1),
            18 if !skip_ayyamiha => BadiMonth::AyyamIHa,
            _ => BadiMonth::Month(19),
        };
        let length = month.number_of_days(year)?;
        let day = match day_change_action {
            DayChangeAction::Keep => self.day().min(length),
            DayChangeAction::FirstInMonth => 1,
            DayChangeAction::LastInMonth => length,
        };
        self.with_ymd(year, month, day)
    }

    fn add_days(&self, days: i32) -> Result<T, BadiDateError> {
        let count =
            days_before_year(self.year())? + i64::from(self.day_of_year()) - 1 + i64::from(days);
        let (year, day_of_year) = year_and_day_of_year(count)?;
        self.with_year_and_doy(year, day_of_year)
    }

    fn add_years(&self, years: i32) -> Result<T, BadiDateError> {
        let year = u16::try_from(i64::from(self.year()) + i64::from(years))
            .ok()
            .filter(|year| (1..=LAST_YEAR_SUPPORTED).contains(year))
            .ok_or(BadiDateError::DateNotSupported)?;
        let month = self.month();
        let day = self.day().min(month.number_of_days(year)?);
        self.with_ymd(year, month, day)
    }

    fn next_naw_ruz(&self) -> Result<T, BadiDateError> {
        self.with_ymd(next_year(self.year())?, BadiMonth::Month(1), 1)
    }

    fn previous_naw_ruz(&self) -> Result<T, BadiDateError> {
        let year = if self.day_of_year() > 1 {
            self.year()
        } else {
            previous_year(self.year())?
        };
        self.with_ymd(year, BadiMonth::Month(1), 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::{BadiDateError, BadiDateOps, BadiMonth, DayChangeAction, NaiveBadiDate};
    #[test]
    fn test_previous_and_previous_or_current_feast() -> Result<(), BadiDateError> {
        let badi = NaiveBadiDate::new(181, BadiMonth::Month(19), 2)?;
        let badi = badi.previous_feast()?;
        assert_eq!(badi, NaiveBadiDate::new(181, BadiMonth::Month(19), 1)?);
        let badi = badi.previous_feast()?;
        assert_eq!(badi, NaiveBadiDate::new(181, BadiMonth::Month(18), 1)?);

        let badi = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 2)?;
        assert_eq!(
            badi.previous_feast()?,
            NaiveBadiDate::new(181, BadiMonth::Month(18), 1)?
        );
        assert_eq!(
            badi.previous_or_current_feast()?,
            NaiveBadiDate::new(181, BadiMonth::Month(18), 1)?
        );

        let badi = NaiveBadiDate::new(181, BadiMonth::Month(18), 1)?;
        assert_eq!(
            badi.previous_feast()?,
            NaiveBadiDate::new(181, BadiMonth::Month(17), 1)?
        );
        assert_eq!(
            badi.previous_or_current_feast()?,
            NaiveBadiDate::new(181, BadiMonth::Month(18), 1)?
        );
        Ok(())
    }

    #[test]
    fn add_subtract_next_previous() -> Result<(), BadiDateError> {
        let badi = NaiveBadiDate::new(181, BadiMonth::Month(1), 2)?;
        assert_eq!(
            badi.next_day()?,
            NaiveBadiDate::new(181, BadiMonth::Month(1), 3)?
        );
        assert_eq!(
            badi.add_days(-2)?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 19)?
        );
        assert_eq!(badi.add_days(-2)?.add_days(2)?, badi);
        assert_eq!(
            badi.add_days(-21)?,
            NaiveBadiDate::new(180, BadiMonth::AyyamIHa, 4)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::AyyamIHa, 4)?.add_days(1)?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 1)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 19)?.add_days(5)?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 1)?
        );
        assert_eq!(
            badi.next_month(true)?,
            NaiveBadiDate::new(181, BadiMonth::Month(2), 2)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.next_month(true)?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 17)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.next_month(false)?,
            NaiveBadiDate::new(180, BadiMonth::AyyamIHa, 4)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.add_months(
                2,
                DayChangeAction::Keep,
                false
            )?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 17)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.add_months(
                2,
                DayChangeAction::Keep,
                true
            )?,
            NaiveBadiDate::new(181, BadiMonth::Month(1), 17)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.next_feast()?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 1)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 1)?.next_feast()?,
            NaiveBadiDate::new(180, BadiMonth::Month(19), 1)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?.previous_feast()?,
            NaiveBadiDate::new(180, BadiMonth::Month(18), 1)?
        );
        assert_eq!(
            NaiveBadiDate::new(180, BadiMonth::Month(18), 17)?
                .previous_feast()?
                .previous_feast()?,
            NaiveBadiDate::new(180, BadiMonth::Month(17), 1)?
        );
        Ok(())
    }
}
