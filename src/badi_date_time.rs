use std::{cmp::Ordering, hash::Hash};

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{BadiDateError, BadiDateLike, Location, NaiveBadiDate, NaiveBadiDateTime};

#[cfg(test)]
mod tests;

/// One moment, at a location: like chrono's `DateTime<Tz>`, with the Badí‘
/// date in progress there ("Types" in `docs/design.md`).
///
/// Equal and ordered by the moment: the same moment at two locations is equal.
#[derive(Clone, Copy, Debug)]
pub struct BadiDateTime {
    moment: DateTime<Tz>,
    location: Location,
    date: NaiveBadiDate,
    /// The sunset that begins `date` at `location`.
    start: DateTime<Tz>,
    /// The sunset that ends `date` at `location`.
    end: DateTime<Tz>,
}

impl BadiDateTime {
    /// The moment at `location`, on its clock, with the Badí‘ date in
    /// progress there. Outside the supported range,
    /// [`BadiDateError::DateNotSupported`].
    pub fn at<T: TimeZone>(moment: DateTime<T>, location: Location) -> Result<Self, BadiDateError> {
        let moment = moment.with_timezone(&location.time_zone());
        // The evening whose sunset began the date in progress: the clock's
        // day, or one or two days before where the sunset is near midnight
        // or far from evening on the clock (`Location::sunset`). An
        // evening's sunset follows the solar noon nearest noon on the clock
        // that day, so it is never before the day's midnight: the moment is
        // never past the end of the date that begins at its own day's
        // sunset, and the sunset that began its date is at most two evenings
        // back.
        let mut evening = moment.date_naive();
        // Check the range before any sunset is computed.
        let near = [
            location.previous_day_not_skipped(evening)?,
            evening,
            location.next_day_not_skipped(evening)?,
        ];
        if near
            .iter()
            .all(|day| NaiveBadiDate::try_from(*day).is_err())
        {
            return Err(BadiDateError::DateNotSupported);
        }
        let mut end = location.sunset(evening)?;
        if end <= moment {
            // A moment at sunset belongs to the day that begins then.
            return Ok(Self {
                moment,
                ..Self::at_sunset(location, evening, end)?
            });
        }
        loop {
            let before = location.previous_day_not_skipped(evening)?;
            let start = location.sunset(before)?;
            if start <= moment {
                return Ok(Self {
                    moment,
                    location,
                    date: NaiveBadiDate::try_from(evening)?,
                    start,
                    end,
                });
            }
            (evening, end) = (before, start);
        }
    }

    /// The date time at `sunset`, the sunset of `evening` at `location`: the
    /// start of the date that ends on the next day the clock did not skip.
    fn at_sunset(
        location: Location,
        evening: NaiveDate,
        sunset: DateTime<Tz>,
    ) -> Result<Self, BadiDateError> {
        let ends_on = location.next_day_not_skipped(evening)?;
        Ok(Self {
            moment: sunset,
            location,
            date: NaiveBadiDate::try_from(ends_on)?,
            start: sunset,
            end: location.sunset(ends_on)?,
        })
    }

    /// The current moment at `location` ([`Self::at`] with
    /// [`Utc::now`]).
    pub fn now(location: Location) -> Result<Self, BadiDateError> {
        Self::at(Utc::now(), location)
    }

    /// A moment already known to fall within `date` at `location`, from the
    /// sunset `start` to the sunset `end`.
    pub(crate) fn within(
        moment: DateTime<Tz>,
        location: Location,
        date: NaiveBadiDate,
        start: DateTime<Tz>,
        end: DateTime<Tz>,
    ) -> Self {
        Self {
            moment,
            location,
            date,
            start,
            end,
        }
    }

    /// The Badí‘ date in progress at the location.
    pub fn date(&self) -> NaiveBadiDate {
        self.date
    }

    /// The Badí‘ date and clock time at the location, without the location.
    pub fn naive_local(&self) -> NaiveBadiDateTime {
        NaiveBadiDateTime::new(self.date(), self.time())
    }

    /// The clock time at the location.
    pub fn time(&self) -> NaiveTime {
        self.moment.time()
    }

    /// The moment, on the location's clock. For another clock, use chrono's
    /// `with_timezone`.
    pub fn datetime(&self) -> DateTime<Tz> {
        self.moment
    }

    /// The location.
    pub fn location(&self) -> Location {
        self.location
    }

    /// Whether the location is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// The sunset that begins its date at its location
    /// ([`NaiveBadiDate::start`]).
    pub fn start(&self) -> BadiDateTime {
        Self {
            moment: self.start,
            ..*self
        }
    }

    /// The time elapsed since the sunset that began its date
    /// ([`Self::start`]), as the Báb dates His Declaration "when two hours
    /// and eleven minutes had passed on the eve" (Persian Bayán 2:7; sources
    /// in "Conversions" in `docs/design.md`). Elapsed time, so a
    /// daylight-saving change in between does not alter it.
    pub fn after_sunset(&self) -> TimeDelta {
        self.moment - self.start
    }

    /// How long its date lasts at its location: the time elapsed from the
    /// sunset that begins it ([`Self::start`]) to the one that ends it
    /// ([`Self::end`]). Close to 24 hours where the sun sets; where the day
    /// begins at a clock time, 23 or 25 hours across a daylight-saving
    /// change.
    pub fn day_length(&self) -> TimeDelta {
        self.end - self.start
    }

    /// The sunset that ends its date at its location ([`NaiveBadiDate::end`]).
    pub fn end(&self) -> Result<BadiDateTime, BadiDateError> {
        Self::at_sunset(self.location, NaiveDate::from(self.date()), self.end)
    }

    /// The sunrise during its date at its location, as the Bahá’ís there keep
    /// it ([`Location::sunrise`] on the Gregorian day its date ends on); the
    /// real one is
    /// [`Self::real_sunrise`]. For the next date's, call it on [`Self::end`].
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the sunrise
    /// fails.
    pub fn sunrise(&self) -> Result<BadiDateTime, BadiDateError> {
        Ok(Self {
            moment: self.location.sunrise(NaiveDate::from(self.date))?,
            ..*self
        })
    }

    /// The real sunrise at its location in the morning of the Gregorian day
    /// its date ends on ([`Location::real_sunrise`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::sunrise`]); `None` on a day the Sun does
    /// not rise. At that moment, on the Badí‘ date in progress then.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the sunrise
    /// fails.
    pub fn real_sunrise(&self) -> Result<Option<BadiDateTime>, BadiDateError> {
        let ends_on = NaiveDate::from(self.date());
        self.location
            .real_sunrise(ends_on)?
            .map(|moment| Self::at(moment, self.location))
            .transpose()
    }

    /// The solar noon during its date at its location, as the Bahá’ís there
    /// keep it ([`Location::solar_noon`] on the Gregorian day its date ends
    /// on); the real one is
    /// [`Self::real_solar_noon`]. For the next date's, call it on
    /// [`Self::end`].
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the solar
    /// noon fails.
    pub fn solar_noon(&self) -> Result<BadiDateTime, BadiDateError> {
        Ok(Self {
            moment: self.location.solar_noon(NaiveDate::from(self.date))?,
            ..*self
        })
    }

    /// The real solar noon at its location on the Gregorian day its date
    /// ends on ([`Location::real_solar_noon`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::solar_noon`]). At that moment, on the
    /// Badí‘ date in progress then.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the solar
    /// noon fails.
    pub fn real_solar_noon(&self) -> Result<BadiDateTime, BadiDateError> {
        let ends_on = NaiveDate::from(self.date());
        Self::at(self.location.real_solar_noon(ends_on)?, self.location)
    }

    /// The real sunset at its location in the evening of the Gregorian day
    /// its date ends on ([`Location::real_sunset`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::end`]); `None` on a day the Sun does not
    /// set. At that moment, on the Badí‘ date in progress then: the next
    /// date where the date ends at a clock time before the sunset.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the sunset
    /// fails.
    pub fn real_sunset(&self) -> Result<Option<BadiDateTime>, BadiDateError> {
        let ends_on = NaiveDate::from(self.date());
        self.location
            .real_sunset(ends_on)?
            .map(|moment| Self::at(moment, self.location))
            .transpose()
    }

    /// The midnight that begins the Gregorian day its date ends on, on its
    /// location's clock ([`NaiveBadiDate::midnight`]).
    ///
    /// # Errors
    ///
    /// As [`NaiveBadiDate::midnight`]: [`BadiDateError::DateNotSupported`]
    /// where the date in progress at that midnight is outside the supported
    /// years, as at 1 Bahá 1 BE on a clock far ahead of the sun.
    pub fn midnight(&self) -> Result<BadiDateTime, BadiDateError> {
        self.date.midnight(self.location)
    }

    /// The moment `delta` later, at the same location.
    pub fn checked_add_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_add_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::at(moment, self.location)
    }

    /// The moment `delta` earlier, at the same location.
    pub fn checked_sub_signed(&self, delta: TimeDelta) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .checked_sub_signed(delta)
            .ok_or(BadiDateError::DateNotSupported)?;
        Self::at(moment, self.location)
    }
}

impl NaiveBadiDate {
    /// The sunset at `location` that begins this date, on the location's clock.
    ///
    /// A date that would end on a day the location's clock skipped (Samoa,
    /// 30 December 2011) never happens there: it begins and ends at the
    /// same sunset, and the date in progress from then is the next one.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for its sunsets
    /// fails.
    pub fn start(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let begins_on = self.evening_before()?;
        BadiDateTime::at_sunset(location, begins_on, location.sunset(begins_on)?)
    }

    /// The sunset at `location` that ends this date and begins the next one
    /// that happens there, on the location's clock.
    /// [`BadiDateError::DateNotSupported`] for the last supported date,
    /// since the next one is not.
    pub fn end(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let ends_on = NaiveDate::from(*self);
        BadiDateTime::at_sunset(location, ends_on, location.sunset(ends_on)?)
    }

    /// The sunrise during this date at `location`, on the location's clock,
    /// as the Bahá’ís there keep it: the real sunrise, or a clock time such
    /// as 06:00 where the day begins at a clock time ("Clock times in the far
    /// north and south" in `docs/design.md`). The real one everywhere:
    /// [`Location::real_sunrise`].
    ///
    /// # Errors
    ///
    /// [`BadiDateError::DateNeverHappens`] if this date never happens at
    /// `location`. [`BadiDateError::CalculationFailed`] if the search for
    /// its sunsets or its sunrise fails.
    pub fn sunrise(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        self.at_start(location)?.sunrise()
    }

    /// The solar noon during this date at `location`, on the location's
    /// clock, as the Bahá’ís there keep it: the real solar noon, or a clock
    /// time such as 12:00 where the day begins at a clock time ("Clock times
    /// in the far north and south" in `docs/design.md`). The real one
    /// everywhere: [`Location::real_solar_noon`].
    ///
    /// # Errors
    ///
    /// [`BadiDateError::DateNeverHappens`] if this date never happens at
    /// `location`. [`BadiDateError::CalculationFailed`] if the search for
    /// its sunsets or its solar noon fails.
    pub fn solar_noon(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        self.at_start(location)?.solar_noon()
    }

    /// This date at `location`, at the moment it begins there.
    /// [`BadiDateError::DateNeverHappens`] if it never happens there.
    fn at_start(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let (start, end) = self.sunsets(location)?;
        if start == end {
            return Err(BadiDateError::DateNeverHappens(*self));
        }
        Ok(BadiDateTime::within(start, location, *self, start, end))
    }

    /// The sunsets at `location` that begin and end this date
    /// ([`Location::sunset`]); the same moment if it never happens there.
    pub(crate) fn sunsets(
        &self,
        location: Location,
    ) -> Result<(DateTime<Tz>, DateTime<Tz>), BadiDateError> {
        Ok((
            location.sunset(self.evening_before()?)?,
            location.sunset(NaiveDate::from(*self))?,
        ))
    }

    /// The Gregorian day before the one this date ends on: the evening its
    /// starting sunset falls in.
    fn evening_before(&self) -> Result<NaiveDate, BadiDateError> {
        NaiveDate::from(*self)
            .pred_opt()
            .ok_or(BadiDateError::DateNotSupported)
    }

    /// The midnight that begins the Gregorian day this date ends on, on the
    /// clock at `location`. If a daylight-saving change skips midnight, the
    /// first moment of that day. A date that never happens at the location
    /// (its clock skipped the day it ends on) has no midnight there:
    /// [`BadiDateError::DateNeverHappens`].
    pub fn midnight(&self, location: Location) -> Result<BadiDateTime, BadiDateError> {
        let ends_on = NaiveDate::from(*self);
        if location.clock_skipped(ends_on) {
            return Err(BadiDateError::DateNeverHappens(*self));
        }
        BadiDateTime::at(location.on_clock(ends_on, NaiveTime::MIN)?, location)
    }
}

/// Moves keep the `Location` and the share of the day ("Arithmetic" in
/// `docs/design.md`): the moment lands as far through the new date, from
/// its starting sunset to its ending one, as it was through its own,
/// rounded down to the nanosecond. So it always lands on the new date,
/// whatever the clock shows. A date that never happens at the location
/// (its clock skipped the day it ends on) is
/// [`BadiDateError::DateNeverHappens`].
impl BadiDateLike for BadiDateTime {
    fn date(&self) -> NaiveBadiDate {
        BadiDateTime::date(self)
    }

    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError> {
        let (start, end) = date.sunsets(self.location)?;
        let length = nanoseconds(end - start);
        if length == 0 {
            // The date never happens at the location (`NaiveBadiDate::start`).
            return Err(BadiDateError::DateNeverHappens(date));
        }
        let into = nanoseconds(self.moment - self.start);
        let own_length = nanoseconds(self.end - self.start).max(1);
        // `into` < `own_length`, so the moment lands before `end`.
        let offset = i64::try_from(into * length / own_length)
            .expect("a position within one Badí‘ day must fit in i64 nanoseconds");
        Ok(Self::within(
            start + TimeDelta::nanoseconds(offset),
            self.location,
            date,
            start,
            end,
        ))
    }
}

/// `delta` in nanoseconds, widened so two can be multiplied.
fn nanoseconds(delta: TimeDelta) -> i128 {
    delta
        .num_nanoseconds()
        .map(i128::from)
        .expect("a Badí‘ day or a position within it must fit in i64 nanoseconds")
}

impl From<BadiDateTime> for DateTime<Tz> {
    fn from(moment: BadiDateTime) -> Self {
        moment.moment
    }
}

/// By the moment only, as in the [`BadiDateTime`] docs, so not derived;
/// `Eq`, `PartialOrd`, `Ord` and `Hash` below follow it.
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

/// The moment (RFC 3339, with its offset) and the location.
impl Serialize for BadiDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Fields {
            moment: self.moment.fixed_offset(),
            location: self.location,
        }
        .serialize(serializer)
    }
}

/// Deserializes through [`BadiDateTime::at`], so the Badí‘ date
/// is worked out again and checked.
impl<'de> Deserialize<'de> for BadiDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Fields { moment, location } =
            Fields::<DateTime<FixedOffset>>::deserialize(deserializer)?;
        Self::at(moment, location).map_err(serde::de::Error::custom)
    }
}
