use std::{cmp::Ordering, hash::Hash};
#[cfg(feature = "unstable-format")]
use std::{fmt, str::FromStr};

#[cfg(feature = "unstable-format")]
use jiff::tz::Offset;
use jiff::{
    SignedDuration, Span, Timestamp, ZonedDateTime,
    civil::{Date, Time},
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};

#[cfg(feature = "serde")]
use crate::location::BUNDLED;
use crate::{
    BadiArithmetic, BadiDate, BadiDateLike, BadiDateTime, Commemoration, CommemorationRule, Error,
    Location, error::InRange, location::NOON,
};
#[cfg(feature = "unstable-format")]
use crate::{LocalMoments, location::read_time_zone};

#[cfg(test)]
mod tests;

/// An exact instant in time at a [`Location`], paired with the Badí‘ date in
/// progress there.
///
/// This is the Badí‘ counterpart to [`jiff::ZonedDateTime`]. Use it for "now",
/// timestamps stored in a database, or local sunrise and sunset times.
///
/// # Formatting and parsing
///
/// With the `unstable-format` feature, `Display` writes the whole moment as
/// text and `FromStr` reads it back. Without the feature, print
/// [`local()`](Self::local) or [`zoned_date_time()`](Self::zoned_date_time).
///
/// ```
/// # #[cfg(feature = "unstable-format")]
/// # {
/// use badi_date::prelude::*;
/// use jiff::{civil::Time, tz};
///
/// let lima = Location::new(
///     Coordinates::new(-12.0464, -77.0428)?,
///     tz::get!("America/Lima"),
/// );
/// let feast = lima
///     .at(184, BadiMonth::Qawl, 1, Time::new(19, 0, 0, 0)?)?
///     .one()
///     .ok_or("19:00 doesn't come exactly once")?;
///
/// let text = feast.to_string();
/// assert_eq!(text, "184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W)");
///
/// let back: BadiMoment = text.parse()?;
/// assert_eq!(back, feast);
/// assert_eq!(back.location(), &lima);
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The text is the Badí‘ date, the local clock time, the UTC offset, the time
/// zone in brackets and the coordinates in parentheses. Two marks are added
/// only where they apply:
///
/// - `~` before the coordinates: the location is
///   [approximate](Location::is_approximate).
/// - `[2]` after the time zone selects the second of several instants with the
///   same Badí‘ date, local clock time and UTC offset, `[3]` the third, and so
///   on. Without an index, or with `[1]`, the text selects the first one.
///
///   When sunset moves later, a time just after the sunset that begins a date
///   can come again just before the sunset that ends it. The offset alone cannot tell these instants apart.
///
/// A time zone with no name is written as its offset at that moment. Enable the
/// `serde` feature to save moments; the [saved form](crate::serde) also has the Gregorian date and time.
///
/// # Comparison
///
/// Equality, ordering, and hashing compare only the underlying absolute
/// timestamp: the same instant at two different locations is equal even if
/// their local Badí‘ dates differ.
#[derive(Clone, Debug)]
pub struct BadiMoment {
    /// The Badí‘ date without clock time
    badi_date: BadiDate,
    /// The Jiff [`ZonedDateTime`]
    zoned_date_time: ZonedDateTime,
    /// The [`Location`] of this [`BadiMoment`]
    location: Location,
    /// The sunset [`ZonedDateTime`] that begins `badi_date` at `location`.
    start: ZonedDateTime,
    /// The sunset [`ZonedDateTime`] that ends `badi_date` at `location`.
    end: ZonedDateTime,
}

/// An iterator over periodic [`BadiMoment`] values, created by
/// [`BadiDateLike::series`].
///
/// Positive and negative periods yield strictly ordered instants, skipping a
/// duplicate when the location's clock skipped a civil date. It is exhausted
/// when the next value would exceed the limits of a [`Span`] or the supported
/// calendar.
#[derive(Clone, Debug)]
pub struct BadiMomentSeries {
    start: BadiMoment,
    prev: Option<Timestamp>,
    period: Span,
    step: i64,
}

impl Iterator for BadiMomentSeries {
    type Item = BadiMoment;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let span = self.period.checked_mul(self.step).ok()?;
            self.step = self.step.checked_add(1)?;
            let moment = self.start.checked_add(span).ok()?;
            if self.prev.is_none_or(|prev| {
                if self.period.is_positive() {
                    prev < moment.zoned_date_time().timestamp()
                } else if self.period.is_negative() {
                    prev > moment.zoned_date_time().timestamp()
                } else {
                    true
                }
            }) {
                self.prev = Some(moment.zoned_date_time().timestamp());
                return Some(moment);
            }
        }
    }
}

impl std::iter::FusedIterator for BadiMomentSeries {}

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
    /// - [`Error::DateNotSupported`] if the local Badí‘ date falls
    ///   outside 1–1155 BE.
    /// - [`Error::CalculationFailed`] if the sunset calculation fails.
    pub fn at(moment: impl Into<Timestamp>, location: &Location) -> Result<Self, Error> {
        let moment = location.zoned_date_time(moment.into());
        // The evening whose sunset began the date in progress: the clock's
        // day once its sunset has come, else the one before.
        let mut evening = moment.date();
        let mut end = location.sunset(evening)?;
        if end <= moment {
            // A moment at sunset belongs to the day that begins then.
            return Ok(Self {
                zoned_date_time: moment,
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

    /// The moment of `sunset`, the sunset of `evening` at `location`: the
    /// start of the date that ends on the next day the clock did not skip.
    fn at_sunset(location: &Location, evening: Date, sunset: ZonedDateTime) -> Result<Self, Error> {
        let ends_on = location.next_day_not_skipped(evening)?;
        let date = BadiDate::try_from(ends_on)?;
        let end = location.sunset(ends_on)?;
        Ok(Self::within(sunset.clone(), location, date, sunset, end))
    }

    /// `moment` at this location: on this date from its start to its end,
    /// else on the date in progress then.
    fn at_same_location(&self, moment: ZonedDateTime) -> Result<Self, Error> {
        if self.start <= moment && moment < self.end {
            Ok(Self {
                zoned_date_time: self.location.zoned_date_time(moment.timestamp()),
                ..self.clone()
            })
        } else {
            Self::at(moment, &self.location)
        }
    }

    /// The moment `find` gives at this location for this Badí‘ date, such as
    /// its sunrise ([`Location::sunrise`]).
    fn sun_time(&self, find: fn(&Location, Date) -> Result<ZonedDateTime, Error>) -> BadiMoment {
        find(&self.location, Date::from(self.badi_date))
            .and_then(|moment| self.at_same_location(moment))
            .expect("the Sun's times are defined on every supported date")
    }

    /// Returns the current moment at `location`: [`Self::at`] with
    /// [`Timestamp::now`].
    ///
    /// # Panics
    ///
    /// Panics if the system clock is set outside 1–1155 BE, and on
    /// `wasm32-unknown-unknown` as in [`jiff::Timestamp::now`], unless Jiff's
    /// `js` feature is enabled. A web application on that target should enable
    /// it in its own `Cargo.toml`, so that Jiff gets the time from JavaScript.
    pub fn now(location: &Location) -> Self {
        Self::at(Timestamp::now(), location)
            .expect("the current time is always a supported Badí‘ date")
    }

    /// A moment already known to fall within `date` at `location`, from the
    /// sunset `start` to the sunset `end`.
    pub(crate) fn within(
        zoned_date_time: ZonedDateTime,
        location: &Location,
        badi_date: BadiDate,
        start: ZonedDateTime,
        end: ZonedDateTime,
    ) -> Self {
        Self {
            zoned_date_time,
            location: location.clone(),
            badi_date,
            start,
            end,
        }
    }

    /// Returns the Badí‘ date in progress at this moment and location.
    pub fn badi_date(&self) -> BadiDate {
        self.badi_date
    }

    /// Returns the Badí‘ date and local wall-clock time, without the location.
    pub fn local(&self) -> BadiDateTime {
        BadiDateTime::new(self.badi_date(), self.time())
    }

    /// Returns the local wall-clock time at the location.
    pub fn time(&self) -> Time {
        self.zoned_date_time.time()
    }

    /// Returns the underlying instant on the location's clock.
    pub fn zoned_date_time(&self) -> &ZonedDateTime {
        &self.zoned_date_time
    }

    /// Returns this moment's [`Location`].
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// Returns `true` if this moment's [`Location`] is approximate.
    pub fn is_approximate(&self) -> bool {
        self.location.is_approximate()
    }

    /// Returns the sunset (or fixed clock time) that begins this moment's
    /// Badí‘ date at its location.
    pub fn start(&self) -> BadiMoment {
        Self {
            zoned_date_time: self.start.clone(),
            ..self.clone()
        }
    }

    /// Returns the elapsed time since the start of this Badí‘ day
    /// ([`Self::start`]).
    ///
    /// This is true elapsed duration, so a daylight saving time change between
    /// sunset and this moment does not shift it.
    pub fn after_sunset(&self) -> SignedDuration {
        self.zoned_date_time.timestamp() - self.start.timestamp()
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
    /// Returns [`Error::DateNotSupported`] if this moment is on the
    /// last supported date (19 ‘Alá’ 1155 BE).
    pub fn end(&self) -> Result<BadiMoment, Error> {
        Self::at_sunset(
            &self.location,
            Date::from(self.badi_date()),
            self.end.clone(),
        )
    }

    /// Returns the local sunrise for this Badí‘ date as observed at this
    /// location (real sunrise, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical sunrise everywhere, use [`Self::real_sunrise`].
    ///
    /// # Panics
    ///
    /// Panics if the sunrise calculation fails. [`Location::sunrise`] returns
    /// this failure as [`Error::CalculationFailed`].
    pub fn sunrise(&self) -> BadiMoment {
        self.sun_time(Location::sunrise)
    }

    /// Returns the astronomical sunrise on the Gregorian day this Badí‘ date
    /// ends on, ignoring any fixed clock-time rule, on the location's clock.
    /// For the Badí‘ date in progress then, pass it to [`Self::at`].
    ///
    /// Returns `None` if the Sun does not rise on that day (polar day or
    /// polar night).
    ///
    /// # Panics
    ///
    /// Panics if the sunrise calculation fails. [`Location::real_sunrise`]
    /// returns this failure as [`Error::CalculationFailed`].
    pub fn real_sunrise(&self) -> Option<ZonedDateTime> {
        self.location
            .real_sunrise(Date::from(self.badi_date))
            .expect("real sunrise search cannot fail for a valid location and date")
    }

    /// Returns the noon during this moment's Badí‘ date as observed at its
    /// location ([`Location::noon`]).
    ///
    /// # Panics
    ///
    /// Panics if the solar noon calculation fails. [`Location::noon`] returns
    /// this failure as [`Error::CalculationFailed`].
    pub fn noon(&self) -> BadiMoment {
        self.sun_time(Location::noon)
    }

    /// Returns the Sun's noon during this moment's Badí‘ date
    /// ([`Location::solar_noon`]).
    ///
    /// # Panics
    ///
    /// Panics if the solar noon calculation fails. [`Location::solar_noon`]
    /// returns this failure as [`Error::CalculationFailed`].
    pub fn solar_noon(&self) -> BadiMoment {
        self.sun_time(Location::solar_noon)
    }

    /// Returns the astronomical sunset in the evening of the Gregorian day
    /// this Badí‘ date ends on, ignoring any fixed clock-time rule, on the
    /// location's clock. For the Badí‘ date in progress then, pass it to
    /// [`Self::at`].
    ///
    /// Returns `None` if the Sun does not set on that day (polar day or
    /// polar night).
    ///
    /// # Panics
    ///
    /// Panics if the sunset calculation fails. [`Location::real_sunset`]
    /// returns this failure as [`Error::CalculationFailed`].
    pub fn real_sunset(&self) -> Option<ZonedDateTime> {
        self.location
            .real_sunset(Date::from(self.badi_date))
            .expect("real sunset search cannot fail for a valid location and date")
    }

    /// Returns the Sun's midnight during this moment's Badí‘ date
    /// ([`Location::solar_midnight`]).
    ///
    /// # Panics
    ///
    /// Panics if the solar midnight calculation fails.
    /// [`Location::solar_midnight`] returns this failure as
    /// [`Error::CalculationFailed`].
    pub fn solar_midnight(&self) -> BadiMoment {
        self.sun_time(Location::solar_midnight)
    }

    /// Returns noon in standard time on this moment's Badí‘ date: 12:00, or
    /// 13:00 on the clock during daylight saving time
    /// ([`BadiDate::standard_noon`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset calculation fails; see
    /// [`BadiDate::standard_noon`].
    pub fn standard_noon(&self) -> BadiMoment {
        self.badi_date.standard_noon(&self.location)
    }

    /// Returns midnight in standard time on this moment's Badí‘ date: 0:00, or
    /// 1:00 on the clock during daylight saving time
    /// ([`BadiDate::standard_midnight`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset calculation fails; see
    /// [`BadiDate::standard_midnight`].
    pub fn standard_midnight(&self) -> BadiMoment {
        self.badi_date.standard_midnight(&self.location)
    }

    /// Returns a [`Commemoration`] for `holy_day` at this moment's location,
    /// with the exact time filled in for rules that have one.
    pub(crate) fn commemoration_at_location(&self, holy_day: crate::BahaiHolyDay) -> Commemoration {
        let rule = holy_day.commemoration_rule();
        match &rule {
            CommemorationRule::AllDay => Commemoration::without_moment(holy_day),
            CommemorationRule::StandardTime(time) => {
                let moment = self
                    .badi_date
                    .at_standard_time(*time, &self.location)
                    .expect("standard time is within the calendar");
                Commemoration::with_moment(holy_day, moment)
            }
            CommemorationRule::AfterSunset(duration) => {
                let moment = self
                    .start
                    .checked_add(*duration)
                    .expect("2 hours after sunset is within the calendar");
                let moment = self
                    .at_same_location(self.location.zoned_date_time(moment.timestamp()))
                    .expect("after-sunset moment is on the same date");
                Commemoration::with_moment(holy_day, moment)
            }
        }
    }
}

impl BadiDate {
    /// Returns the sunset (or fixed clock time) at `location` that begins this
    /// Badí‘ date.
    ///
    /// If `location`'s clock skipped the Gregorian day this date ends on (for
    /// example, Samoa on 30 December 2011), this date never happens there, and
    /// the returned moment is the start of the next date that does.
    ///
    /// # Panics
    ///
    /// Panics if the sunset calculation fails. [`Location::sunset`] returns
    /// this failure as [`Error::CalculationFailed`].
    pub fn start(&self, location: &Location) -> BadiMoment {
        self.checked_start(location)
            .expect("a supported Badí‘ date always has a start")
    }

    /// [`Self::start`], with a failed calculation as an error.
    fn checked_start(&self, location: &Location) -> Result<BadiMoment, Error> {
        let begins_on = self.evening_before()?;
        let sunset = location.sunset(begins_on)?;
        BadiMoment::at_sunset(location, begins_on, sunset)
    }

    /// Returns the sunset (or fixed clock time) at `location` that ends this
    /// Badí‘ date and begins the next one.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] for the last supported date
    ///   (19 ‘Alá’ 1155 BE), because the next date is outside the supported range.
    /// - [`Error::CalculationFailed`] if the sunset calculation fails.
    pub fn end(&self, location: &Location) -> Result<BadiMoment, Error> {
        let ends_on = Date::from(*self);
        let sunset = location.sunset(ends_on)?;
        BadiMoment::at_sunset(location, ends_on, sunset)
    }

    /// Returns the local sunrise during this Badí‘ date at `location`, as
    /// observed there (real sunrise, or a fixed clock time in a [`ClockRegion`](crate::ClockRegion)
    /// or beyond 60°).
    ///
    /// For the astronomical sunrise everywhere, see [`Location::real_sunrise`].
    /// If this date never happens at `location`, returns the sunrise of the
    /// next date that does ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset or sunrise calculation fails.
    /// [`Location::sunset`] and [`Location::sunrise`] return these failures as
    /// [`Error::CalculationFailed`].
    pub fn sunrise(&self, location: &Location) -> BadiMoment {
        self.start(location).sunrise()
    }

    /// Returns the noon during this Badí‘ date at `location`, as observed
    /// there ([`Location::noon`]).
    ///
    /// If this date never happens at `location`, returns the noon of the next
    /// date that does ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset or solar noon calculation fails.
    /// [`Location::sunset`] and [`Location::noon`] return these failures as
    /// [`Error::CalculationFailed`].
    pub fn noon(&self, location: &Location) -> BadiMoment {
        self.start(location).noon()
    }

    /// Returns the Sun's noon during this Badí‘ date at `location`
    /// ([`Location::solar_noon`]).
    ///
    /// If this date never happens at `location`, returns the solar noon of the
    /// next date that does ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset or solar noon calculation fails.
    /// [`Location::sunset`] and [`Location::solar_noon`] return these failures
    /// as [`Error::CalculationFailed`].
    pub fn solar_noon(&self, location: &Location) -> BadiMoment {
        self.start(location).solar_noon()
    }

    /// The sunsets at `location` that begin and end this date
    /// ([`Location::sunset`]); the same moment if it never happens there.
    pub(crate) fn sunsets(
        &self,
        location: &Location,
    ) -> Result<(ZonedDateTime, ZonedDateTime), Error> {
        Ok((
            location.sunset(self.evening_before()?)?,
            location.sunset(Date::from(*self))?,
        ))
    }

    /// The Gregorian day before the one this date ends on: the evening its
    /// starting sunset falls in.
    fn evening_before(&self) -> Result<Date, Error> {
        Date::from(*self).yesterday().in_range()
    }

    /// Returns the Sun's midnight during this Badí‘ date at `location`
    /// ([`Location::solar_midnight`]).
    ///
    /// If this date never happens at `location`, returns the solar midnight of
    /// the next date that does ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset or solar midnight calculation fails.
    /// [`Location::sunset`] and [`Location::solar_midnight`] return these
    /// failures as [`Error::CalculationFailed`].
    pub fn solar_midnight(&self, location: &Location) -> BadiMoment {
        self.start(location).solar_midnight()
    }

    /// Returns noon in standard time: 12:00, or 13:00 on the clock during
    /// daylight saving time. For the Sun's noon, see [`Self::solar_noon`].
    ///
    /// "Standard" is standard time, the clock without daylight saving. It is
    /// the same rule everywhere, on this Badí‘ date at `location`: the one the
    /// National Spiritual Assembly of Norway gives for noon
    /// ([`ClockRegion::Norway`](crate::ClockRegion::Norway)). Where daylight
    /// saving is not an hour, the clock is ahead by what it is: 12:30 on Lord
    /// Howe Island.
    ///
    /// Standard time is the clock when it is least ahead, whichever half of
    /// the year the time zone data marks as daylight saving: Jiff's data
    /// marks Ireland's summer, an hour ahead; the main form of the IANA data
    /// marks its winter, an hour behind. Either way, noon in Dublin is 12:00
    /// in winter and 13:00 in summer. A clock that is always on daylight
    /// saving is kept as it is.
    ///
    /// If the clock jumped over 12:00 to a new standard time (as in Khartoum on
    /// 15 January 2000), returns the first moment after the jump. If this date
    /// never happens at `location`, returns noon on the next date that does
    /// ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset calculation fails. [`Location::sunset`]
    /// returns this failure as [`Error::CalculationFailed`].
    pub fn standard_noon(&self, location: &Location) -> BadiMoment {
        self.at_standard_time(NOON, location)
            .expect("noon is within the calendar")
    }

    /// Returns midnight in standard time: 0:00, or 1:00 on the clock during
    /// daylight saving time. For the Sun's midnight, see
    /// [`Self::solar_midnight`].
    ///
    /// It is on this Badí‘ date at `location`, before the date's noon, by the
    /// same rule as [`Self::standard_noon`].
    ///
    /// If the clock jumped over 0:00 to a new standard time (as in Abidjan on
    /// 1 January 1912), returns the first moment after the jump. If this date
    /// never happens at `location`, returns midnight on the next date that does
    /// ([`Self::start`]).
    ///
    /// # Panics
    ///
    /// Panics if the starting sunset calculation fails. [`Location::sunset`]
    /// returns this failure as [`Error::CalculationFailed`].
    pub fn standard_midnight(&self, location: &Location) -> BadiMoment {
        self.at_standard_time(Time::MIN, location)
            .expect("midnight is within the calendar")
    }

    /// This date at `time` in standard time, or the first moment after a jump
    /// over it.
    fn at_standard_time(&self, time: Time, location: &Location) -> Result<BadiMoment, Error> {
        let start = self.checked_start(location)?;
        let moment = location.on_clock(Date::from(start.badi_date), time)?;
        start.at_same_location(location.in_standard_time(moment, time)?)
    }
}

/// Moves keep the `Location` and the share of the day: the moment lands as
/// far through the new date, from its starting sunset to its ending one, as
/// it was through its own, rounded down to the nanosecond. Sunset moves from
/// day to day, so a clock time near sunset can fall on the new date twice or
/// never; the share falls on it exactly once. A date that never happens at
/// the location (its clock skipped the day it ends on) gives the next date
/// that does, as Jiff moves a skipped day to the day after it.
impl BadiDateLike for BadiMoment {
    type Series = BadiMomentSeries;

    fn series(&self, period: Span) -> Self::Series {
        BadiMomentSeries {
            start: self.clone(),
            prev: None,
            period,
            step: 0,
        }
    }

    fn date(&self) -> BadiDate {
        BadiMoment::badi_date(self)
    }

    fn holy_day(&self) -> Option<Commemoration> {
        let on_the_date = self.badi_date.holy_day()?;
        Some(self.commemoration_at_location(on_the_date.holy_day()))
    }

    fn checked_add<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        let amount = amount.into();
        let date = amount.move_date(self.badi_date)?;
        let moved = if date == self.badi_date {
            self.clone()
        } else {
            self.with_date(date)?
        };
        if !amount.has_time() {
            return Ok(moved);
        }
        let moment = amount.move_timestamp(moved.zoned_date_time.timestamp())?;
        moved.at_same_location(self.location.zoned_date_time(moment))
    }

    fn checked_add_gregorian<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        self.at_same_location(amount.into().move_gregorian_moment(&self.zoned_date_time)?)
    }

    fn with_date(&self, date: BadiDate) -> Result<Self, Error> {
        let day = date.checked_start(&self.location)?;
        // `after_sunset` is less than `day_duration`, so the moment lands
        // before the new date's end.
        let offset = self.after_sunset().as_nanos() * day.day_duration().as_nanos()
            / self.day_duration().as_nanos();
        let offset = i64::try_from(offset)
            .expect("a position within one Badí‘ day must fit in i64 nanoseconds");
        let moment = day
            .start
            .checked_add(SignedDuration::from_nanos(offset))
            .in_range()?;
        let moment = self.location.zoned_date_time(moment.timestamp());
        Ok(Self {
            zoned_date_time: moment,
            ..day
        })
    }
}

/// Those of `moments` at `offset`, in order: a moment's index in its text
/// counts these. Moments at another offset are told apart by the offset.
#[cfg(feature = "unstable-format")]
fn at_offset(
    moments: LocalMoments<BadiMoment>,
    offset: Offset,
) -> impl Iterator<Item = BadiMoment> {
    moments
        .into_iter()
        .filter(move |moment| moment.zoned_date_time.offset() == offset)
}

/// The index that `text` gives, from 1, or `None` if it is in another form.
/// A number too large to hold is past any moment.
#[cfg(feature = "unstable-format")]
fn read_index(text: &str) -> Option<usize> {
    let plain = text.bytes().all(|b| b.is_ascii_digit());
    (plain && !text.is_empty() && !text.starts_with('0'))
        .then(|| text.parse().unwrap_or(usize::MAX))
}

#[cfg(feature = "unstable-format")]
impl BadiMoment {
    /// This moment's index, from 1, among those of `moments` at its offset.
    fn index_in(&self, moments: LocalMoments<Self>) -> Option<usize> {
        at_offset(moments, self.zoned_date_time.offset())
            .position(|moment| moment == *self)
            .map(|before| before + 1)
    }

    /// The moment at `offset` with this index, from 1.
    fn with_index(moments: LocalMoments<Self>, offset: Offset, index: usize) -> Option<Self> {
        at_offset(moments, offset).nth(index - 1)
    }
}

/// Writes the text described in the [`BadiMoment`] docs.
#[cfg(feature = "unstable-format")]
impl fmt::Display for BadiMoment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.local())?;
        let offset_format = if self.zoned_date_time.offset().seconds() % 60 == 0 {
            "%:z"
        } else {
            "%::z"
        };
        write!(f, "{}", self.zoned_date_time.strftime(offset_format))?;
        write!(
            f,
            "{}",
            self.zoned_date_time
                .with_time_zone(self.location.time_zone().clone())
                .strftime("[%:Q]")
        )?;
        let moments = self.local().and_location(&self.location);
        let index = moments.ok().and_then(|moments| self.index_in(moments));
        match index.ok_or(fmt::Error)? {
            1 => {}
            later => write!(f, "[{later}]")?,
        }
        write!(
            f,
            "{}({})",
            if self.is_approximate() { "~" } else { "" },
            self.location.coordinates()
        )
    }
}

/// Reads the text that `Display` writes, described in the [`BadiMoment`]
/// docs.
///
/// # Errors
///
/// - [`Error::MomentTextInvalid`] if the parts are not laid out this way, such
///   as with one missing. Coordinates are never guessed from the time zone.
/// - [`Error::TextConflicting`] if the parts disagree: the clock time does not
///   come on that date at that place, or not at that offset.
/// - The part's own error if a part is wrong in itself, such as
///   [`Error::DayInvalid`], [`Error::TimeZoneTextInvalid`] or
///   [`Error::CoordinatesTextInvalid`].
#[cfg(feature = "unstable-format")]
impl FromStr for BadiMoment {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        /// The text before the last brackets, which end `text`, and in them.
        fn brackets(text: &str) -> Option<(&str, &str)> {
            text.strip_suffix(']')?.rsplit_once('[')
        }
        let invalid = || Error::MomentTextInvalid(text.to_string());
        // Each part is taken off the end in turn.
        let (rest, coordinates) = text
            .strip_suffix(')')
            .and_then(|text| text.split_once('('))
            .ok_or_else(invalid)?;
        let (rest, approximate) = match rest.strip_suffix('~') {
            Some(rest) => (rest, true),
            None => (rest, false),
        };
        let (rest, last) = brackets(rest).ok_or_else(invalid)?;
        let (rest, time_zone, index) = match brackets(rest) {
            Some((rest, time_zone)) => (rest, time_zone, read_index(last).ok_or_else(invalid)?),
            None => (rest, last, 1),
        };
        let (date, clock) = rest.split_once('T').ok_or_else(invalid)?;
        let sign = clock.find(['+', '-']).ok_or_else(invalid)?;
        let (local, offset) = rest.split_at(date.len() + 1 + sign);
        let offset = read_time_zone(offset)
            .ok()
            .and_then(|zone| zone.to_fixed_offset().ok())
            .ok_or_else(invalid)?;

        let location = Location::new(coordinates.parse()?, read_time_zone(time_zone)?);
        let location = if approximate {
            location.approximate()
        } else {
            location
        };
        let moments = local.parse::<BadiDateTime>()?.and_location(&location)?;
        Self::with_index(moments, offset, index).ok_or(Error::TextConflicting)
    }
}

impl From<BadiMoment> for ZonedDateTime {
    fn from(moment: BadiMoment) -> Self {
        moment.zoned_date_time
    }
}

impl From<BadiMoment> for Timestamp {
    fn from(moment: BadiMoment) -> Self {
        moment.zoned_date_time.timestamp()
    }
}

/// By the moment only, as in the [`BadiMoment`] docs, so not derived;
/// `Eq`, `PartialOrd`, `Ord` and `Hash` below follow it.
impl PartialEq for BadiMoment {
    fn eq(&self, other: &Self) -> bool {
        self.zoned_date_time.timestamp() == other.zoned_date_time.timestamp()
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
        self.zoned_date_time
            .timestamp()
            .cmp(&other.zoned_date_time.timestamp())
    }
}

impl Hash for BadiMoment {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.zoned_date_time.timestamp().hash(state);
    }
}

#[cfg(feature = "serde")]
impl Serialize for BadiMoment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // The text Jiff writes, but with the offset's seconds, if any, so
        // that the offset alone gives the exact instant. The time zone is
        // the location's: `moment` has another for years when the place had
        // no clock.
        let time_zone = self.location.time_zone().clone();
        let moment = format!(
            "{}{}",
            self.zoned_date_time.strftime("%FT%T%.f%:z"),
            self.zoned_date_time
                .with_time_zone(time_zone)
                .strftime("[%:Q]"),
        );
        let mut fields = serializer.serialize_struct("BadiMoment", 3)?;
        fields.serialize_field("badi_date", &self.badi_date)?;
        fields.serialize_field("zoned_date_time", &moment)?;
        fields.serialize_field("location", &self.location)?;
        fields.end()
    }
}

/// Deserializes through [`BadiMoment::at`], so the Badí‘ date is worked out
/// again from the moment. The saved `badi_date` is for readers, and is not used.
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for BadiMoment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Fields {
            // Ignore the `badi_date` field; `zoned_date_time` is the source of truth.
            #[serde(default, rename = "badi_date")]
            _badi_date: String,
            zoned_date_time: String,
            location: Location,
        }
        let fields = Fields::deserialize(deserializer)?;
        let (instant, time_zone) = fields
            .zoned_date_time
            .strip_suffix(']')
            .and_then(|text| text.split_once('['))
            .ok_or_else(|| {
                serde::de::Error::custom("the moment must end with its time zone in brackets")
            })?;
        let coordinates = fields.location.coordinates();
        Location::from_saved::<D::Error>(
            coordinates.latitude(),
            coordinates.longitude(),
            time_zone,
            fields.location.is_approximate(),
        )?;
        let instant: Timestamp = instant.parse().map_err(serde::de::Error::custom)?;
        // Jiff and other libraries round an offset's seconds. If the offset
        // is the time zone's own, rounded, Jiff gives the exact instant. If
        // it isn't, the time zone's rules have changed since the moment was
        // saved, and the offset gives the instant.
        let instant = jiff::fmt::temporal::DateTimeParser::new()
            .parse_zoned_datetime_with(&BUNDLED, &fields.zoned_date_time)
            .map_or(instant, |zoned| zoned.timestamp());
        Self::at(instant, &fields.location).map_err(serde::de::Error::custom)
    }
}
