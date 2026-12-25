use std::{cmp::Ordering, hash::Hash};

use jiff::{
    SignedDuration, Timestamp, Unit, ZonedDateTime,
    civil::{Date, Time},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, Location,
    badi_date_time::reject_second_60, badi_year::last_day,
};

#[cfg(test)]
mod tests;

/// One moment, at a location: like Jiff's `ZonedDateTime`, with the Badí‘
/// date in progress there ("Types" in `docs/design.md`).
///
/// Equal and ordered by the moment: the same moment at two locations is equal.
#[derive(Clone, Debug)]
pub struct BadiMoment {
    moment: ZonedDateTime,
    location: Location,
    date: BadiDate,
    /// The sunset that begins `date` at `location`.
    start: ZonedDateTime,
    /// The sunset that ends `date` at `location`.
    end: ZonedDateTime,
}

impl BadiMoment {
    /// The moment at `location`, on its clock, with the Badí‘ date in
    /// progress there. Outside the supported range,
    /// [`BadiDateError::DateNotSupported`].
    pub fn at(moment: impl Into<Timestamp>, location: &Location) -> Result<Self, BadiDateError> {
        let moment = moment
            .into()
            .to_zoned_datetime(location.time_zone().clone());
        // The evening whose sunset began the date in progress: the clock's
        // day, or one or two days before where the sunset is near midnight
        // or far from evening on the clock (`Location::sunset`). An
        // evening's sunset follows the solar noon nearest noon on the clock
        // that day, so it is never before the day's midnight: the moment is
        // never past the end of the date that begins at its own day's
        // sunset, and the sunset that began its date is at most two evenings
        // back.
        let mut evening = moment.date();
        // Check the range before any sunset is computed.
        let near = [
            location.previous_day_not_skipped(evening)?,
            evening,
            location.next_day_not_skipped(evening)?,
        ];
        if near.iter().all(|day| BadiDate::try_from(*day).is_err()) {
            return Err(BadiDateError::DateNotSupported);
        }
        // Where the last supported evening's sunset is after midnight on the
        // clock, the moment before it is already on the day after.
        evening = evening.min(last_day()?);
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
                let date = BadiDate::try_from(evening)?;
                return Ok(Self::within(moment, location, date, start, end));
            }
            (evening, end) = (before, start);
        }
    }

    /// The date time at `sunset`, the sunset of `evening` at `location`: the
    /// start of the date that ends on the next day the clock did not skip.
    fn at_sunset(
        location: &Location,
        evening: Date,
        sunset: ZonedDateTime,
    ) -> Result<Self, BadiDateError> {
        let ends_on = location.next_day_not_skipped(evening)?;
        let date = BadiDate::try_from(ends_on)?;
        let end = location.sunset(ends_on)?;
        Ok(Self::within(sunset.clone(), location, date, sunset, end))
    }

    /// `moment` at this location: on this date from its start to its end,
    /// else on the date in progress then.
    fn at_same_location(&self, moment: ZonedDateTime) -> Result<Self, BadiDateError> {
        if self.start <= moment && moment < self.end {
            Ok(Self {
                moment,
                ..self.clone()
            })
        } else {
            Self::at(moment, &self.location)
        }
    }

    /// The current moment at `location` ([`Self::at`] with
    /// [`Timestamp::now`]).
    ///
    /// # Panics
    ///
    /// Panics if the sunset calculation fails at this location, which
    /// requires a bug in the sun-position library.
    pub fn now(location: &Location) -> Self {
        Self::at(Timestamp::now(), location)
            .expect("the current time is always a supported Badí' date")
    }

    /// A moment already known to fall within `date` at `location`, from the
    /// sunset `start` to the sunset `end`.
    pub(crate) fn within(
        moment: ZonedDateTime,
        location: &Location,
        date: BadiDate,
        start: ZonedDateTime,
        end: ZonedDateTime,
    ) -> Self {
        Self {
            moment,
            location: location.clone(),
            date,
            start,
            end,
        }
    }

    /// The Badí‘ date in progress at the location.
    pub fn date(&self) -> BadiDate {
        self.date
    }

    /// The Badí‘ date and clock time at the location, without the location.
    pub fn local(&self) -> BadiDateTime {
        BadiDateTime::new(self.date(), self.time())
    }

    /// The clock time at the location.
    pub fn time(&self) -> Time {
        self.moment.time()
    }

    /// The moment, on the location's clock.
    pub fn zoned(&self) -> &ZonedDateTime {
        &self.moment
    }

    /// The location.
    pub fn location(&self) -> Location {
        self.location.clone()
    }

    /// Whether the location is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// The sunset that begins its date at its location
    /// ([`BadiDate::start`]).
    pub fn start(&self) -> BadiMoment {
        Self {
            moment: self.start.clone(),
            ..self.clone()
        }
    }

    /// The time elapsed since the sunset that began its date
    /// ([`Self::start`]), as the Báb dates His Declaration "when two hours
    /// and eleven minutes had passed on the eve" (Persian Bayán 2:7; sources
    /// in "Conversions" in `docs/design.md`). Elapsed time, so a
    /// daylight-saving change in between does not alter it.
    pub fn after_sunset(&self) -> SignedDuration {
        self.moment.timestamp() - self.start.timestamp()
    }

    /// How long its date lasts at its location: the time elapsed from the
    /// sunset that begins it ([`Self::start`]) to the one that ends it
    /// ([`Self::end`]). Close to 24 hours where the sun sets; where the day
    /// begins at a clock time, 23 or 25 hours across a daylight-saving
    /// change.
    pub fn day_duration(&self) -> SignedDuration {
        self.end.timestamp() - self.start.timestamp()
    }

    /// The sunset that ends its date at its location ([`BadiDate::end`]).
    pub fn end(&self) -> Result<BadiMoment, BadiDateError> {
        Self::at_sunset(&self.location, Date::from(self.date()), self.end.clone())
    }

    /// The sunrise at its location, as the Bahá’ís there keep it, on the
    /// Gregorian day its date ends on ([`Location::sunrise`]); the real one
    /// is [`Self::real_sunrise`]. For the next date's, call it on
    /// [`Self::end`]. At that moment, on the Badí‘ date in progress then: its
    /// own date, except on a clock so far from the Sun's time that the date
    /// ends before the clock time kept for sunrise.
    ///
    /// # Panics
    ///
    /// Panics if the sunrise calculation fails, which requires a bug in the
    /// sun-position library.
    pub fn sunrise(&self) -> BadiMoment {
        self.at_same_location(
            self.location
                .sunrise(Date::from(self.date))
                .expect("sunrise is always defined for a valid Badí' date and location"),
        )
        .expect("sunrise is always within the supported range")
    }

    /// The real sunrise at its location in the morning of the Gregorian day
    /// its date ends on ([`Location::real_sunrise`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::sunrise`]); `None` on a day the Sun does
    /// not rise. At that moment, on the Badí‘ date in progress then.
    ///
    /// # Panics
    ///
    /// Panics if the sunrise calculation fails, which requires a bug in the
    /// sun-position library.
    pub fn real_sunrise(&self) -> Option<BadiMoment> {
        let ends_on = Date::from(self.date());
        self.location
            .real_sunrise(ends_on)
            .expect("real sunrise search cannot fail for a valid location and date")
            .map(|moment| {
                self.at_same_location(moment)
                    .expect("real sunrise is always within the supported range")
            })
    }

    /// The solar noon at its location, as the Bahá’ís there keep it, on the
    /// Gregorian day its date ends on ([`Location::solar_noon`]); the real
    /// one is [`Self::real_solar_noon`]. For the next date's, call it on
    /// [`Self::end`]. On the Badí‘ date in progress then, as
    /// [`Self::sunrise`].
    ///
    /// # Panics
    ///
    /// Panics if the solar noon calculation fails, which requires a bug in
    /// the sun-position library.
    pub fn solar_noon(&self) -> BadiMoment {
        self.at_same_location(
            self.location
                .solar_noon(Date::from(self.date))
                .expect("solar noon is always defined for a valid Badí' date and location"),
        )
        .expect("solar noon is always within the supported range")
    }

    /// The real solar noon at its location on the Gregorian day its date
    /// ends on ([`Location::real_solar_noon`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::solar_noon`]). At that moment, on the
    /// Badí‘ date in progress then.
    ///
    /// # Panics
    ///
    /// Panics if the solar noon calculation fails, which requires a bug in
    /// the sun-position library.
    pub fn real_solar_noon(&self) -> BadiMoment {
        self.at_same_location(
            self.location
                .real_solar_noon(Date::from(self.date))
                .expect("real solar noon is always defined for a valid location and date"),
        )
        .expect("real solar noon is always within the supported range")
    }

    /// The real sunset at its location in the evening of the Gregorian day
    /// its date ends on ([`Location::real_sunset`]), whatever clock time the
    /// Bahá’ís there keep ([`Self::end`]); `None` on a day the Sun does not
    /// set. At that moment, on the Badí‘ date in progress then: the next
    /// date where the date ends at a clock time before the sunset.
    ///
    /// # Panics
    ///
    /// Panics if the sunset calculation fails, which requires a bug in the
    /// sun-position library.
    pub fn real_sunset(&self) -> Option<BadiMoment> {
        let ends_on = Date::from(self.date());
        self.location
            .real_sunset(ends_on)
            .expect("real sunset search cannot fail for a valid location and date")
            .map(|moment| {
                self.at_same_location(moment)
                    .expect("real sunset is always within the supported range")
            })
    }

    /// The midnight that begins the Gregorian day its date ends on, on its
    /// location's clock ([`BadiDate::midnight`]).
    ///
    /// # Errors
    ///
    /// As [`BadiDate::midnight`]: [`BadiDateError::DateNotSupported`]
    /// where the date in progress at that midnight is outside the supported
    /// years, as at 1 Bahá 1 BE on a clock far ahead of the sun.
    pub fn midnight(&self) -> Result<BadiMoment, BadiDateError> {
        self.date.midnight(&self.location)
    }

    /// The moment `delta` later, at the same location.
    pub fn checked_add(&self, delta: SignedDuration) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .timestamp()
            .checked_add(delta)
            // Jiff's overflow is not a range error to it, but is one here.
            .map_err(|_| BadiDateError::DateNotSupported)?;
        Self::at(moment, &self.location)
    }

    /// The moment `delta` earlier, at the same location.
    pub fn checked_sub(&self, delta: SignedDuration) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .timestamp()
            .checked_sub(delta)
            .map_err(|_| BadiDateError::DateNotSupported)?;
        Self::at(moment, &self.location)
    }
}

impl BadiDate {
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
    pub fn start(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let begins_on = self.evening_before()?;
        let sunset = location.sunset(begins_on)?;
        BadiMoment::at_sunset(location, begins_on, sunset)
    }

    /// The sunset at `location` that ends this date and begins the next one
    /// that happens there, on the location's clock.
    /// [`BadiDateError::DateNotSupported`] for the last supported date,
    /// since the next one is not.
    pub fn end(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let ends_on = Date::from(*self);
        let sunset = location.sunset(ends_on)?;
        BadiMoment::at_sunset(location, ends_on, sunset)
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
    pub fn sunrise(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        Ok(self.at_start(location)?.sunrise())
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
    pub fn solar_noon(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        Ok(self.at_start(location)?.solar_noon())
    }

    /// This date at `location`, at the moment it begins there.
    /// [`BadiDateError::DateNeverHappens`] if it never happens there.
    fn at_start(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let (start, end) = self.sunsets(location)?;
        if start == end {
            return Err(BadiDateError::DateNeverHappens(*self));
        }
        Ok(BadiMoment::within(
            start.clone(),
            location,
            *self,
            start,
            end,
        ))
    }

    /// The sunsets at `location` that begin and end this date
    /// ([`Location::sunset`]); the same moment if it never happens there.
    pub(crate) fn sunsets(
        &self,
        location: &Location,
    ) -> Result<(ZonedDateTime, ZonedDateTime), BadiDateError> {
        Ok((
            location.sunset(self.evening_before()?)?,
            location.sunset(Date::from(*self))?,
        ))
    }

    /// The Gregorian day before the one this date ends on: the evening its
    /// starting sunset falls in.
    fn evening_before(&self) -> Result<Date, BadiDateError> {
        Date::from(*self)
            .yesterday()
            .map_err(BadiDateError::from_jiff_range)
    }

    /// The midnight that begins the Gregorian day this date ends on, on the
    /// clock at `location`. If a daylight-saving change skips midnight, the
    /// first moment of that day. A date that never happens at the location
    /// (its clock skipped the day it ends on) has no midnight there:
    /// [`BadiDateError::DateNeverHappens`].
    pub fn midnight(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let ends_on = Date::from(*self);
        if location.clock_skipped(ends_on) {
            return Err(BadiDateError::DateNeverHappens(*self));
        }
        BadiMoment::at(location.on_clock(ends_on, Time::MIN)?, location)
    }
}

/// Moves keep the `Location` and the share of the day ("Arithmetic" in
/// `docs/design.md`): the moment lands as far through the new date, from
/// its starting sunset to its ending one, as it was through its own,
/// rounded down to the nanosecond. So it always lands on the new date,
/// whatever the clock shows. A date that never happens at the location
/// (its clock skipped the day it ends on) is
/// [`BadiDateError::DateNeverHappens`].
impl BadiDateLike for BadiMoment {
    fn date(&self) -> BadiDate {
        BadiMoment::date(self)
    }

    fn with_date(&self, date: BadiDate) -> Result<Self, BadiDateError> {
        let day = date.at_start(&self.location)?;
        // `after_sunset` is less than `day_duration`, so the moment lands
        // before the new date's end.
        let offset = self.after_sunset().as_nanos() * day.day_duration().as_nanos()
            / self.day_duration().as_nanos();
        let offset = i64::try_from(offset)
            .expect("a position within one Badí‘ day must fit in i64 nanoseconds");
        let moment = day
            .start
            .checked_add(SignedDuration::from_nanos(offset))
            .map_err(BadiDateError::from_jiff_range)?;
        Ok(Self { moment, ..day })
    }
}

impl From<BadiMoment> for ZonedDateTime {
    fn from(moment: BadiMoment) -> Self {
        moment.moment
    }
}

impl From<BadiMoment> for Timestamp {
    fn from(moment: BadiMoment) -> Self {
        moment.moment.timestamp()
    }
}

/// By the moment only, as in the [`BadiMoment`] docs, so not derived;
/// `Eq`, `PartialOrd`, `Ord` and `Hash` below follow it.
impl PartialEq for BadiMoment {
    fn eq(&self, other: &Self) -> bool {
        self.moment.timestamp() == other.moment.timestamp()
    }
}

impl Eq for BadiMoment {}

impl PartialOrd for BadiMoment {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BadiMoment {
    fn cmp(&self, other: &Self) -> Ordering {
        self.moment.timestamp().cmp(&other.moment.timestamp())
    }
}

impl Hash for BadiMoment {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.moment.timestamp().hash(state);
    }
}

#[derive(Deserialize, Serialize)]
struct Fields<M> {
    moment: M,
    location: Location,
}

/// The moment (RFC 3339, with its offset) and the location. RFC 3339
/// offsets have no seconds, so the clock time is written at the offset's
/// nearest minute: the moment stays exact.
impl Serialize for BadiMoment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let offset = self
            .moment
            .offset()
            .round(Unit::Minute)
            .map_err(serde::ser::Error::custom)?;
        Fields {
            moment: self
                .moment
                .timestamp()
                .display_with_offset(offset)
                .to_string(),
            location: self.location.clone(),
        }
        .serialize(serializer)
    }
}

/// Deserializes through [`BadiMoment::at`], so the Badí‘ date
/// is worked out again and checked.
impl<'de> Deserialize<'de> for BadiMoment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Fields { moment, location } = Fields::<String>::deserialize(deserializer)?;
        reject_second_60(&moment).map_err(serde::de::Error::custom)?;
        let moment: Timestamp = moment.parse().map_err(serde::de::Error::custom)?;
        Self::at(moment, &location).map_err(serde::de::Error::custom)
    }
}
