use std::{cmp::Ordering, hash::Hash};

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    BadiDateError, BadiDateLike, Location, NaiveBadiDate, NaiveBadiDateTime,
    badi_date::util::{get_sunrise, local_datetime, next_day_shown},
    get_sunset,
    statics::NOON,
};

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
        moment: DateTime<T>,
        location: Location,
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
        // The date that begins at the evening's sunset ends on the next day
        // the clock shows (`get_sunset`: a skipped day has no evening).
        let next_day = next_day_shown(location.time_zone(), evening)?;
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
            location,
            date: NaiveBadiDate::try_from(ends_on)?,
        })
    }

    /// The current moment at `location` ([`Self::from_datetime`] with
    /// [`Utc::now`]).
    pub fn now(location: Location) -> Result<Self, BadiDateError> {
        Self::from_datetime(Utc::now(), location)
    }

    /// A moment already known to fall within `date` at `location`.
    pub(crate) fn within(moment: DateTime<Tz>, location: Location, date: NaiveBadiDate) -> Self {
        Self {
            moment,
            location,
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
    pub fn location(&self) -> Location {
        self.location
    }

    /// Whether the place is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// The sunset that begins its date at its place
    /// ([`NaiveBadiDate::start`]).
    pub fn start(&self) -> Result<BadiDateTime, BadiDateError> {
        self.date.start(self.location)
    }

    /// The sunset that ends its date at its place ([`NaiveBadiDate::end`]).
    pub fn end(&self) -> Result<BadiDateTime, BadiDateError> {
        self.date.end(self.location)
    }

    /// The sunrise during its date at its place
    /// ([`NaiveBadiDate::sunrise`]). For the next date's, call it on
    /// [`Self::end`].
    pub fn sunrise(&self) -> Result<BadiDateTime, BadiDateError> {
        self.date.sunrise(self.location)
    }

    /// The midnight during its date at its place
    /// ([`NaiveBadiDate::midnight`]).
    pub fn midnight(&self) -> Result<BadiDateTime, BadiDateError> {
        self.date.midnight(self.location)
    }

    /// The moment `delta` later, at the same place.
    pub fn checked_add_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_add_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::from_datetime(moment, self.location)
    }

    /// The moment `delta` earlier, at the same place.
    pub fn checked_sub_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_sub_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::from_datetime(moment, self.location)
    }
}

impl NaiveBadiDate {
    /// The sunset at `location` that begins this date, on the place's clock.
    ///
    /// A date that would end on a day the place's clock skipped (Samoa,
    /// 30 December 2011) never happens there: it begins and ends at the
    /// same sunset, and the date in progress from then is the next one.
    pub fn start(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let begins_on = NaiveDate::from(self.clone())
            .pred_opt()
            .ok_or(BadiDateError::DateNotSupported)?;
        let ends_on = next_day_shown(location.time_zone(), begins_on)?;
        Ok(BadiDateTime {
            moment: get_sunset(location, begins_on)?,
            location,
            date: NaiveBadiDate::try_from(ends_on)?,
        })
    }

    /// The sunset at `location` that ends this date and begins the next one
    /// that happens there, on the place's clock.
    /// [`BadiDateError::DateNotSupported`] for the last supported date,
    /// since the next one is not.
    pub fn end(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let ends_on = NaiveDate::from(self.clone());
        let next = NaiveBadiDate::try_from(next_day_shown(location.time_zone(), ends_on)?)?;
        Ok(BadiDateTime {
            moment: get_sunset(location, ends_on)?,
            location,
            date: next,
        })
    }

    /// The sunrise during this date at `location`, on the place's clock:
    /// the real sunrise, or a clock time such as 06:00 where the day begins
    /// at a clock time ("Clock times in the far north and south" in
    /// `docs/design.md`).
    pub fn sunrise(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let moment = get_sunrise(location, self)?;
        Ok(BadiDateTime::within(moment, location, self.clone()))
    }

    /// The midnight that begins the Gregorian day this date ends on, on the
    /// clock at `location`. If a daylight-saving change skips midnight, the
    /// first moment of that day.
    pub fn midnight(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let ends_on = NaiveDate::from(self.clone());
        let moment = local_datetime(location.time_zone(), ends_on, NaiveTime::MIN);
        BadiDateTime::from_datetime(moment, location)
    }
}

/// Moves keep the clock time and the `Location`. When the clock time
/// happens twice or never on the new date at the place,
/// [`BadiDateError::ClockTimeNotSingle`].
impl BadiDateLike for BadiDateTime {
    fn date(&self) -> NaiveBadiDate {
        BadiDateTime::date(self)
    }

    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError> {
        let time = self.time();
        date.and_time(time)
            .and_location(self.location)?
            .single()
            .ok_or(BadiDateError::ClockTimeNotSingle { date, time })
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
        Self::from_datetime(moment, location).map_err(serde::de::Error::custom)
    }
}
