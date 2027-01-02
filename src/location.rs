use std::hash::{Hash, Hasher};
#[cfg(any(
    feature = "chrono-compat",
    feature = "serde",
    feature = "unstable-format",
    test
))]
use std::sync::LazyLock;

#[cfg(any(
    feature = "chrono-compat",
    feature = "serde",
    feature = "unstable-format",
    test
))]
use jiff::tz::TimeZoneDatabase;
use jiff::{
    SignedDuration, Timestamp, ZonedDateTime,
    civil::{Date, DateTime, Time},
    tz::{self, AmbiguousOffset, TimeZone},
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};

use crate::{
    BadiDate, BadiMoment, BadiMonth, ClockRegion, Coordinates, Error, LocalMoments,
    badi_year::{last_day, naw_ruz},
    error::InRange,
    sun::SunEvent,
    zone_locations::zone_coordinates,
};

/// Noon on the clock: each evening's sunset is searched for from the mean
/// solar noon nearest it to the next.
pub(crate) const NOON: Time = Time::constant(12, 0, 0, 0);

/// The time zone data's abbreviation for a place with no clock: UTC stands in
/// for "locations while uninhabited", an offset "in some sense undefined"
/// (IANA, "Theory and pragmatics of the tz code and data",
/// <https://github.com/eggert/tz/blob/main/theory.html>, retrieved
/// 26 December 2026).
const NO_CLOCK: &str = "-00";

/// [`Error::DateNotSupported`] for a `day` before `first`, or after
/// the last supported day.
fn check_day(day: Date, first: Date) -> Result<(), Error> {
    if (first..=last_day()?).contains(&day) {
        Ok(())
    } else {
        Err(Error::DateNotSupported)
    }
}

/// A geographic location: [`Coordinates`], a Jiff [`TimeZone`], and whether
/// the coordinates are exact or approximate.
///
/// - **Coordinates** determine when each Badí‘ day begins (local sunset or a
///   [`ClockRegion`] rule).
/// - **Time zone** is the local clock used to read wall-clock times (such as
///   "19:00 on 1 Jamál") and to apply fixed clock times (such as 18:00) at
///   extreme latitudes.
///
/// Create an exact location with [`Location::new`], an approximate one from a
/// time zone's main city with [`Location::approximate_from_time_zone`], or an
/// approximate one from coarse device coordinates with
/// [`Location::new_approximate`]. The approximate flag is a label for callers:
/// it does not change the coordinates or any time calculations.
#[derive(Clone, Debug, Eq)]
pub struct Location {
    coordinates: Coordinates,
    time_zone: TimeZone,
    approximate: bool,
}

impl PartialEq for Location {
    fn eq(&self, other: &Self) -> bool {
        self.coordinates == other.coordinates
            && self.approximate == other.approximate
            && match (self.time_zone.iana_name(), other.time_zone.iana_name()) {
                (Some(ours), Some(theirs)) => ours == theirs,
                _ => self.time_zone == other.time_zone,
            }
    }
}

impl Hash for Location {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.coordinates.hash(state);
        self.approximate.hash(state);
        match self.time_zone.iana_name() {
            Some(name) => {
                0_u8.hash(state);
                name.hash(state);
            }
            None => {
                1_u8.hash(state);
                // Equal unnamed zones have the same representation here.
                // Unequal zones may collide, as Hash permits.
                format!("{:?}", self.time_zone).hash(state);
            }
        }
    }
}

impl Location {
    /// Ṭihrán, Iran (`35.6892° N, 51.3890° E`, `Asia/Tehran`): the reference
    /// point for Naw-Rúz and the Twin Holy Birthdays.
    pub const TEHRAN: Location = Location {
        coordinates: Coordinates::TEHRAN,
        time_zone: tz::get!("Asia/Tehran"),
        approximate: false,
    };

    /// Creates a location with exact coordinates and a time zone.
    pub fn new(coordinates: Coordinates, time_zone: TimeZone) -> Self {
        Self {
            coordinates,
            time_zone,
            approximate: false,
        }
    }

    /// Creates a location marked as approximate, for example from
    /// reduced-precision coordinates supplied by a device's location service
    /// for privacy. The coordinates are kept as given and are not rounded or
    /// otherwise changed by the flag.
    pub fn new_approximate(coordinates: Coordinates, time_zone: TimeZone) -> Self {
        Self {
            approximate: true,
            ..Self::new(coordinates, time_zone)
        }
    }

    /// Creates an approximate location using the main city of `time_zone` from
    /// the Internet Assigned Numbers Authority's (IANA) `zone.tab` (or
    /// `zone1970.tab` for zones not in `zone.tab`).
    ///
    /// Legacy alias names such as `US/Mountain` resolve to their canonical
    /// zone's city.
    ///
    /// # Errors
    ///
    /// Returns [`Error::TimeZoneHasNoLocation`] for zones with no
    /// geographic city, such as `UTC` or fixed offsets (`Etc/GMT-14` through
    /// `Etc/GMT+12`).
    pub fn approximate_from_time_zone(time_zone: TimeZone) -> Result<Self, Error> {
        Ok(Self::new_approximate(
            zone_coordinates(&time_zone)?,
            time_zone,
        ))
    }

    /// Returns this location marked as approximate, keeping its coordinates
    /// and time zone unchanged. Use it when coordinates already come from an
    /// approximate source, such as a device's coarse-location setting.
    pub fn approximate(self) -> Self {
        Self {
            approximate: true,
            ..self
        }
    }

    /// Returns `true` if this location is marked as approximate: constructed
    /// with [`Self::approximate_from_time_zone`] or [`Self::new_approximate`],
    /// or marked with [`Self::approximate`]. The flag records how the
    /// coordinates were obtained; it affects equality and serialization, not
    /// date or solar-time calculations.
    pub fn is_approximate(&self) -> bool {
        self.approximate
    }

    /// Returns the location's World Geodetic System 1984 (WGS-84) [`Coordinates`].
    pub fn coordinates(&self) -> Coordinates {
        self.coordinates
    }

    /// Returns the location's [`TimeZone`].
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    /// Returns the [`ClockRegion`] containing this location, if any.
    ///
    /// Returns `None` outside all national clock regions.
    pub fn clock_region(&self) -> Option<ClockRegion> {
        ClockRegion::at(self.coordinates)
    }

    /// Resolves a wall-clock `time` on the Badí‘ date (`year`, `month`, `day`)
    /// at this location.
    ///
    /// Shorthand for `BadiDate::new(year, month, day)?.and_time(time).and_location(self)`.
    /// Returns [`LocalMoments::None`], [`LocalMoments::One`],
    /// [`LocalMoments::Two`], or [`LocalMoments::Multiple`].
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] or [`Error::DayInvalid`]
    ///   if the date is invalid.
    /// - [`Error::CalculationFailed`] if the sunset calculation fails.
    pub fn at(
        &self,
        year: u16,
        month: BadiMonth,
        day: u16,
        time: Time,
    ) -> Result<LocalMoments<BadiMoment>, Error> {
        BadiDate::new(year, month, day)?
            .and_time(time)
            .and_location(self)
    }

    /// Returns the current moment at this location: a shorthand for
    /// [`BadiMoment::now`](crate::BadiMoment::now).
    ///
    /// # Panics
    ///
    /// Panics if the system clock is set outside 1–1155 BE, and on
    /// `wasm32-unknown-unknown` as in [`jiff::Timestamp::now`], unless Jiff's
    /// `js` feature is enabled. A web application on that target should enable
    /// it in its own `Cargo.toml`, so that Jiff gets the time from JavaScript.
    pub fn now(&self) -> BadiMoment {
        BadiMoment::now(self)
    }

    /// Returns the sunset in the evening of Gregorian `day` as observed at
    /// this location, which ends the Badí‘ date ending on `day` and begins the
    /// next one.
    ///
    /// Uses the astronomical sunset ([`Self::real_sunset`]), or a fixed clock
    /// time in a [`ClockRegion`] or beyond 60° north or south. If the location's clock
    /// skipped `day` (for example, Samoa on 30 December 2011), returns the
    /// previous evening's sunset.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `day` is before 20 March 1844
    ///   or after 19 March 2999 (19 ‘Alá’ 1155 BE).
    /// - [`Error::CalculationFailed`] if the sunset calculation fails.
    pub fn sunset(&self, day: Date) -> Result<ZonedDateTime, Error> {
        // The first evening is the one that begins 1 Bahá 1 BE.
        let first = naw_ruz(1)?.yesterday().in_range()?;
        check_day(day, first)?;
        SunEvent::Sunset.at(self, self.this_or_previous_day_not_skipped(day)?)
    }

    /// Returns the sunrise in the morning of Gregorian `day` as observed at
    /// this location (real sunrise, or a fixed clock time in a [`ClockRegion`]
    /// or beyond 60° north or south).
    ///
    /// If the location's clock skipped `day`, returns the next non-skipped
    /// day's sunrise.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `day` is before 21 March 1844
    ///   or after 19 March 2999 (19 ‘Alá’ 1155 BE).
    /// - [`Error::CalculationFailed`] if the sunrise calculation fails.
    pub fn sunrise(&self, day: Date) -> Result<ZonedDateTime, Error> {
        check_day(day, naw_ruz(1)?)?;
        SunEvent::Sunrise.at(self, self.this_or_next_day_not_skipped(day)?)
    }

    /// Returns the noon on Gregorian `day` as observed at this location. It
    /// goes with [`Self::sunrise`]: the solar noon ([`Self::solar_noon`]) when
    /// sunrise goes by the Sun on `day`, or 12:00 standard time, 13:00 on the
    /// clock during daylight saving time, when sunrise goes by the clock
    /// ([why](crate::guide::clock_regions#clock-times-in-the-far-north-and-south)).
    ///
    /// If the location's clock skipped `day`, returns the next non-skipped
    /// day's noon.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `day` is before 21 March 1844
    ///   or after 19 March 2999 (19 ‘Alá’ 1155 BE).
    /// - [`Error::CalculationFailed`] if the solar noon calculation
    ///   fails.
    pub fn noon(&self, day: Date) -> Result<ZonedDateTime, Error> {
        check_day(day, naw_ruz(1)?)?;
        let day = self.this_or_next_day_not_skipped(day)?;
        if SunEvent::Sunrise.by_clock(self, day).is_some() {
            self.in_standard_time(self.on_clock(day, NOON)?, NOON)
        } else {
            self.solar_noon(day)
        }
    }

    /// Returns the solar noon on Gregorian `day`: when the Sun crosses the
    /// local meridian, the north-south line, close to its highest point.
    ///
    /// It is the Sun's everywhere, and comes every day, even during polar day
    /// or polar night. If the location's clock skipped `day`, returns the next
    /// non-skipped day's solar noon.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `day` is before 21 March 1844
    ///   or after 19 March 2999 (19 ‘Alá’ 1155 BE).
    /// - [`Error::CalculationFailed`] if the solar noon calculation
    ///   fails.
    pub fn solar_noon(&self, day: Date) -> Result<ZonedDateTime, Error> {
        check_day(day, naw_ruz(1)?)?;
        let mean = self.mean_solar_noon(self.this_or_next_day_not_skipped(day)?)?;
        let noon = self.coordinates.solar_noon_near(mean)?;
        Ok(self.zoned_date_time(noon.timestamp()))
    }

    /// Returns the solar midnight in the night before Gregorian `day`'s solar
    /// noon: when the Sun crosses the opposite side of the local meridian,
    /// close to its lowest point.
    ///
    /// It is the Sun's everywhere, and comes every day, even during polar day
    /// or polar night. It can come before 0:00 on the clock. If the location's
    /// clock skipped `day`, returns the next non-skipped day's solar midnight.
    ///
    /// # Errors
    ///
    /// Same as [`Self::solar_noon`].
    pub fn solar_midnight(&self, day: Date) -> Result<ZonedDateTime, Error> {
        check_day(day, naw_ruz(1)?)?;
        let mean = self
            .mean_solar_noon(self.this_or_next_day_not_skipped(day)?)?
            .checked_sub(SignedDuration::from_hours(12))
            .in_range()?;
        let midnight = self.coordinates.solar_midnight_near(mean)?;
        Ok(self.zoned_date_time(midnight.timestamp()))
    }

    /// Returns the astronomical sunset in the evening of Gregorian `date`
    /// (Sun's center 50′ below a sea-level horizon, as the
    /// [United States Naval Observatory](https://aa.usno.navy.mil/faq/RST_defs) defines
    /// it), ignoring any fixed clock-time rule.
    ///
    /// Returns `Ok(None)` if the Sun does not set on that day (polar day or
    /// polar night). The evening window runs from the solar noon nearest
    /// clock noon on `date` to the next solar noon.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `date` is before about the year
    ///   −500 or after the first days of the year 3000, where the estimate of
    ///   the Earth's rotation ends.
    /// - [`Error::CalculationFailed`] if the sunset calculation fails.
    pub fn real_sunset(&self, date: Date) -> Result<Option<ZonedDateTime>, Error> {
        let (start, end) = self.evening(self.this_or_previous_day_not_skipped(date)?)?;
        let sunset = self.coordinates.sunset_between(start, end)?;
        Ok(sunset.map(|sunset| self.zoned_date_time(sunset.timestamp())))
    }

    /// Returns the astronomical sunrise in the morning of Gregorian `date`
    /// (Sun's center 50′ below a sea-level horizon), ignoring any fixed
    /// clock-time rule.
    ///
    /// Returns `Ok(None)` if the Sun does not rise on that day (polar day or
    /// polar night). The morning window runs from the previous day's solar
    /// noon to `date`'s solar noon.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] outside the same years as
    ///   [`Self::real_sunset`].
    /// - [`Error::CalculationFailed`] if the sunrise calculation fails.
    pub fn real_sunrise(&self, date: Date) -> Result<Option<ZonedDateTime>, Error> {
        let date = self.this_or_next_day_not_skipped(date)?;
        let start = self.mean_solar_noon(self.previous_day_not_skipped(date)?)?;
        let end = self.mean_solar_noon(date)?;
        let sunrise = self.coordinates.sunrise_between(start, end)?;
        Ok(sunrise.map(|sunrise| self.zoned_date_time(sunrise.timestamp())))
    }

    /// Returns the [`Commemoration`](crate::Commemoration) for `holy_day` in
    /// Badí‘ `year` at this location, with the exact time filled in for rules
    /// that have one ([`CommemorationRule::StandardTime`](crate::CommemorationRule::StandardTime)
    /// and [`CommemorationRule::AfterSunset`](crate::CommemorationRule::AfterSunset)).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if `year` is outside 1–1155 BE.
    pub fn holy_day(
        &self,
        holy_day: crate::BahaiHolyDay,
        year: u16,
    ) -> Result<crate::Commemoration, Error> {
        let date = holy_day.badi_date(year)?;
        let moment = date.start(self);
        Ok(moment.commemoration_at_location(holy_day))
    }

    /// The error for no `event` at this location on the Gregorian `day`.
    pub(crate) fn no_sun_event(&self, event: SunEvent, day: Date) -> Error {
        let coordinates = self.coordinates.pretty_text();
        let time_zone = self.time_zone.iana_name().unwrap_or("fixed offset");
        Error::CalculationFailed(match event {
            SunEvent::Sunrise => {
                format!("no sunrise at {coordinates} in the morning of {day} ({time_zone})")
            }
            SunEvent::Sunset => {
                format!("no sunset at {coordinates} in the evening of {day} ({time_zone})")
            }
        })
    }

    /// The evening of `date`: from its mean solar noon to the mean solar noon
    /// of the next day the clock did not skip.
    fn evening(&self, date: Date) -> Result<(ZonedDateTime, ZonedDateTime), Error> {
        Ok((
            self.mean_solar_noon(date)?,
            self.mean_solar_noon(self.next_day_not_skipped(date)?)?,
        ))
    }

    /// The mean solar noon at this location nearest to noon on its clock on
    /// `date` ([`Coordinates::mean_solar_noon`]).
    fn mean_solar_noon(&self, date: Date) -> Result<ZonedDateTime, Error> {
        self.coordinates.mean_solar_noon(self.on_clock(date, NOON)?)
    }

    /// `date` if this location's clock did not skip it, or else the next day
    /// it did not skip.
    pub(crate) fn this_or_next_day_not_skipped(&self, date: Date) -> Result<Date, Error> {
        if self.clock_skipped(date) {
            self.next_day_not_skipped(date)
        } else {
            Ok(date)
        }
    }

    /// `date` if this location's clock did not skip it, or else the last day
    /// before it that it did not skip.
    fn this_or_previous_day_not_skipped(&self, date: Date) -> Result<Date, Error> {
        if self.clock_skipped(date) {
            self.previous_day_not_skipped(date)
        } else {
            Ok(date)
        }
    }

    /// Whether the place had a clock at `timestamp` ([`NO_CLOCK`]).
    fn has_clock(&self, timestamp: Timestamp) -> bool {
        self.time_zone.to_offset_info(timestamp).abbreviation() != NO_CLOCK
    }

    /// This location's clock at `timestamp`: its time zone, or, before the
    /// place had a clock ([`NO_CLOCK`]), the first real standard time it gets.
    fn clock_at(&self, timestamp: Timestamp) -> TimeZone {
        if self.has_clock(timestamp) {
            return self.time_zone.clone();
        }
        self.time_zone
            .following(timestamp)
            .find(|change| change.abbreviation() != NO_CLOCK && !change.dst().is_dst())
            .map_or_else(
                || self.time_zone.clone(),
                |change| TimeZone::fixed(change.offset()),
            )
    }

    /// `timestamp` on this location's clock ([`Self::clock_at`]).
    pub(crate) fn zoned_date_time(&self, timestamp: Timestamp) -> ZonedDateTime {
        timestamp.to_zoned_datetime(self.clock_at(timestamp))
    }

    /// How this location's clock shows `civil`: once, twice or never. Around
    /// a clock change, the time zone gives the offsets before and after it;
    /// near the years without a clock, they are found from
    /// [`Self::clock_at`]. Each counts only if the clock is at it at the
    /// moment it gives.
    fn offsets(&self, civil: DateTime) -> Result<AmbiguousOffset, Error> {
        // Every clock is within 14 hours of UTC.
        let near = |hours| {
            tz::Offset::UTC
                .to_timestamp(civil)
                .and_then(|utc| utc.checked_add(SignedDuration::from_hours(hours)))
                .in_range()
        };
        let (earlier, later) = (near(-14)?, near(14)?);
        let offset_at = |timestamp| self.clock_at(timestamp).to_offset(timestamp);
        let (before, after) = if self.has_clock(earlier) && self.has_clock(later) {
            match self.time_zone.to_ambiguous_timestamp(civil).offset() {
                once @ AmbiguousOffset::Unambiguous { .. } => return Ok(once),
                AmbiguousOffset::Gap { before, after }
                | AmbiguousOffset::Fold { before, after } => (before, after),
            }
        } else {
            (offset_at(earlier), offset_at(later))
        };
        // A time zone's rule for the years after its last listed change can
        // name an hour as repeated that the clock showed once: Nuuk, 23:00 on
        // 28 October 2023, in Jiff@1.
        let shown = |offset: tz::Offset| {
            offset
                .to_timestamp(civil)
                .is_ok_and(|timestamp| offset_at(timestamp) == offset)
        };
        Ok(match (shown(before), shown(after)) {
            (true, true) if before != after => AmbiguousOffset::Fold { before, after },
            (true, _) => AmbiguousOffset::Unambiguous { offset: before },
            (false, true) => AmbiguousOffset::Unambiguous { offset: after },
            (false, false) => AmbiguousOffset::Gap { before, after },
        })
    }

    /// The moment this location's clock shows `civil`, at `offset` from UTC.
    fn at_offset(&self, civil: DateTime, offset: tz::Offset) -> Result<ZonedDateTime, Error> {
        offset
            .to_timestamp(civil)
            .map(|timestamp| self.zoned_date_time(timestamp))
            .in_range()
    }

    /// Resolves one civil date-time without applying a gap correction.
    pub(crate) fn resolve(
        &self,
        date: Date,
        time: Time,
    ) -> Result<LocalMoments<ZonedDateTime>, Error> {
        let civil = date.to_datetime(time);
        let at = |offset| self.at_offset(civil, offset);
        Ok(match self.offsets(civil)? {
            AmbiguousOffset::Unambiguous { offset } => LocalMoments::One(at(offset)?),
            AmbiguousOffset::Gap { .. } => LocalMoments::None,
            // The clock moved back, so its offset before is the larger,
            // and gives the earlier moment.
            AmbiguousOffset::Fold { before, after } => LocalMoments::Two {
                earlier: at(before)?,
                later: at(after)?,
            },
        })
    }

    /// The moment `time` on `date` on this location's clock. If a
    /// daylight-saving change skips that time, the first valid time after
    /// it. `date` must be a day the clock did not skip
    /// ([`Self::clock_skipped`]). [`Error::DateNotSupported`] past
    /// the end of Jiff's range.
    pub(crate) fn on_clock(&self, date: Date, time: Time) -> Result<ZonedDateTime, Error> {
        // Moving past a gap belongs only to clock-based sunrise, noon and
        // midnight. Ordinary local resolution returns `LocalMoments::None`.
        let civil = date.to_datetime(time);
        let after = match self.offsets(civil)? {
            AmbiguousOffset::Unambiguous { offset }
            | AmbiguousOffset::Fold { before: offset, .. } => {
                return self.at_offset(civil, offset);
            }
            AmbiguousOffset::Gap { after, .. } => after,
        };
        // Read with the offset kept after the gap, a skipped time falls just
        // before the clock change, so the next change is the gap's end.
        let before_change = self.at_offset(civil, after)?.timestamp();
        self.time_zone
            .following(before_change)
            .next()
            .map(|change| change.timestamp().to_zoned_datetime(self.time_zone.clone()))
            .ok_or(Error::DateNotSupported)
    }

    /// `time` in standard time on the day of `moment`, which is `time` as this
    /// location's clock shows it ([`Self::on_clock`]): while the clock is
    /// ahead of standard time, later on the clock by as much as it is ahead,
    /// usually an hour. Standard time is the clock when it is least ahead,
    /// however the time zone data marks it ([`BadiDate::standard_noon`]).
    pub(crate) fn in_standard_time(
        &self,
        moment: ZonedDateTime,
        time: Time,
    ) -> Result<ZonedDateTime, Error> {
        let now = moment.timestamp();
        let zone = &self.time_zone;
        let standard = if zone.to_offset_info(now).dst().is_dst() {
            // The standard time the clock goes back to when daylight saving
            // ends, as the standard time can change when it begins
            // (Scoresbysund, March 2024). If the clock never goes back,
            // because daylight saving became the standard time (Istanbul,
            // 2016), the one before it.
            zone.following(now)
                .find(|change| !change.dst().is_dst())
                .filter(|change| change.offset() < moment.offset())
                .or_else(|| zone.preceding(now).find(|change| !change.dst().is_dst()))
        } else {
            // Marked as standard time, the clock is still the one ahead if
            // the time it changes to next is marked as daylight saving and
            // is behind the standard times on both sides of it. Behind only
            // the one before it, it is a new standard time's daylight saving
            // (Kyiv, September 1941, from Moscow time to German summer time).
            let mut changes = zone.following(now);
            changes
                .next()
                .filter(|next| next.dst().is_dst() && next.offset() < moment.offset())
                .filter(|next| {
                    changes
                        .find(|change| !change.dst().is_dst())
                        .is_some_and(|after| next.offset() < after.offset())
                })
        };
        match standard.filter(|change| change.offset() < moment.offset()) {
            Some(standard) => self.at_offset(moment.date().to_datetime(time), standard.offset()),
            None => Ok(moment),
        }
    }

    /// Whether this location's clock skipped `date`. A zone that moved
    /// across the date line skipped a whole day: Samoa's clocks went from
    /// Thursday 29 December 2011 to Saturday 31 December. A shorter change
    /// at noon, as Khartoum's hour on 15 January 2000, skips no day.
    pub(crate) fn clock_skipped(&self, date: Date) -> bool {
        match self.offsets(date.to_datetime(NOON)) {
            Ok(AmbiguousOffset::Gap { before, after }) => {
                after.seconds() - before.seconds() >= 86_400
            }
            _ => false,
        }
    }

    /// The first day after `date` that this location's clock did not skip.
    pub(crate) fn next_day_not_skipped(&self, date: Date) -> Result<Date, Error> {
        let mut next = date.tomorrow().in_range()?;
        while self.clock_skipped(next) {
            next = next.tomorrow().in_range()?;
        }
        Ok(next)
    }

    /// The last day before `date` that this location's clock did not skip.
    pub(crate) fn previous_day_not_skipped(&self, date: Date) -> Result<Date, Error> {
        let mut previous = date.yesterday().in_range()?;
        while self.clock_skipped(previous) {
            previous = previous.yesterday().in_range()?;
        }
        Ok(previous)
    }
}

/// Jiff's bundled time zone database. `TimeZone::get` would read the host's
/// files in a program that turns on Jiff's default features, as Cargo joins
/// the features of every user of a crate.
#[cfg(any(
    feature = "chrono-compat",
    feature = "serde",
    feature = "unstable-format",
    test
))]
pub(crate) static BUNDLED: LazyLock<TimeZoneDatabase> = LazyLock::new(TimeZoneDatabase::bundled);

/// The time zone that `text` names: an IANA name or a fixed offset. Jiff also
/// reads `Etc/Unknown`, which names no clock, and POSIX rules, which a
/// [`Location`]'s text never has.
#[cfg(any(feature = "serde", feature = "unstable-format"))]
pub(crate) fn read_time_zone(text: &str) -> Result<TimeZone, Error> {
    let time_zone =
        jiff::fmt::temporal::DateTimeParser::new().parse_time_zone_with(&BUNDLED, text)?;
    if time_zone.is_unknown()
        || (time_zone.iana_name().is_none() && time_zone.to_fixed_offset().is_err())
    {
        return Err(Error::TimeZoneTextInvalid(text.to_string()));
    }
    Ok(time_zone)
}

#[cfg(feature = "serde")]
impl Location {
    /// The time zone as it is saved: its IANA name or its fixed offset. An
    /// error for a clock with neither.
    pub(crate) fn saved_time_zone<E: serde::ser::Error>(&self) -> Result<String, E> {
        if let Some(name) = self.time_zone.iana_name() {
            Ok(name.to_string())
        } else if self.time_zone.is_unknown() {
            Err(E::custom(
                "an unknown time zone has no stable serialized representation",
            ))
        } else {
            self.time_zone
                .to_fixed_offset()
                .map(|offset| offset.to_string())
                .map_err(E::custom)
        }
    }

    /// `approximate` as it is saved: text formats leave it out when it is
    /// false. Binary formats may have no field names to tell that it is
    /// missing, so they always have it.
    pub(crate) fn saved_approximate<S: Serializer>(&self, serializer: &S) -> Option<bool> {
        (self.approximate || !serializer.is_human_readable()).then_some(self.approximate)
    }

    /// A location from its saved parts, checked.
    pub(crate) fn from_saved<E: serde::de::Error>(
        latitude: f64,
        longitude: f64,
        time_zone: &str,
        approximate: bool,
    ) -> Result<Self, E> {
        Ok(Self {
            time_zone: read_time_zone(time_zone).map_err(E::custom)?,
            coordinates: Coordinates::new(latitude, longitude).map_err(E::custom)?,
            approximate,
        })
    }
}

#[cfg(feature = "serde")]
impl Serialize for Location {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let time_zone = self.saved_time_zone()?;
        let approximate = self.saved_approximate(&serializer);
        let len = 3 + usize::from(approximate.is_some());
        let mut fields = serializer.serialize_struct("Location", len)?;
        fields.serialize_field("latitude", &self.coordinates.latitude())?;
        fields.serialize_field("longitude", &self.coordinates.longitude())?;
        fields.serialize_field("time_zone", &time_zone)?;
        if let Some(approximate) = approximate {
            fields.serialize_field("approximate", &approximate)?;
        }
        fields.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Location {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Fields {
            latitude: f64,
            longitude: f64,
            time_zone: String,
            #[serde(default)]
            approximate: bool,
        }
        let Fields {
            latitude,
            longitude,
            time_zone,
            approximate,
        } = Fields::deserialize(deserializer)?;
        Self::from_saved(latitude, longitude, &time_zone, approximate)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        assert_matches,
        collections::{HashSet, hash_map::DefaultHasher},
        hash::{Hash, Hasher},
    };

    use jiff::{
        SignedDuration,
        civil::{Date, date},
        tz::{self, TimeZone},
    };

    use super::BUNDLED;
    use crate::{
        BadiDate, BadiMoment, BadiMonth, ClockRegion, Coordinates, Error, Location,
        sun::SunEvent,
        test_support::{ending, location, moment, near_usno},
    };

    /// New York's clock as a POSIX rule.
    const NEW_YORK_POSIX: &str = "EST5EDT,M3.2.0,M11.1.0";

    /// Lima, Peru.
    fn lima() -> Location {
        location(-12.0464, -77.0428, tz::get!("America/Lima"))
    }

    #[test]
    fn known_place() {
        let coordinates = Coordinates::new(-12.0464, -77.0428).unwrap();
        let location = Location::new(coordinates, tz::get!("America/Lima"));
        assert_eq!(location.coordinates(), coordinates);
        assert_eq!(location.time_zone(), &tz::get!("America/Lima"));
        assert!(!location.is_approximate());
    }

    #[test]
    fn equal_locations_hash_alike_across_zone_representations() {
        fn hash(location: &Location) -> u64 {
            let mut hasher = DefaultHasher::new();
            location.hash(&mut hasher);
            hasher.finish()
        }

        let lima = lima().coordinates();
        let new_york = Coordinates::new(40.7128, -74.0060).unwrap();
        for (coordinates, ours, theirs) in [
            (
                lima,
                tz::get!("America/Lima"),
                TimeZone::get("America/Lima").unwrap(),
            ),
            (
                lima,
                TimeZone::fixed(tz::offset(-5)),
                TimeZone::fixed(tz::offset(-5)),
            ),
            (
                new_york,
                TimeZone::posix(NEW_YORK_POSIX).unwrap(),
                TimeZone::posix(NEW_YORK_POSIX).unwrap(),
            ),
            (lima, TimeZone::unknown(), TimeZone::unknown()),
        ] {
            let ours = Location::new(coordinates, ours);
            let theirs = Location::new(coordinates, theirs);
            assert_eq!(ours, theirs);
            assert_eq!(hash(&ours), hash(&theirs), "{ours:?}");
            let set: HashSet<Location> = [ours, theirs].into_iter().collect();
            assert_eq!(set.len(), 1);
        }
    }

    #[test]
    fn approximate_place() {
        let approximate = Location::new_approximate(lima().coordinates(), tz::get!("America/Lima"));
        assert!(approximate.is_approximate());
        let marked = lima().approximate();
        assert!(marked.is_approximate());
        assert_eq!(marked.coordinates(), lima().coordinates());
        assert_eq!(marked.time_zone(), lima().time_zone());
    }

    #[test]
    fn tehran() {
        assert_eq!(Location::TEHRAN.coordinates(), Coordinates::TEHRAN);
        assert_eq!(Location::TEHRAN.time_zone(), &jiff::tz::get!("Asia/Tehran"));
        assert!(!Location::TEHRAN.is_approximate());
    }

    fn from_zone(time_zone: jiff::tz::TimeZone) -> Location {
        Location::approximate_from_time_zone(time_zone).unwrap()
    }

    /// The time zone's city lies within `degrees` of `latitude`, `longitude`.
    #[track_caller]
    fn check_city(time_zone: TimeZone, latitude: f64, longitude: f64, degrees: f64) {
        let coordinates = from_zone(time_zone).coordinates();
        assert!(
            (coordinates.latitude() - latitude).abs() < degrees
                && (coordinates.longitude() - longitude).abs() < degrees,
            "{coordinates:?}"
        );
    }

    // The zone's main city, from IANA's zone.tab (tz 2025b): America/Denver is
    // +394421-1045903, that is 39°44′21″ N, 104°59′03″ W. The location is
    // approximate, and its clock is the zone passed in.
    #[test]
    fn from_time_zone() {
        let denver = from_zone(tz::get!("America/Denver"));
        assert!(denver.is_approximate());
        assert_eq!(denver.time_zone(), &tz::get!("America/Denver"));
        let latitude = 39.0 + 44.0 / 60.0 + 21.0 / 3600.0;
        let longitude = -(104.0 + 59.0 / 60.0 + 3.0 / 3600.0);
        check_city(tz::get!("America/Denver"), latitude, longitude, 1e-5);
    }

    // The coordinates are the real cities: within 0.1° of the locations used
    // elsewhere in the tests.
    #[test]
    fn from_time_zone_real_places() {
        check_city(
            tz::get!("Asia/Tehran"),
            Coordinates::TEHRAN.latitude(),
            Coordinates::TEHRAN.longitude(),
            0.1,
        );
        check_city(tz::get!("Australia/Sydney"), -33.8688, 151.2093, 0.1);
        check_city(tz::get!("Europe/Helsinki"), 60.1699, 24.9384, 0.1);
    }

    // zone.tab lists Europe/Oslo, Europe/Stockholm and Europe/Copenhagen with
    // their own cities; zone1970.tab would give them Berlin's.
    #[test]
    fn from_time_zone_prefers_zone_tab() {
        check_city(tz::get!("Europe/Oslo"), 59.9139, 10.7522, 0.1);
        check_city(tz::get!("Europe/Stockholm"), 59.3293, 18.0686, 0.1);
        check_city(tz::get!("Europe/Copenhagen"), 55.6761, 12.5683, 0.1);
    }

    // Other names map to their zones (IANA's `backward`): US/Mountain and
    // MST7MDT to America/Denver, EST to America/Panama. The clock stays the
    // name passed in.
    #[test]
    fn from_time_zone_other_names() {
        let denver = from_zone(jiff::tz::get!("America/Denver")).coordinates();
        let mountain = from_zone(jiff::tz::get!("US/Mountain"));
        assert_eq!(mountain.coordinates(), denver);
        assert_eq!(mountain.time_zone(), &jiff::tz::get!("US/Mountain"));
        assert_eq!(from_zone(jiff::tz::get!("MST7MDT")).coordinates(), denver);
        let panama = from_zone(jiff::tz::get!("America/Panama")).coordinates();
        assert_eq!(from_zone(jiff::tz::get!("EST")).coordinates(), panama);
    }

    // Of every name in Jiff's time zone data, exactly these have no location:
    // UTC, GMT and their other names, the 26 fixed offsets Etc/GMT-14 to
    // Etc/GMT+12, and Factory, the data's stand-in for a clock not yet set.
    #[test]
    fn from_time_zone_no_place() {
        let names = [
            "UTC",
            "UCT",
            "Universal",
            "Zulu",
            "GMT",
            "GMT0",
            "GMT+0",
            "GMT-0",
            "Greenwich",
        ];
        let mut expected: Vec<String> = names
            .iter()
            .flat_map(|name| [name.to_string(), format!("Etc/{name}")])
            .chain((1..=12).map(|hours| format!("Etc/GMT+{hours}")))
            .chain((1..=14).map(|hours| format!("Etc/GMT-{hours}")))
            .chain(["Factory".to_string()])
            .collect();
        expected.sort();
        let mut none: Vec<String> = Vec::new();
        for name in BUNDLED.available() {
            let time_zone = BUNDLED.get(name.as_str()).unwrap();
            match Location::approximate_from_time_zone(time_zone) {
                Ok(_) => {}
                Err(Error::TimeZoneHasNoLocation(zone)) => {
                    assert_eq!(zone, name.as_str());
                    none.push(zone);
                }
                Err(error) => panic!("{name}: {error}"),
            }
        }
        none.sort();
        assert_eq!(none, expected);
    }

    // Deserializing checks a value the same way as creating it.
    #[cfg(feature = "serde")]
    #[test]
    fn deserializing_checks_coordinates() {
        let location = lima();
        let json = serde_json::to_string(&location).unwrap();
        assert_eq!(serde_json::from_str::<Location>(&json).unwrap(), location);
        let bad_latitude = json.replace("-12.0464", "-91.0");
        assert_ne!(bad_latitude, json);
        assert_matches!(serde_json::from_str::<Location>(&bad_latitude), Err(_));
        let bad_longitude = r#"{"latitude":0.0,"longitude":-181.0}"#;
        assert_matches!(serde_json::from_str::<Coordinates>(bad_longitude), Err(_));
    }

    // Jiff writes only the components a fixed offset needs: hours, then
    // minutes and seconds when nonzero. Every such form must read back. Each
    // place is on an offset its clock keeps: Accra, Karachi, Lima, Colombo
    // and Taiohae in the Marquesas; or kept before standard time (IANA):
    // Kolkata and Lima.
    #[cfg(feature = "serde")]
    #[test]
    fn fixed_offset_json_round_trip() {
        for ((latitude, longitude), seconds, text) in [
            ((5.6037, -0.1870), 0, "+00"),
            ((24.8607, 67.0011), 18_000, "+05"),
            ((-12.0464, -77.0428), -18_000, "-05"),
            ((6.9271, 79.8612), 19_800, "+05:30"),
            ((-8.9108, -140.1005), -34_200, "-09:30"),
            ((22.5726, 88.3639), 21_208, "+05:53:28"),
            ((-12.0464, -77.0428), -18_492, "-05:08:12"),
        ] {
            let location = location(
                latitude,
                longitude,
                TimeZone::fixed(tz::Offset::from_seconds(seconds).unwrap()),
            );
            let json = serde_json::to_string(&location).unwrap();
            let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
            // Jiff identifies a zero fixed offset as UTC.
            assert_eq!(value["time_zone"], if seconds == 0 { "UTC" } else { text });
            let back: Location = serde_json::from_str(&json).unwrap();
            assert_eq!(back, location, "{text}");
            value["time_zone"] = serde_json::Value::String(text.to_string());
            let back: Location = serde_json::from_value(value).unwrap();
            assert_eq!(back, location, "{text}");
            assert_eq!(
                back.time_zone().to_fixed_offset().unwrap().seconds(),
                seconds,
                "{text}"
            );
        }
    }

    // The error for no sunrise or sunset gives the place for people to read,
    // with or without the `unstable-format` feature.
    #[test]
    fn the_error_for_no_sun_event_gives_the_place() {
        let day = date(2027, 11, 22);
        assert_eq!(
            lima().no_sun_event(SunEvent::Sunset, day).to_string(),
            "astronomical calculation failed: no sunset at 12.04640° S, 77.04280° W \
             in the evening of 2027-11-22 (America/Lima)"
        );
        assert_eq!(
            lima().no_sun_event(SunEvent::Sunrise, day).to_string(),
            "astronomical calculation failed: no sunrise at 12.04640° S, 77.04280° W \
             in the morning of 2027-11-22 (America/Lima)"
        );
    }

    // POSIX and unknown zones have no stable Location representation. They
    // must fail explicitly, never degrade to a fixed offset or UTC.
    #[cfg(feature = "serde")]
    #[test]
    fn unsupported_time_zones_fail_serialization() {
        for zone in [
            TimeZone::posix(NEW_YORK_POSIX).unwrap(),
            TimeZone::unknown(),
        ] {
            let new_york = location(40.7128, -74.0060, zone);
            assert_matches!(serde_json::to_string(&new_york), Err(_), "{new_york:?}");
            let moment = BadiMoment::at(jiff::Timestamp::UNIX_EPOCH, &new_york).unwrap();
            assert_matches!(serde_json::to_string(&moment), Err(_), "{new_york:?}");
        }
    }

    // The sunrise during a Badí‘ day, as badiDate gives it: the real sunrise,
    // the Sun's centre 50′ below a sea-level horizon, where the day begins at
    // sunset. Around the world in June, December and the Fast, in UT, from the
    // US Naval Observatory. Sydney's mornings are the evening before in UT.
    #[test]
    fn real_sunrises_around_the_world() {
        let haifa = location(32.8184, 34.9885, jiff::tz::get!("Asia/Jerusalem"));
        let littleton = location(39.613319, -105.016647, jiff::tz::get!("America/Denver"));
        let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
        let nairobi = location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"));
        let stockholm = location(59.3293, 18.0686, jiff::tz::get!("Europe/Stockholm"));
        let edmonton = location(53.5461, -113.4938, jiff::tz::get!("America/Edmonton"));
        for (location, day, usno) in [
            (&Location::TEHRAN, "2026-03-20", "2026-03-20T02:38Z"),
            (&haifa, "2026-06-21", "2026-06-21T02:32Z"),
            (&haifa, "2026-12-21", "2026-12-21T04:38Z"),
            (&haifa, "2027-03-10", "2027-03-10T03:57Z"),
            (&littleton, "2026-06-21", "2026-06-21T11:33Z"),
            (&littleton, "2026-12-21", "2026-12-21T14:17Z"),
            (&littleton, "2027-03-10", "2027-03-10T13:19Z"),
            (&sydney, "2026-06-22", "2026-06-21T21:00Z"),
            (&sydney, "2026-12-21", "2026-12-20T18:41Z"),
            (&sydney, "2027-03-11", "2027-03-10T19:51Z"),
            (&nairobi, "2026-06-21", "2026-06-21T03:33Z"),
            (&nairobi, "2026-12-21", "2026-12-21T03:25Z"),
            (&nairobi, "2027-03-10", "2027-03-10T03:39Z"),
            (&stockholm, "2026-06-21", "2026-06-21T01:31Z"),
            (&stockholm, "2026-12-21", "2026-12-21T07:43Z"),
            (&stockholm, "2027-03-10", "2027-03-10T05:20Z"),
            (&edmonton, "2026-06-21", "2026-06-21T11:04Z"),
            (&edmonton, "2026-12-21", "2026-12-21T15:48Z"),
            (&edmonton, "2027-03-10", "2027-03-10T14:01Z"),
        ] {
            near_usno(
                ending(day).sunrise(location).zoned_date_time().timestamp(),
                usno,
            );
        }
    }

    // The real sunset and sunrise, whatever clock time the Bahá’ís keep there:
    // Helsinki in June (the day begins at 19:00 on the clock), Oslo in
    // December, Whitehorse in June. US Naval Observatory, rounded to the
    // minute, in UT. Tromsø, and Longyearbyen in the polar day and night:
    // `src/badi_moment/tests.rs`.
    #[test]
    fn real_sunset_and_sunrise_where_the_day_begins_at_a_clock_time() {
        let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
        let oslo = location(59.9139, 10.7522, jiff::tz::get!("Europe/Oslo"));
        let whitehorse = location(60.7212, -135.0568, jiff::tz::get!("America/Whitehorse"));
        // (location, morning, sunrise, evening, sunset)
        let cases = [
            (
                &helsinki,
                date(2026, 6, 21),
                "2026-06-21T00:54Z",
                date(2026, 6, 21),
                "2026-06-21T19:50Z",
            ),
            (
                &oslo,
                date(2026, 12, 21),
                "2026-12-21T08:18Z",
                date(2026, 12, 21),
                "2026-12-21T14:12Z",
            ),
            (
                &whitehorse,
                date(2026, 6, 21),
                "2026-06-21T11:27Z",
                date(2026, 6, 20),
                "2026-06-21T06:37Z",
            ),
        ];
        for (location, morning, sunrise, evening, sunset) in cases {
            let found = location.real_sunrise(morning).unwrap().unwrap();
            near_usno(found.timestamp(), sunrise);
            let found = location.real_sunset(evening).unwrap().unwrap();
            near_usno(found.timestamp(), sunset);
        }
        // The day itself still begins at the clock time.
        assert_eq!(
            helsinki.sunset(date(2026, 6, 21)).unwrap().timestamp(),
            moment("2026-06-21T19:00:00+03:00")
        );
    }

    // The region whose times are kept: Helsinki in Finland; Lerwick in
    // Shetland, the United Kingdom's region beyond 60°; Tromsø in Norway;
    // none in Stockholm, which keeps the sun, or at the South Pole, which
    // keeps the fallback's times.
    #[test]
    fn clock_region() {
        let region = |latitude, longitude, time_zone| {
            location(latitude, longitude, time_zone).clock_region()
        };
        assert_eq!(
            region(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki")),
            Some(ClockRegion::Finland)
        );
        assert_eq!(
            region(60.155, -1.145, jiff::tz::get!("Europe/London")),
            Some(ClockRegion::UnitedKingdom)
        );
        assert_eq!(
            region(59.3293, 18.0686, jiff::tz::get!("Europe/Stockholm")),
            None
        );
        assert_eq!(
            region(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo")),
            Some(ClockRegion::Norway)
        );
        assert_eq!(
            region(-90.0, 0.0, jiff::tz::get!("Antarctica/South_Pole")),
            None
        );
    }

    // A day the clock skipped (Samoa, Friday 30 December 2011) has the
    // evening before's sunset and the morning after's sunrise and noon.
    #[test]
    fn sunset_and_sunrise_on_a_day_the_clock_skipped() {
        let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
        let day = |d| date(2011, 12, d);
        let thursday = apia.real_sunset(day(29)).unwrap();
        assert_matches!(thursday, Some(_));
        assert_eq!(apia.real_sunset(day(30)).unwrap(), thursday);
        assert_ne!(apia.real_sunset(day(31)).unwrap(), thursday);
        let saturday = apia.real_sunrise(day(31)).unwrap();
        assert_matches!(saturday, Some(_));
        assert_eq!(apia.real_sunrise(day(30)).unwrap(), saturday);
        assert_ne!(apia.real_sunrise(day(29)).unwrap(), saturday);
        let noon = apia.noon(day(31)).unwrap();
        assert_eq!(noon.date(), day(31));
        assert_eq!(apia.noon(day(30)).unwrap(), noon);
    }

    // The last day is the one 19 ‘Alá’ 1155 ends on, with a clock time (the
    // South Pole) as with the Sun.
    #[test]
    fn the_last_supported_day() {
        let last_date = BadiDate::new(1155, BadiMonth::Ala, 19).unwrap();
        let last = Date::from(last_date);
        for place in [
            Location::TEHRAN,
            location(-90.0, 0.0, tz::get!("Antarctica/South_Pole")),
            location(
                -54.8019,
                -68.3030,
                jiff::tz::get!("America/Argentina/Ushuaia"),
            ),
        ] {
            let sunset = place.sunset(last).unwrap();
            assert_matches!(place.sunrise(last), Ok(_), "{place:?}");
            assert_matches!(place.noon(last), Ok(_), "{place:?}");
            assert_matches!(place.solar_noon(last), Ok(_), "{place:?}");
            for after in [last.tomorrow().unwrap(), "3500-06-01".parse().unwrap()] {
                for found in [
                    place.sunset(after),
                    place.sunrise(after),
                    place.noon(after),
                    place.solar_noon(after),
                ] {
                    assert_matches!(
                        found,
                        Err(Error::DateNotSupported),
                        "{place:?} {after} {found:?}"
                    );
                }
            }
            let before = sunset.timestamp() - SignedDuration::from_nanos(1);
            let moment = BadiMoment::at(before, &place).unwrap();
            assert_eq!(moment.badi_date(), last_date, "{place:?}");
            assert_matches!(
                BadiMoment::at(sunset.timestamp(), &place),
                Err(Error::DateNotSupported)
            );
        }
    }

    // A zone Jiff doesn't know and a POSIX rule cannot be saved, so they
    // cannot be read either.
    #[cfg(feature = "serde")]
    #[test]
    fn unknown_and_posix_time_zones_are_not_read() {
        let json = r#"{"latitude":35.6892,"longitude":51.389,"time_zone":"Etc/Unknown"}"#;
        assert_matches!(serde_json::from_str::<Location>(json), Err(_));
        for posix in ["<+0330>-3:30", "IRST-3:30IRDT,J79/24,J263/24"] {
            let json = json.replace("Etc/Unknown", posix);
            assert_matches!(serde_json::from_str::<Location>(&json), Err(_), "{posix}");
        }
        assert_matches!(
            serde_json::from_str::<Location>(&json.replace("Etc/Unknown", "Asia/Tehran")),
            Ok(_)
        );
    }

    // Every time zone with a city, at each change of its clock up to 2040:
    // the clock times within an hour of the change, as the clock read before
    // it and after it. Whatever the time zone data says, a moment found for
    // a clock time shows that day and time on the place's clock, and of two
    // moments the earlier comes first. One hour fails without the check in
    // `offsets`: `an_hour_only_the_time_zone_rule_repeats_comes_once` in
    // `tests/jiff_api.rs`.
    #[test]
    fn a_moment_found_for_a_clock_time_shows_it() {
        let from: jiff::Timestamp = "1844-01-01T00:00:00Z".parse().unwrap();
        let until: jiff::Timestamp = "2040-01-01T00:00:00Z".parse().unwrap();
        let mut found = 0;
        for name in BUNDLED.available() {
            let zone = BUNDLED.get(name.as_str()).unwrap();
            let Ok(place) = Location::approximate_from_time_zone(zone.clone()) else {
                continue;
            };
            let mut before = zone.to_offset(from);
            for change in zone
                .following(from)
                .take_while(|change| change.timestamp() < until)
            {
                for offset in [before, change.offset()] {
                    let at_change = offset.to_datetime(change.timestamp());
                    for minutes in [-60, -30, 0, 30, 60] {
                        let civil = at_change
                            .checked_add(SignedDuration::from_mins(minutes))
                            .unwrap();
                        let moments = place.resolve(civil.date(), civil.time()).unwrap();
                        if let crate::LocalMoments::Two { earlier, later } = &moments {
                            assert!(earlier < later, "{name} {civil}");
                        }
                        for moment in moments {
                            assert_eq!(moment.datetime(), civil, "{name}");
                            found += 1;
                        }
                    }
                }
                before = change.offset();
            }
        }
        // Tens of thousands of clock changes; most clock times come once.
        assert!(found > 100_000, "{found}");
    }
}
