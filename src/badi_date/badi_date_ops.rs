use serde::{Deserialize, Serialize};

use crate::{BadiDateError, LAST_YEAR_SUPPORTED};

/// Determines resulting day in a returned [`BadiDateLike`][`crate::BadiDateLike`] copy when adding/subtracting [`BadiMonth`][`crate::BadiMonth`]s
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum DayChangeAction {
    /// Take the minimum of `self.day` and number of days in **resulting** [`BadiMonth`][`crate::BadiMonth`]
    #[default]
    Keep,
    /// Change to first day of the **resulting** [`BadiMonth`][`crate::BadiMonth`]
    FirstInMonth,
    /// Change to last day of the **resulting** [`BadiMonth`][`crate::BadiMonth`]
    LastInMonth,
}

/// The year after `year`, if supported
pub(crate) fn next_year(year: u16) -> Result<u16, BadiDateError> {
    year.checked_add(1)
        .filter(|year| *year <= LAST_YEAR_SUPPORTED)
        .ok_or(BadiDateError::DateNotSupported)
}

/// The year before `year`, if supported
pub(crate) fn previous_year(year: u16) -> Result<u16, BadiDateError> {
    year.checked_sub(1)
        .filter(|year| *year >= 1)
        .ok_or(BadiDateError::DateNotSupported)
}

#[cfg(test)]
mod tests {
    use crate::{BadiDateError, BadiDateLike, BadiMonth, DayChangeAction, NaiveBadiDate};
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
