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

/// An exact instant in time at a [`Location`], paired with the Badí‘ date in
/// progress there.
///
/// This is the Badí‘ counterpart to [`jiff::ZonedDateTime`]. Use it for "now",
/// timestamps stored in a database, or local sunrise and sunset times.
///
/// Equality, ordering, and hashing compare only the underlying absolute
/// timestamp: the same instant at two different locations is equal even if
/// their local Badí‘ dates differ.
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
    /// Creates a `BadiMoment` for an instant at `location`.
    ///
    /// Accepts a [`Timestamp`], an owned [`ZonedDateTime`], or a borrowed
    /// `&ZonedDateTime`. The instant is converted to `location`'s time zone;
    /// any time zone on the input value is ignored.
    ///
    /// A moment at the exact instant of sunset belongs to the new Badí‘ day
    /// that begins at that sunset.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNotSupported`] if the local Badí‘ date falls
    ///   outside 1–1155 BE.
    /// - [`BadiDateError::CalculationFailed`] if the sunset calculation fails.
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

    /// Returns the current system time at `location`.
    ///
    /// Equivalent to `BadiMoment::at(Timestamp::now(), location)`.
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

    /// Returns the Badí‘ date in progress at this moment and location.
    pub fn date(&self) -> BadiDate {
        self.date
    }

    /// Returns the Badí‘ date and local wall-clock time, without the location.
    pub fn local(&self) -> BadiDateTime {
        BadiDateTime::new(self.date(), self.time())
    }

    /// Returns the local wall-clock time at the location.
    pub fn time(&self) -> Time {
        self.moment.time()
    }

    /// Returns the underlying instant on the location's clock.
    pub fn zoned(&self) -> &ZonedDateTime {
        &self.moment
    }

    /// Returns a clone of this moment's [`Location`].
    pub fn location(&self) -> Location {
        self.location.clone()
    }

    /// Returns `true` if this moment's [`Location`] is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// Returns the sunset (or fixed clock time) that begins this moment's
    /// Badí‘ date at its location.
    pub fn start(&self) -> BadiMoment {
        Self {
            moment: self.start.clone(),
            ..self.clone()
        }
    }

    /// Returns the elapsed time since the start of this Badí‘ day
    /// ([`Self::start`]).
    ///
    /// This is true elapsed duration, so a daylight saving time change between
    /// sunset and this moment does not shift it.
    pub fn after_sunset(&self) -> SignedDuration {
        self.moment.timestamp() - self.start.timestamp()
    }

    /// Returns the total elapsed duration of this Badí‘ day at its location,
    /// from [`Self::start`] to [`Self::end`].
    ///
    /// This is close to 24 hours where days follow sunset, or 23 / 25 hours
    /// across a daylight saving time change in regions that use fixed clock
    /// times.
    pub fn day_duration(&self) -> SignedDuration {
        self.end.timestamp() - self.start.timestamp()
    }

    /// Returns the sunset (or fixed clock time) that ends this moment's Badí‘
    /// date and begins the next one at its location.
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if this moment is on the
    /// last supported date (19 ‘Alá’ 1155 BE).
    pub fn end(&self) -> Result<BadiMoment, BadiDateError> {
        Self::at_sunset(&self.location, Date::from(self.date()), self.end.clone())
    }

    /// Returns the local sunrise for this Badí‘ date as observed at this
    /// location (real sunrise, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical sunrise everywhere, use [`Self::real_sunrise`].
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

    /// Returns the astronomical sunrise on the Gregorian day this Badí‘ date
    /// ends on, ignoring any fixed clock-time rule.
    ///
    /// Returns `Ok(None)` if the Sun does not rise on that day (polar day or
    /// polar night).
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

    /// Returns the local solar noon for this Badí‘ date as observed at this
    /// location (real solar noon, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical solar noon everywhere, use [`Self::real_solar_noon`].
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

    /// Returns the astronomical solar noon on the Gregorian day this Badí‘
    /// date ends on, ignoring any fixed clock-time rule.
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

    /// Returns the astronomical sunset in the evening of the Gregorian day
    /// this Badí‘ date ends on, ignoring any fixed clock-time rule.
    ///
    /// Returns `Ok(None)` if the Sun does not set on that day (polar day or
    /// polar night).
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

    /// Returns midnight (`00:00:00`) at the start of the Gregorian day this
    /// Badí‘ date ends on, on the location's clock.
    ///
    /// See [`BadiDate::midnight`] for daylight saving time and error details.
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if that midnight falls
    /// outside the supported years.
    pub fn midnight(&self) -> Result<BadiMoment, BadiDateError> {
        self.date.midnight(&self.location)
    }

    /// Adds an elapsed duration to this moment at the same location.
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if the resulting moment
    /// falls outside 1–1155 BE or overflows Jiff's timestamp range.
    pub fn checked_add(&self, delta: SignedDuration) -> Result<Self, BadiDateError> {
        let moment = self
            .moment
            .timestamp()
            .checked_add(delta)
            // Jiff's overflow is not a range error to it, but is one here.
            .map_err(|_| BadiDateError::DateNotSupported)?;
        Self::at(moment, &self.location)
    }

    /// Subtracts an elapsed duration from this moment at the same location.
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if the resulting moment
    /// falls outside 1–1155 BE or overflows Jiff's timestamp range.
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
    /// Returns the sunset (or fixed clock time) at `location` that begins this
    /// Badí‘ date.
    ///
    /// If `location`'s clock skipped the Gregorian day this date ends on (for
    /// example, Samoa on 30 December 2011), this date never happens there: it
    /// begins and ends at the same sunset, and the returned moment is on the
    /// next date.
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::CalculationFailed`] if the sunset calculation
    /// fails.
    pub fn start(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let begins_on = self.evening_before()?;
        let sunset = location.sunset(begins_on)?;
        BadiMoment::at_sunset(location, begins_on, sunset)
    }

    /// Returns the sunset (or fixed clock time) at `location` that ends this
    /// Badí‘ date and begins the next one.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNotSupported`] for the last supported date
    ///   (19 ‘Alá’ 1155 BE), because the next date is outside the supported range.
    /// - [`BadiDateError::CalculationFailed`] if the sunset calculation fails.
    pub fn end(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        let ends_on = Date::from(*self);
        let sunset = location.sunset(ends_on)?;
        BadiMoment::at_sunset(location, ends_on, sunset)
    }

    /// Returns the local sunrise during this Badí‘ date at `location`, as
    /// observed there (real sunrise, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical sunrise everywhere, see [`Location::real_sunrise`].
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNeverHappens`] if this date never happens at
    ///   `location`.
    /// - [`BadiDateError::CalculationFailed`] if the sunset calculation fails.
    pub fn sunrise(&self, location: &Location) -> Result<BadiMoment, BadiDateError> {
        Ok(self.at_start(location)?.sunrise())
    }

    /// Returns the local solar noon during this Badí‘ date at `location`, as
    /// observed there (real solar noon, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical solar noon everywhere, see [`Location::real_solar_noon`].
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNeverHappens`] if this date never happens at
    ///   `location`.
    /// - [`BadiDateError::CalculationFailed`] if the sunset calculation fails.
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

    /// Returns midnight (`00:00:00`) at the start of the Gregorian day this
    /// Badí‘ date ends on, on `location`'s clock.
    ///
    /// If a daylight saving time change skips `00:00:00`, returns the first
    /// valid moment of that day.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::DateNeverHappens`] if `location`'s clock skipped the
    ///   Gregorian day this date ends on.
    /// - [`BadiDateError::DateNotSupported`] if that midnight falls outside
    ///   1–1155 BE.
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
