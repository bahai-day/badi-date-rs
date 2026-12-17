use std::{cmp::Ordering, hash::Hash};

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::Tz;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{BadiDateError, Location, NaiveBadiDate, NaiveBadiDateTime, get_sunset, statics::NOON};

/// One moment, at a place: like chrono's `DateTime<Tz>`, with the Badí‘
/// date in progress there ("Types" in `docs/design.md`).
///
/// Equal and ordered by the moment: the same moment at two places is equal.
#[derive(Clone, Debug)]
pub struct BadiDateTime {
    moment: DateTime<Tz>,
    location: Location,
    date: NaiveBadiDate,
}

impl BadiDateTime {
    /// The moment at `location`, on its clock, with the Badí‘ date in
    /// progress there. Outside the supported range,
    /// [`BadiDateError::DateNotSupported`].
    pub fn from_datetime<T: TimeZone>(
        moment: &DateTime<T>,
        location: &Location,
    ) -> Result<Self, BadiDateError> {
        let moment = moment.with_timezone(&location.time_zone());
        // Each evening runs from noon to noon (`get_sunset`): before noon,
        // the evening is the day before's.
        let day = moment.date_naive();
        let evening = if moment.time() < NOON {
            day.pred_opt().ok_or(BadiDateError::DateNotSupported)?
        } else {
            day
        };
        let next_day = evening.succ_opt().ok_or(BadiDateError::DateNotSupported)?;
        // Check the range before any sunset is computed.
        if NaiveBadiDate::try_from(evening).is_err() && NaiveBadiDate::try_from(next_day).is_err() {
            return Err(BadiDateError::DateNotSupported);
        }
        // A moment at sunset belongs to the day that begins then.
        let ends_on = if moment < get_sunset(location, evening)? {
            evening
        } else {
            next_day
        };
        Ok(Self {
            moment,
            location: *location,
            date: NaiveBadiDate::try_from(ends_on)?,
        })
    }

    /// A moment already known to fall within `date` at `location`.
    pub(crate) fn within(moment: DateTime<Tz>, location: &Location, date: NaiveBadiDate) -> Self {
        Self {
            moment,
            location: *location,
            date,
        }
    }

    /// The Badí‘ date in progress at the place.
    pub fn date(&self) -> NaiveBadiDate {
        self.date.clone()
    }

    /// The Badí‘ date and clock time at the place, without the place.
    pub fn naive(&self) -> NaiveBadiDateTime {
        NaiveBadiDateTime::new(self.date(), self.time())
    }

    /// The clock time at the place.
    pub fn time(&self) -> NaiveTime {
        self.moment.time()
    }

    /// The moment, on the place's clock. For another clock, use chrono's
    /// `with_timezone`.
    pub fn datetime(&self) -> DateTime<Tz> {
        self.moment
    }

    /// The place.
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// Whether the place is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// The moment `delta` later, at the same place.
    pub fn checked_add_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_add_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::from_datetime(&moment, &self.location)
    }

    /// The moment `delta` earlier, at the same place.
    pub fn checked_sub_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_sub_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::from_datetime(&moment, &self.location)
    }
}

impl NaiveBadiDate {
    /// The sunset at `location` that begins this date, on the place's clock.
    pub fn start(&self, location: &Location) -> Result<BadiDateTime, BadiDateError> {
        let begins_on = NaiveDate::from(self.clone())
            .pred_opt()
            .ok_or(BadiDateError::DateNotSupported)?;
        Ok(BadiDateTime {
            moment: get_sunset(location, begins_on)?,
            location: *location,
            date: self.clone(),
        })
    }

    /// The sunset at `location` that ends this date and begins the next, on
    /// the place's clock. [`BadiDateError::DateNotSupported`] for the last
    /// supported date, since the next one is not.
    pub fn end(&self, location: &Location) -> Result<BadiDateTime, BadiDateError> {
        let next = crate::BadiDateOps::add_days(self, 1)?;
        Ok(BadiDateTime {
            moment: get_sunset(location, NaiveDate::from(self.clone()))?,
            location: *location,
            date: next,
        })
    }
}

impl From<BadiDateTime> for DateTime<Tz> {
    fn from(moment: BadiDateTime) -> Self {
        moment.moment
    }
}

impl PartialEq for BadiDateTime {
    fn eq(&self, other: &Self) -> bool {
        self.moment == other.moment
    }
}

impl Eq for BadiDateTime {}

impl PartialOrd for BadiDateTime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BadiDateTime {
    fn cmp(&self, other: &Self) -> Ordering {
        self.moment.cmp(&other.moment)
    }
}

impl Hash for BadiDateTime {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.moment.hash(state);
    }
}

#[derive(Deserialize, Serialize)]
struct Fields<M> {
    moment: M,
    location: Location,
}

/// The moment (RFC 3339, with its offset) and the place.
impl Serialize for BadiDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Fields {
            moment: self.moment.fixed_offset(),
            location: self.location,
        }
        .serialize(serializer)
    }
}

/// Deserializes through [`BadiDateTime::from_datetime`], so the Badí‘ date
/// is worked out again and checked.
impl<'de> Deserialize<'de> for BadiDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Fields { moment, location } =
            Fields::<DateTime<FixedOffset>>::deserialize(deserializer)?;
        Self::from_datetime(&moment, &location).map_err(serde::de::Error::custom)
    }
}
