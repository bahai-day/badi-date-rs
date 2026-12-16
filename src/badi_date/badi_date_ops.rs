use serde::{Deserialize, Serialize};

use crate::{BadiDateError, BadiDateLike, BadiMonth, LAST_YEAR_SUPPORTED};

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
        // Longer than the whole supported range: fail at once, without
        // working out every year on the way.
        if months.unsigned_abs() > u32::from(LAST_YEAR_SUPPORTED) * 20 {
            return Err(BadiDateError::DateNotSupported);
        }
        let positive = months > 0;
        let mut day = self.day();
        let mut month = self.month();
        let mut year = self.year();
        for _ in 0..months.unsigned_abs() {
            if positive {
                match month.next() {
                    Some(BadiMonth::AyyamIHa) if skip_ayyamiha => {
                        month = BadiMonth::AyyamIHa
                            .next()
                            .ok_or(BadiDateError::MonthInvalid(BadiMonth::AyyamIHa))?;
                    }
                    Some(next) => month = next,
                    None => {
                        month = BadiMonth::first();
                        year = next_year(year)?;
                    }
                }
            } else {
                match month.previous() {
                    Some(BadiMonth::AyyamIHa) if skip_ayyamiha => {
                        month = BadiMonth::AyyamIHa
                            .previous()
                            .ok_or(BadiDateError::MonthInvalid(BadiMonth::AyyamIHa))?;
                    }
                    Some(previous) => month = previous,
                    None => {
                        month = BadiMonth::last();
                        year = previous_year(year)?;
                    }
                }
            }
            match day_change_action {
                DayChangeAction::Keep => day = day.min(month.number_of_days(year)?),
                DayChangeAction::FirstInMonth => day = 1,
                DayChangeAction::LastInMonth => day = month.number_of_days(year)?,
            };
        }
        self.with_ymd(year, month, day)
    }

    fn add_days(&self, days: i32) -> Result<T, BadiDateError> {
        if days == 0 {
            return Ok(self.clone());
        }
        // Longer than the whole supported range: fail at once, without
        // working out every year on the way.
        if days.unsigned_abs() > u32::from(LAST_YEAR_SUPPORTED) * 366 {
            return Err(BadiDateError::DateNotSupported);
        }
        let positive = days > 0;
        let mut day = self.day();
        let mut month = self.month();
        let mut year = self.year();
        for _ in 0..days.unsigned_abs() {
            if positive {
                if day < month.number_of_days(year)? {
                    day += 1;
                } else {
                    day = 1;
                    match month.next() {
                        Some(next) => month = next,
                        None => {
                            month = BadiMonth::first();
                            year = next_year(year)?;
                        }
                    }
                }
            } else if day > 1 {
                day -= 1;
            } else {
                match month.previous() {
                    Some(previous) => month = previous,
                    None => {
                        month = BadiMonth::last();
                        year = previous_year(year)?;
                    }
                }
                day = month.number_of_days(year)?;
            }
        }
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
            NaiveBadiDate::new(180, BadiMonth::Month(19), 4)?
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
