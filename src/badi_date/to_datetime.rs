use chrono::{DateTime, Days, NaiveDate, NaiveTime};
use chrono_tz::Tz;

use super::util::*;
use crate::{BadiDateError, BadiDateLike, LocalBadiDate, LocalBadiDateLike, statics::*};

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
        let tz = self.timezone();
        let naw_ruz_year = YEAR_ZERO_IN_GREGORIAN + i32::from(self.year());
        let after_naw_ruz =
            NaiveDate::from_ymd_opt(naw_ruz_year, 3, 23).ok_or(BadiDateError::DateNotSupported)?;
        let naw_ruz = get_sunset_of_last_naw_ruz(
            &self.coordinates(),
            local_datetime(tz, after_naw_ruz, NaiveTime::MIN),
        )?;
        let date = naw_ruz
            .date_naive()
            .checked_add_days(Days::new(u64::from(self.day_of_year())))
            .ok_or(BadiDateError::DateNotSupported)?;
        Ok(local_datetime(tz, date, NaiveTime::MIN))
    }
}
