use chrono::{DateTime, Days, NaiveTime};
use chrono_tz::Tz;

use super::util::*;
use crate::{BadiDateError, BadiDateLike, LocalBadiDate, LocalBadiDateLike, badi_year::naw_ruz};

/// Provides methods to convert [`LocalBadiDate`] to a local Gregorian [`DateTime<Tz>`]
pub trait ToDateTime {
    /// The moment of sunset of this LocalBadiDate in local time
    fn start(&self) -> Result<DateTime<Tz>, BadiDateError>;
    /// The moment of sunset of the end of this / start of next LocalBadiDate in local time
    fn end(&self) -> Result<DateTime<Tz>, BadiDateError>;
    /// Midnight (in local time) of this NaiveBadiDate. If a daylight-saving change
    /// skips midnight, the first valid time after it.
    fn midnight(&self) -> Result<DateTime<Tz>, BadiDateError>;
}

impl ToDateTime for LocalBadiDate {
    fn start(&self) -> Result<DateTime<Tz>, BadiDateError> {
        get_last_sunset(&self.coordinates(), self.midnight()?)
    }

    fn end(&self) -> Result<DateTime<Tz>, BadiDateError> {
        get_next_sunset(&self.coordinates(), self.midnight()?)
    }

    fn midnight(&self) -> Result<DateTime<Tz>, BadiDateError> {
        // A Badí' date ends on the same Gregorian day everywhere.
        let date = naw_ruz(self.year())?
            .checked_add_days(Days::new(u64::from(self.day_of_year()) - 1))
            .ok_or(BadiDateError::DateNotSupported)?;
        Ok(local_datetime(self.timezone(), date, NaiveTime::MIN))
    }
}
