use chrono::NaiveTime;
use chrono_tz::Tz;
use wherror::Error;

use crate::{BadiMonth, LAST_YEAR_SUPPORTED, NaiveBadiDate};

/// Error returned from trying to construct a [`BadiDateLike`][`crate::BadiDateLike`] with invalid parameters
#[derive(Debug, Error)]
pub enum BadiDateError {
    /// The day number passed in for a given [`BadiMonth`] is invalid for that month
    #[error("ERROR: Invalid Badi month: day {1} is not in the range [1-{2}] for {0:?}")]
    DayInvalid(BadiMonth, u16, u16),

    /// The [`BadiMonth`] itself is invalid (due to an invalid day number)
    #[error("ERROR: {0:?} is not in the range [1-19]")]
    MonthInvalid(BadiMonth),

    /// The day of the year is not in the given Badí‘ year
    #[error("ERROR: day of year {day_of_year} is not in the range [1-{days_in_year}]")]
    DayOfYearInvalid {
        /// The day of the year that was passed in
        day_of_year: u16,

        /// The number of days in that Badí‘ year
        days_in_year: u16,
    },

    /// The date passed in is not in the supported range
    #[error("The given date is not supported; year must be in the range [1-{LAST_YEAR_SUPPORTED}]")]
    DateNotSupported,

    /// An astronomical calculation, such as a sunset, failed
    #[error("Astronomical calculation failed: {0}")]
    CalculationFailed(String),

    /// The time zone has no location, such as UTC or a fixed offset
    #[error("Time zone {0} has no location")]
    TimeZoneHasNoLocation(Tz),

    /// The clock time happens twice or never on the date at the location, near
    /// sunset or at a daylight-saving change
    #[error("{time} on {date} happens twice or never at this location")]
    ClockTimeNotSingle {
        /// The Badí‘ date
        date: NaiveBadiDate,

        /// The clock time
        time: NaiveTime,
    },
}

impl BadiDateError {
    /// Message associated with the [`BadiDateError`]
    pub fn message(&self) -> String {
        match self {
            BadiDateError::DayInvalid(month, day, max_day) => {
                format!(
                    "ERROR: Invalid Badi month: day {} is not in the range [1-{}] for {}",
                    day,
                    max_day,
                    month.description()
                )
            }
            BadiDateError::MonthInvalid(month) => match month {
                BadiMonth::Month(month) => {
                    format!(
                        "ERROR: BadiMonth::Month({}) is not in the range [1-19]",
                        month
                    )
                }
                BadiMonth::AyyamIHa => String::new(),
            },
            BadiDateError::DayOfYearInvalid { .. }
            | BadiDateError::CalculationFailed(_)
            | BadiDateError::TimeZoneHasNoLocation(_)
            | BadiDateError::ClockTimeNotSingle { .. } => self.to_string(),
            BadiDateError::DateNotSupported => {
                format!(
                    "The given date is not supported; year must be in the range [1-{}]",
                    LAST_YEAR_SUPPORTED
                )
            }
        }
    }
}
