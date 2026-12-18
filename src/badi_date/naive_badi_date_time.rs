use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeZone};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::{BadiDateError, BadiDateLike, BadiDateTime, Location, NaiveBadiDate, get_sunset};

/// A Badí‘ date and a clock time, with no place: like chrono's
/// `NaiveDateTime` ("Types" in `docs/design.md`).
///
/// Equal when the date and the clock time match. Not ordered: whether 7 pm
/// comes before or after noon on the same date depends on where the sun
/// sets.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct NaiveBadiDateTime {
    date: NaiveBadiDate,
    time: NaiveTime,
}

impl NaiveBadiDateTime {
    /// The clock time `time` on `date`.
    pub fn new(date: NaiveBadiDate, time: NaiveTime) -> Self {
        Self { date, time }
    }

    /// The Badí‘ date.
    pub fn date(&self) -> NaiveBadiDate {
        self.date.clone()
    }

    /// The clock time.
    pub fn time(&self) -> NaiveTime {
        self.time
    }

    /// The moments at `location` when its clock shows this time on this
    /// date ("A clock time on a Badí‘ date, at a place" in
    /// `docs/design.md`): one, two (earliest first) or none, as from
    /// chrono's `NaiveDateTime::and_local_timezone`. Errors only for a
    /// failed sunset or a date the crate cannot place.
    pub fn and_location(
        &self,
        location: &Location,
    ) -> Result<MappedLocalTime<BadiDateTime>, BadiDateError> {
        let ends_on = NaiveDate::from(self.date.clone());
        let begins_on = ends_on.pred_opt().ok_or(BadiDateError::DateNotSupported)?;
        let start = get_sunset(location, begins_on)?;
        let end = get_sunset(location, ends_on)?;
        let tz = location.time_zone();
        // Sunsets fall between noon and the next noon (`get_sunset`), so the
        // date lies within three calendar days: two when the sun sets before
        // midnight, the third when it sets after (Fairbanks in June).
        let after = ends_on.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
        let moments: Vec<DateTime<Tz>> = [begins_on, ends_on, after]
            .into_iter()
            .flat_map(
                |day| match tz.from_local_datetime(&day.and_time(self.time)) {
                    MappedLocalTime::Single(a) => vec![a],
                    MappedLocalTime::Ambiguous(a, b) => vec![a, b],
                    MappedLocalTime::None => vec![],
                },
            )
            .filter(|moment| start <= *moment && *moment < end)
            .collect();
        let at = |moment: &DateTime<Tz>| BadiDateTime::within(*moment, location, self.date());
        // Three or more would need the clock to show the same time three
        // times in one day; no time zone does. The first and last are kept.
        Ok(match moments.as_slice() {
            [] => MappedLocalTime::None,
            [only] => MappedLocalTime::Single(at(only)),
            [first, .., last] => MappedLocalTime::Ambiguous(at(first), at(last)),
        })
    }
}

/// Moves keep the clock time.
impl BadiDateLike for NaiveBadiDateTime {
    fn date(&self) -> NaiveBadiDate {
        NaiveBadiDateTime::date(self)
    }

    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError> {
        Ok(Self::new(date, self.time))
    }
}

impl NaiveBadiDate {
    /// The clock time `time` on this date.
    pub fn and_time(&self, time: NaiveTime) -> NaiveBadiDateTime {
        NaiveBadiDateTime::new(self.clone(), time)
    }
}
