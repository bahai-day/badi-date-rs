use chrono::NaiveTime;
use chrono_tz::Tz;
use wherror::Error;

use crate::{BadiMonth, LAST_YEAR_SUPPORTED, NaiveBadiDate};

/// Error returned from trying to construct a [`BadiDateLike`][`crate::BadiDateLike`] with invalid parameters
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum BadiDateError {
    /// The day is not in the month: the month, the day, and the month's number of days
    #[error("day {1} is not in {month}, which has days 1–{2}", month = .0.description())]
    DayInvalid(BadiMonth, u16, u16),

    /// The month number is not 1–19
    #[error("month {0} is not in the range 1–19")]
    MonthInvalid(u8),

    /// The day of the year is not in the given Badí‘ year
    #[error("day of year {day_of_year} is not in the range 1–{days_in_year}")]
    DayOfYearInvalid {
        /// The day of the year that was passed in
        day_of_year: u16,

        /// The number of days in that Badí‘ year
        days_in_year: u16,
    },

    /// The date passed in is not in the supported range
    #[error("the date is not supported: years must be 1–{LAST_YEAR_SUPPORTED} BE")]
    DateNotSupported,

    /// An astronomical calculation, such as a sunset, failed
    #[error("astronomical calculation failed: {0}")]
    CalculationFailed(String),

    /// The time zone has no location, such as UTC or a fixed offset
    #[error("time zone {0} has no location")]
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
