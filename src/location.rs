use std::{
    hash::{Hash, Hasher},
    sync::LazyLock,
};

use jiff::{
    SignedDuration, ZonedDateTime,
    civil::{Date, DateTime, Time},
    tz::{self, AmbiguousOffset, TimeZone, TimeZoneDatabase},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{
    BadiDate, BadiDateError, BadiMoment, BadiMonth, ClockRegion, Coordinates, LocalMoments,
    badi_year::{last_day, naw_ruz},
    sun::SunEvent,
    zone_locations::zone_coordinates,
};

/// Noon on the clock: each evening's sunset is searched for from the mean
/// solar noon nearest it to the next.
const NOON: Time = Time::constant(12, 0, 0, 0);

/// [`BadiDateError::DateNotSupported`] for a `day` before `first`, or after
/// the last supported day.
fn check_day(day: Date, first: Date) -> Result<(), BadiDateError> {
    if (first..=last_day()?).contains(&day) {
        Ok(())
    } else {
        Err(BadiDateError::DateNotSupported)
    }
}

/// A location: its [`Coordinates`], its time zone, and whether it is known or
/// approximate ("Location and time zone" in `docs/design.md`).
///
/// The coordinates decide when each Badí‘ day begins there. The time zone is
/// the location's clock: it reads clock times given there, and sets the 18:00
/// start where there is no sunset.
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
    /// Ṭihrán, the point of reference for Naw-Rúz and the Twin Holy
    /// Birthdays, with its time zone.
    pub const TEHRAN: Location = Location {
        coordinates: Coordinates::TEHRAN,
        time_zone: tz::get!("Asia/Tehran"),
        approximate: false,
    };

    /// A known location.
    pub fn new(coordinates: Coordinates, time_zone: TimeZone) -> Self {
        Self {
            coordinates,
            time_zone,
            approximate: false,
        }
    }

    /// An approximate location, such as a phone's approximate location.
    pub fn new_approximate(coordinates: Coordinates, time_zone: TimeZone) -> Self {
        Self {
            approximate: true,
            ..Self::new(coordinates, time_zone)
        }
    }

    /// The zone's main city, from IANA's `zone.tab`, as an approximate
    /// location with `time_zone` as its clock. Other names, such as
    /// `US/Mountain`, give their zone's city.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::TimeZoneHasNoLocation`] for zones with no location,
    /// such as UTC and the fixed offsets `Etc/GMT-14` to `Etc/GMT+12`.
    pub fn approximate_from_time_zone(time_zone: TimeZone) -> Result<Self, BadiDateError> {
        let coordinates = zone_coordinates(&time_zone)?;
        Ok(Self::new_approximate(coordinates, time_zone))
    }

    /// The same location, marked as approximate.
    pub fn approximate(self) -> Self {
        Self {
            approximate: true,
            ..self
        }
    }

    /// Whether the location is approximate.
    pub fn is_approximate(&self) -> bool {
        self.approximate
    }

    /// The location's coordinates.
    pub fn coordinates(&self) -> Coordinates {
        self.coordinates
    }

    /// The location's time zone: its clock.
    pub fn time_zone(&self) -> &TimeZone {
        &self.time_zone
    }

    /// The clock region the location lies in, whose National Spiritual
    /// Assembly's times it keeps ([`ClockRegion`]); `None` elsewhere.
    pub fn clock_region(&self) -> Option<ClockRegion> {
        ClockRegion::at(self.coordinates)
    }

    /// The moments at this location when its clock shows `time` on the Badí‘
    /// date `year`, `month`, `day`: one, two (earliest first) or none
    /// ([`BadiDateTime::and_location`](crate::BadiDateTime::and_location)).
    ///
    /// # Errors
    ///
    /// For a date not in the calendar, as in [`BadiDate::new`]; for a failed
    /// sunset search, as in
    /// [`BadiDateTime::and_location`](crate::BadiDateTime::and_location).
    pub fn at(
        &self,
        year: u16,
        month: BadiMonth,
        day: u16,
        time: Time,
    ) -> Result<LocalMoments<BadiMoment>, BadiDateError> {
        BadiDate::new(year, month, day)?
            .and_time(time)
            .and_location(self)
    }

    /// The current moment at this location
    /// ([`BadiMoment::now`](crate::BadiMoment::now)).
    ///
    /// # Panics
    ///
    /// Panics if the sunset calculation fails at this location, which
    /// requires a bug in the sun-position library.
    pub fn now(&self) -> BadiMoment {
        BadiMoment::now(self)
    }

    /// The sunset at this location in the evening of the Gregorian `day`, as
    /// the Bahá’ís there keep it: it ends the Badí’ date that ends on `day`
    /// and begins the next ("When a day begins" in `docs/design.md`). The
    /// real one ([`Self::real_sunset`]) or the clock time kept there instead,
    /// in a [`ClockRegion`](crate::ClockRegion) or the fallback beyond it
    /// ("Every country's rule" there; the rule in full: `SunEvent::at` in
    /// `src/clock_regions.rs`). For a date's two sunsets:
    /// [`BadiDate::start`] and [`BadiDate::end`].
    ///
    /// The evening runs from the solar noon nearest noon on the clock to the
    /// next, as SunCalc counts a day's sunset from its solar noon. So a
    /// sunset just after midnight (a ship at 55° S, 100° W keeping UTC−2, in
    /// December, about 01:20) belongs to the evening before, and on a clock
    /// far from the Sun's time (Dhaka on UTC, sunset near 12:00) each
    /// evening still has one sunset.
    ///
    /// A day the location's clock skipped (Samoa, Friday 30 December 2011)
    /// has no evening: its sunset is the one before, so the Badí‘ date that
    /// would end on it never happens there.
    ///
    /// Evenings before 20 March 1844, whose sunset begins 1 Bahá 1 BE, are
    /// [`BadiDateError::DateNotSupported`] ("Supported range" in
    /// `docs/design.md`), and so are evenings after the one that ends 19 ‘Alá’
    /// 1155 BE.
    pub fn sunset(&self, day: Date) -> Result<ZonedDateTime, BadiDateError> {
        // The first evening is the one that begins 1 Bahá 1 BE.
        let first = naw_ruz(1)?
            .yesterday()
            .map_err(BadiDateError::from_jiff_range)?;
        check_day(day, first)?;
        SunEvent::Sunset.at(self, self.this_or_previous_day_not_skipped(day)?)
    }

    /// The sunrise at this location in the morning of the Gregorian `day`,
    /// as the Bahá’ís there keep it: the real one ([`Self::real_sunrise`])
    /// or the clock time kept there instead, as in [`Self::sunset`]. A day
    /// the clock skipped has the next day's.
    ///
    /// Days before 21 March 1844, which is 1 Bahá 1 BE, and after 19 ‘Alá’
    /// 1155 BE are [`BadiDateError::DateNotSupported`] ("Supported range" in
    /// `docs/design.md`).
    pub fn sunrise(&self, day: Date) -> Result<ZonedDateTime, BadiDateError> {
        check_day(day, naw_ruz(1)?)?;
        SunEvent::Sunrise.at(self, self.this_or_next_day_not_skipped(day)?)
    }

    /// The solar noon at this location on the Gregorian `day`, as the
    /// Bahá’ís there keep it: the real one ([`Self::real_solar_noon`]) or
    /// the clock time kept there instead, as in [`Self::sunset`]. A day the
    /// clock skipped has the next day's. Its first and last days are the
    /// same as [`Self::sunrise`]'s.
    pub fn solar_noon(&self, day: Date) -> Result<ZonedDateTime, BadiDateError> {
        check_day(day, naw_ruz(1)?)?;
        SunEvent::Noon.at(self, self.this_or_next_day_not_skipped(day)?)
    }

    /// The real sunset at this location in the evening of the Gregorian day
    /// `date`, whatever clock time the Bahá’ís there keep: the Sun's centre
    /// 50′ below a sea-level horizon, from `solar-positioning`. `None` on a
    /// day the Sun does not set, in the polar day or night. The evening is
    /// counted as in [`Self::sunset`]: from the solar noon nearest noon on
    /// the clock to the next, and a day the clock skipped has the evening
    /// before's.
    pub fn real_sunset(&self, date: Date) -> Result<Option<ZonedDateTime>, BadiDateError> {
        let (start, end) = self.evening(self.this_or_previous_day_not_skipped(date)?)?;
        self.coordinates.sunset_between(start, end)
    }

    /// The real sunrise at this location in the morning of the Gregorian
    /// day `date`, whatever clock time the Bahá’ís there keep: the Sun's
    /// centre 50′ below a sea-level horizon, from `solar-positioning`.
    /// `None` on a day the Sun does not rise. The morning runs from the
    /// solar noon of the day before to the solar noon of `date`, so a
    /// sunrise just before midnight on the clock belongs to the day after;
    /// a day the clock skipped has the morning of the next day it did not skip.
    pub fn real_sunrise(&self, date: Date) -> Result<Option<ZonedDateTime>, BadiDateError> {
        let date = self.this_or_next_day_not_skipped(date)?;
        let start = self.mean_solar_noon(self.previous_day_not_skipped(date)?)?;
        let end = self.mean_solar_noon(date)?;
        self.coordinates.sunrise_between(start, end)
    }

    /// The real solar noon at this location on the Gregorian day `date`,
    /// whatever clock time the Bahá’ís there keep: when the Sun crosses the
    /// meridian, from `solar-positioning`. It comes every day, also where
    /// the Sun does not rise or set. It is the one within half an hour of
    /// the mean solar noon nearest noon on the clock, which is within 17
    /// minutes of it; a day the clock skipped has the next day's.
    ///
    /// # Errors
    ///
    /// [`BadiDateError::CalculationFailed`] if the search for the solar
    /// noon fails; [`BadiDateError::DateNotSupported`] at the ends of
    /// the supported range.
    pub fn real_solar_noon(&self, date: Date) -> Result<ZonedDateTime, BadiDateError> {
        let mean = self.mean_solar_noon(self.this_or_next_day_not_skipped(date)?)?;
        let margin = SignedDuration::from_mins(30);
        let start = mean
            .checked_sub(margin)
            .map_err(BadiDateError::from_jiff_range)?;
        let end = mean
            .checked_add(margin)
            .map_err(BadiDateError::from_jiff_range)?;
        // Not expected: the Sun crosses the meridian once a day, within 17
        // minutes of the mean solar noon. An error, not a panic, as the
        // search runs inside `solar-positioning`.
        self.coordinates
            .noon_between(start, end)?
            .ok_or_else(|| self.no_sun_event(SunEvent::Noon, date))
    }

    /// The error for no `event` at this location on the Gregorian `day`.
    pub(crate) fn no_sun_event(&self, event: SunEvent, day: Date) -> BadiDateError {
        let coordinates = self.coordinates;
        let time_zone = self.time_zone.iana_name().unwrap_or("fixed offset");
        BadiDateError::CalculationFailed(match event {
            SunEvent::Sunrise => {
                format!("no sunrise at {coordinates} in the morning of {day} ({time_zone})")
            }
            SunEvent::Sunset => {
                format!("no sunset at {coordinates} in the evening of {day} ({time_zone})")
            }
            SunEvent::Noon => format!("no solar noon at {coordinates} on {day} ({time_zone})"),
        })
    }

    /// The evening of `date`: from its mean solar noon to the mean solar noon
    /// of the next day the clock did not skip.
    fn evening(&self, date: Date) -> Result<(ZonedDateTime, ZonedDateTime), BadiDateError> {
        Ok((
            self.mean_solar_noon(date)?,
            self.mean_solar_noon(self.next_day_not_skipped(date)?)?,
        ))
    }

    /// The mean solar noon at this location nearest to noon on its clock on
    /// `date` ([`Coordinates::mean_solar_noon`]).
    fn mean_solar_noon(&self, date: Date) -> Result<ZonedDateTime, BadiDateError> {
        self.coordinates.mean_solar_noon(self.on_clock(date, NOON)?)
    }

    /// `date` if this location's clock did not skip it, or else the next day
    /// it did not skip.
    fn this_or_next_day_not_skipped(&self, date: Date) -> Result<Date, BadiDateError> {
        if self.clock_skipped(date) {
            self.next_day_not_skipped(date)
        } else {
            Ok(date)
        }
    }

    /// `date` if this location's clock did not skip it, or else the last day
    /// before it that it did not skip.
    fn this_or_previous_day_not_skipped(&self, date: Date) -> Result<Date, BadiDateError> {
        if self.clock_skipped(date) {
            self.previous_day_not_skipped(date)
        } else {
            Ok(date)
        }
    }

    /// The moment this location's clock shows `civil`, at `offset` from UTC.
    fn at_offset(
        &self,
        civil: DateTime,
        offset: tz::Offset,
    ) -> Result<ZonedDateTime, BadiDateError> {
        offset
            .to_timestamp(civil)
            .map(|timestamp| timestamp.to_zoned_datetime(self.time_zone.clone()))
            .map_err(BadiDateError::from_jiff_range)
    }

    /// Resolves one civil date-time without applying a gap correction.
    pub(crate) fn resolve(
        &self,
        date: Date,
        time: Time,
    ) -> Result<LocalMoments<ZonedDateTime>, BadiDateError> {
        let civil = date.to_datetime(time);
        let at = |offset| self.at_offset(civil, offset);
        Ok(
            match self.time_zone.to_ambiguous_timestamp(civil).offset() {
                AmbiguousOffset::Unambiguous { offset } => LocalMoments::One(at(offset)?),
                AmbiguousOffset::Gap { .. } => LocalMoments::None,
                AmbiguousOffset::Fold { before, after } => {
                    let first = at(before)?;
                    let second = at(after)?;
                    if first.timestamp() <= second.timestamp() {
                        LocalMoments::Two {
                            earlier: first,
                            later: second,
                        }
                    } else {
                        LocalMoments::Two {
                            earlier: second,
                            later: first,
                        }
                    }
                }
            },
        )
    }

    /// The moment `time` on `date` on this location's clock. If a
    /// daylight-saving change skips that time, the first valid time after
    /// it. `date` must be a day the clock did not skip
    /// ([`Self::clock_skipped`]). [`BadiDateError::DateNotSupported`] past
    /// the end of Jiff's range.
    pub(crate) fn on_clock(&self, date: Date, time: Time) -> Result<ZonedDateTime, BadiDateError> {
        // Moving past a gap belongs only to clock-based sunrise, noon and
        // midnight. Ordinary local resolution returns `LocalMoments::None`.
        let civil = date.to_datetime(time);
        let after = match self.time_zone.to_ambiguous_timestamp(civil).offset() {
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
            .ok_or(BadiDateError::DateNotSupported)
    }

    /// Whether this location's clock skipped `date`. A zone that moved
    /// across the date line skipped a whole day: Samoa's clocks went from
    /// Thursday 29 December 2011 to Saturday 31 December. A shorter change
    /// at noon, as Khartoum's hour on 15 January 2000, skips no day.
    pub(crate) fn clock_skipped(&self, date: Date) -> bool {
        match self
            .time_zone
            .to_ambiguous_timestamp(date.to_datetime(NOON))
            .offset()
        {
            AmbiguousOffset::Gap { before, after } => after.seconds() - before.seconds() >= 86_400,
            _ => false,
        }
    }

    /// The first day after `date` that this location's clock did not skip.
    pub(crate) fn next_day_not_skipped(&self, date: Date) -> Result<Date, BadiDateError> {
        let mut next = date.tomorrow().map_err(BadiDateError::from_jiff_range)?;
        while self.clock_skipped(next) {
            next = next.tomorrow().map_err(BadiDateError::from_jiff_range)?;
        }
        Ok(next)
    }

    /// The last day before `date` that this location's clock did not skip.
    pub(crate) fn previous_day_not_skipped(&self, date: Date) -> Result<Date, BadiDateError> {
        let mut previous = date.yesterday().map_err(BadiDateError::from_jiff_range)?;
        while self.clock_skipped(previous) {
            previous = previous
                .yesterday()
                .map_err(BadiDateError::from_jiff_range)?;
        }
        Ok(previous)
    }
}

/// The time zone with this IANA name, from Jiff's bundled database.
/// `TimeZone::get` would read the host's files in a program that turns on
/// Jiff's default features, as Cargo joins the features of every user of a
/// crate.
pub(crate) fn named_time_zone(name: &str) -> Result<TimeZone, jiff::Error> {
    static BUNDLED: LazyLock<TimeZoneDatabase> = LazyLock::new(TimeZoneDatabase::bundled);
    BUNDLED.get(name)
}

/// The fixed offset that [`Location`] saves as `±HH[:MM[:SS]]`; `None` for
/// any other text.
fn fixed_time_zone(text: &str) -> Option<TimeZone> {
    let (sign, rest) = match text.strip_prefix('+') {
        Some(rest) => (1, rest),
        None => (-1, text.strip_prefix('-')?),
    };
    let mut seconds = 0;
    let mut parts = rest.split(':');
    for (unit, most) in [(3600, 99), (60, 59), (1, 59)] {
        let Some(part) = parts.next() else { break };
        if part.len() != 2 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let number = part.parse::<i32>().ok().filter(|&number| number <= most)?;
        seconds += number * unit;
    }
    if parts.next().is_some() {
        return None;
    }
    // Hours past Jiff's range are refused here.
    tz::Offset::from_seconds(sign * seconds)
        .ok()
        .map(TimeZone::fixed)
}

#[derive(Deserialize, Serialize)]
struct Fields {
    coordinates: Coordinates,
    time_zone: String,
    approximate: bool,
}

impl Serialize for Location {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let time_zone = if let Some(name) = self.time_zone.iana_name() {
            name.to_string()
        } else if self.time_zone.is_unknown() {
            return Err(serde::ser::Error::custom(
                "an unknown time zone has no stable serialized representation",
            ));
        } else {
            self.time_zone
                .to_fixed_offset()
                .map(|offset| offset.to_string())
                .map_err(serde::ser::Error::custom)?
        };
        Fields {
            coordinates: self.coordinates,
            time_zone,
            approximate: self.approximate,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Location {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Fields {
            coordinates,
            time_zone,
            approximate,
        } = Fields::deserialize(deserializer)?;
        let zone =
            named_time_zone(&time_zone).or_else(|error| fixed_time_zone(&time_zone).ok_or(error));
        let time_zone = zone.map_err(serde::de::Error::custom)?;
        // Jiff reads the name `Etc/Unknown`, but it names no clock.
        if time_zone.is_unknown() {
            return Err(serde::de::Error::custom("the time zone is unknown"));
        }
        Ok(Self {
            coordinates,
            time_zone,
            approximate,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{HashSet, hash_map::DefaultHasher},
        hash::{Hash, Hasher},
    };

    use crate::test_support::{DateTestExt as _, TimeZoneTestExt as _};
    use jiff::{
        SignedDuration, Timestamp,
        civil::Date,
        tz::{self, TimeZone},
    };
    // Rules: "Location and time zone" in docs/design.md.

    use crate::{
        BadiDate, BadiDateError, BadiMoment, BadiMonth, ClockRegion, Coordinates, Location,
        test_support::location,
    };

    fn littleton() -> Coordinates {
        Coordinates::new(39.613319, -105.016647).unwrap()
    }

    #[test]
    fn known_place() {
        let location = Location::new(littleton(), jiff::tz::get!("America/Denver"));
        assert_eq!(location.coordinates(), littleton());
        assert_eq!(location.time_zone(), &jiff::tz::get!("America/Denver"));
        assert!(!location.is_approximate());
    }

    #[test]
    fn equal_locations_hash_alike_across_zone_representations() {
        fn hash(location: &Location) -> u64 {
            let mut hasher = DefaultHasher::new();
            location.hash(&mut hasher);
            hasher.finish()
        }

        let zone_pairs = [
            (
                tz::get!("America/Denver"),
                TimeZone::get("America/Denver").unwrap(),
            ),
            (
                TimeZone::fixed(tz::offset(-7)),
                TimeZone::fixed(tz::offset(-7)),
            ),
            (
                TimeZone::posix("MST7MDT,M3.2.0,M11.1.0").unwrap(),
                TimeZone::posix("MST7MDT,M3.2.0,M11.1.0").unwrap(),
            ),
            (TimeZone::unknown(), TimeZone::unknown()),
        ];
        for (ours, theirs) in zone_pairs {
            let ours = Location::new(littleton(), ours);
            let theirs = Location::new(littleton(), theirs);
            assert_eq!(ours, theirs);
            assert_eq!(hash(&ours), hash(&theirs), "{ours:?}");
            let set: HashSet<Location> = [ours, theirs].into_iter().collect();
            assert_eq!(set.len(), 1);
        }
    }

    #[test]
    fn approximate_place() {
        assert!(
            Location::new_approximate(littleton(), jiff::tz::get!("America/Denver"))
                .is_approximate()
        );
        let marked = Location::new(littleton(), jiff::tz::get!("America/Denver")).approximate();
        assert!(marked.is_approximate());
        assert_eq!(marked.coordinates(), littleton());
        assert_eq!(marked.time_zone(), &jiff::tz::get!("America/Denver"));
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

    /// Whether `location` lies within `degrees` of `latitude`, `longitude`.
    fn near(location: Location, latitude: f64, longitude: f64, degrees: f64) -> bool {
        let coordinates = location.coordinates();
        (coordinates.latitude() - latitude).abs() < degrees
            && (coordinates.longitude() - longitude).abs() < degrees
    }

    // The zone's main city, from IANA's zone.tab (tz 2025b): America/Denver is
    // +394421-1045903, that is 39°44′21″ N, 104°59′03″ W. The location is
    // approximate, and its clock is the zone passed in.
    #[test]
    fn from_time_zone() {
        let denver = from_zone(jiff::tz::get!("America/Denver"));
        assert!(denver.is_approximate());
        assert_eq!(denver.time_zone(), &jiff::tz::get!("America/Denver"));
        let latitude = 39.0 + 44.0 / 60.0 + 21.0 / 3600.0;
        let longitude = -(104.0 + 59.0 / 60.0 + 3.0 / 3600.0);
        assert!(
            near(denver.clone(), latitude, longitude, 1e-5),
            "{denver:?}"
        );
    }

    // The coordinates are the real cities: within 0.1° of the locations used
    // elsewhere in the tests and the design.
    #[test]
    fn from_time_zone_real_places() {
        assert!(near(
            from_zone(jiff::tz::get!("Asia/Tehran")),
            Coordinates::TEHRAN.latitude(),
            Coordinates::TEHRAN.longitude(),
            0.1
        ));
        assert!(near(
            from_zone(jiff::tz::get!("Australia/Sydney")),
            -33.8688,
            151.2093,
            0.1
        ));
        assert!(near(
            from_zone(jiff::tz::get!("Europe/Helsinki")),
            60.1699,
            24.9384,
            0.1
        ));
    }

    // zone.tab lists Europe/Oslo, Europe/Stockholm and Europe/Copenhagen with their own cities;
    // zone1970.tab would give them Berlin's.
    #[test]
    fn from_time_zone_prefers_zone_tab() {
        assert!(near(
            from_zone(jiff::tz::get!("Europe/Oslo")),
            59.9139,
            10.7522,
            0.1
        ));
        assert!(near(
            from_zone(jiff::tz::get!("Europe/Stockholm")),
            59.3293,
            18.0686,
            0.1
        ));
        assert!(near(
            from_zone(jiff::tz::get!("Europe/Copenhagen")),
            55.6761,
            12.5683,
            0.1
        ));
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

    // Exactly the zones the design lists have no location: UTC, GMT and their
    // other names, and the 26 fixed offsets Etc/GMT-14 to Etc/GMT+12.
    #[cfg(feature = "chrono-compat")]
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
            .collect();
        expected.sort();
        let mut none: Vec<String> = Vec::new();
        for time_zone in chrono_tz::TZ_VARIANTS {
            let name = time_zone.name();
            let converted = crate::chrono_compat::to_jiff_time_zone(time_zone).unwrap();
            match Location::approximate_from_time_zone(converted) {
                Ok(_) => {}
                Err(BadiDateError::TimeZoneHasNoLocation(zone)) => {
                    assert_eq!(zone, name);
                    none.push(name.to_string());
                }
                Err(error) => panic!("{time_zone}: {error}"),
            }
        }
        none.sort();
        assert_eq!(none, expected);
    }

    // "Errors": deserializing checks a value the same way as creating it.
    #[test]
    fn deserializing_checks_coordinates() {
        let location = Location::new(littleton(), jiff::tz::get!("America/Denver"));
        let json = serde_json::to_string(&location).unwrap();
        assert_eq!(serde_json::from_str::<Location>(&json).unwrap(), location);
        let bad_latitude = json.replace("39.61332", "91.0");
        assert!(serde_json::from_str::<Location>(&bad_latitude).is_err());
        let bad_longitude = r#"{"latitude":0.0,"longitude":-181.0}"#;
        assert!(serde_json::from_str::<Coordinates>(bad_longitude).is_err());
    }

    // Jiff writes only the components a fixed offset needs: hours, then
    // minutes and seconds when nonzero. Every such form must read back.
    #[test]
    fn fixed_offset_json_round_trip() {
        for (seconds, text) in [
            (0, "+00"),
            (18_000, "+05"),
            (-18_000, "-05"),
            (19_800, "+05:30"),
            (-19_800, "-05:30"),
            (18_062, "+05:01:02"),
            (-18_062, "-05:01:02"),
        ] {
            let location = Location::new(
                littleton(),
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

    // POSIX and unknown zones have no stable Location representation. They
    // must fail explicitly, never degrade to a fixed offset or UTC.
    #[test]
    fn unsupported_time_zones_fail_serialization() {
        for zone in [
            TimeZone::posix("MST7MDT,M3.2.0,M11.1.0").unwrap(),
            TimeZone::unknown(),
        ] {
            let location = Location::new(littleton(), zone.clone());
            assert!(serde_json::to_string(&location).is_err(), "{zone:?}");
        }
    }

    fn ending(y: i32, m: u32, d: u32) -> BadiDate {
        BadiDate::try_from(Date::from_ymd_opt(y, m, d).unwrap()).unwrap()
    }

    /// `moment` is within a minute of the rounded USNO time `minute`.
    fn within_a_minute(moment: Timestamp, minute: Timestamp) {
        let off = (moment - minute).abs();
        assert!(
            off <= SignedDuration::from_mins(1),
            "{moment}, expected {minute:?}"
        );
    }

    // The sunrise during a Badí‘ day, as badiDate gives it: the real sunrise,
    // the Sun's centre 50′ below a sea-level horizon, where the day begins at
    // sunset. Around the world in June, December and the Fast, in UT, from the
    // US Naval Observatory, rounded to the minute
    // (https://aa.usno.navy.mil/api/rstt/oneday). Australia/Sydney's mornings are the
    // evening before in UT.
    #[test]
    fn real_sunrises_around_the_world() {
        let haifa = location(32.8184, 34.9885, jiff::tz::get!("Asia/Jerusalem"));
        let littleton = location(39.613319, -105.016647, jiff::tz::get!("America/Denver"));
        let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
        let nairobi = location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"));
        let stockholm = location(59.3293, 18.0686, jiff::tz::get!("Europe/Stockholm"));
        let edmonton = location(53.5461, -113.4938, jiff::tz::get!("America/Edmonton"));
        let utc = |y, m, d, h, mi| {
            jiff::tz::TimeZone::UTC
                .at_ymd_hms(y, m, d, h, mi, 0)
                .unwrap()
        };
        let cases = [
            (Location::TEHRAN, (2026, 3, 20), utc(2026, 3, 20, 2, 38)),
            (haifa.clone(), (2026, 6, 21), utc(2026, 6, 21, 2, 32)),
            (haifa.clone(), (2026, 12, 21), utc(2026, 12, 21, 4, 38)),
            (haifa.clone(), (2027, 3, 10), utc(2027, 3, 10, 3, 57)),
            (littleton.clone(), (2026, 6, 21), utc(2026, 6, 21, 11, 33)),
            (littleton.clone(), (2026, 12, 21), utc(2026, 12, 21, 14, 17)),
            (littleton.clone(), (2027, 3, 10), utc(2027, 3, 10, 13, 19)),
            (sydney.clone(), (2026, 6, 22), utc(2026, 6, 21, 21, 0)),
            (sydney.clone(), (2026, 12, 21), utc(2026, 12, 20, 18, 41)),
            (sydney.clone(), (2027, 3, 11), utc(2027, 3, 10, 19, 51)),
            (nairobi.clone(), (2026, 6, 21), utc(2026, 6, 21, 3, 33)),
            (nairobi.clone(), (2026, 12, 21), utc(2026, 12, 21, 3, 25)),
            (nairobi.clone(), (2027, 3, 10), utc(2027, 3, 10, 3, 39)),
            (stockholm.clone(), (2026, 6, 21), utc(2026, 6, 21, 1, 31)),
            (stockholm.clone(), (2026, 12, 21), utc(2026, 12, 21, 7, 43)),
            (stockholm.clone(), (2027, 3, 10), utc(2027, 3, 10, 5, 20)),
            (edmonton.clone(), (2026, 6, 21), utc(2026, 6, 21, 11, 4)),
            (edmonton.clone(), (2026, 12, 21), utc(2026, 12, 21, 15, 48)),
            (edmonton.clone(), (2027, 3, 10), utc(2027, 3, 10, 14, 1)),
        ];
        for (location, (y, m, d), usno) in cases {
            within_a_minute(
                ending(y, m, d)
                    .sunrise(&location)
                    .unwrap()
                    .zoned()
                    .timestamp(),
                usno,
            );
        }
    }

    // The real sunset and sunrise, whatever clock time the Bahá’ís keep there:
    // Europe/Helsinki in June (the day begins at 19:00 on the clock), Europe/Oslo in
    // December, Whitehorse in June, Tromsø at the equinox (the day begins at
    // 18:00; the sun sets at 18:02). US Naval Observatory, rounded to the
    // minute, in UT. Longyearbyen has neither in the polar day or the polar
    // night.
    #[test]
    fn real_sunset_and_sunrise_where_the_day_begins_at_a_clock_time() {
        let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
        let oslo = location(59.9139, 10.7522, jiff::tz::get!("Europe/Oslo"));
        let whitehorse = location(60.7212, -135.0568, jiff::tz::get!("America/Whitehorse"));
        let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
        let day = |y, m, d| Date::from_ymd_opt(y, m, d).unwrap();
        let utc = |y, m, d, h, mi| {
            jiff::tz::TimeZone::UTC
                .at_ymd_hms(y, m, d, h, mi, 0)
                .unwrap()
        };
        // (location, morning, sunrise, evening, sunset)
        let cases = [
            (
                helsinki.clone(),
                day(2026, 6, 21),
                utc(2026, 6, 21, 0, 54),
                day(2026, 6, 21),
                utc(2026, 6, 21, 19, 50),
            ),
            (
                oslo,
                day(2026, 12, 21),
                utc(2026, 12, 21, 8, 18),
                day(2026, 12, 21),
                utc(2026, 12, 21, 14, 12),
            ),
            (
                whitehorse,
                day(2026, 6, 21),
                utc(2026, 6, 21, 11, 27),
                day(2026, 6, 20),
                utc(2026, 6, 21, 6, 37),
            ),
            (
                tromso.clone(),
                day(2026, 3, 20),
                utc(2026, 3, 20, 4, 44),
                day(2026, 3, 20),
                utc(2026, 3, 20, 17, 2),
            ),
        ];
        for (location, morning, sunrise, evening, sunset) in cases {
            within_a_minute(
                location
                    .clone()
                    .real_sunrise(morning)
                    .unwrap()
                    .unwrap()
                    .timestamp(),
                sunrise,
            );
            within_a_minute(
                location
                    .clone()
                    .real_sunset(evening)
                    .unwrap()
                    .unwrap()
                    .timestamp(),
                sunset,
            );
        }
        // The day itself still begins at the clock time.
        assert_eq!(
            helsinki.sunset(day(2026, 6, 21)).unwrap().timestamp(),
            jiff::tz::get!("Europe/Helsinki")
                .at_ymd_hms(2026, 6, 21, 19, 0, 0)
                .unwrap()
        );
        assert_eq!(
            tromso.sunset(day(2026, 3, 20)).unwrap().timestamp(),
            jiff::tz::get!("Europe/Oslo")
                .at_ymd_hms(2026, 3, 20, 18, 0, 0)
                .unwrap()
        );
        let longyearbyen = location(78.2232, 15.6267, jiff::tz::get!("Arctic/Longyearbyen"));
        for date in [day(2026, 6, 21), day(2026, 12, 21)] {
            assert_eq!(longyearbyen.real_sunset(date).unwrap(), None, "{date}");
            assert_eq!(longyearbyen.real_sunrise(date).unwrap(), None, "{date}");
        }
    }

    // The region whose times are kept: Europe/Helsinki in Finland; Lerwick in
    // Shetland, the United Kingdom's region beyond 60°; Tromsø in Norway;
    // none in Europe/Stockholm, which keeps the sun, or at the South Pole, which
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
    // evening before's sunset and the morning after's sunrise.
    #[test]
    fn sunset_and_sunrise_on_a_day_the_clock_skipped() {
        let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
        let day = |d| Date::from_ymd_opt(2011, 12, d).unwrap();
        let thursday = apia.real_sunset(day(29)).unwrap();
        assert!(thursday.is_some());
        assert_eq!(apia.real_sunset(day(30)).unwrap(), thursday);
        assert_ne!(apia.real_sunset(day(31)).unwrap(), thursday);
        let saturday = apia.real_sunrise(day(31)).unwrap();
        assert!(saturday.is_some());
        assert_eq!(apia.real_sunrise(day(30)).unwrap(), saturday);
        assert_ne!(apia.real_sunrise(day(29)).unwrap(), saturday);
    }

    // The same with clock times: no region's clock skipped a day, so the
    // South Pole, which keeps the fallback's 06:00 sunrise and 12:00 noon,
    // on Samoa's clock. The skipped day has Saturday's sunrise and noon at
    // those clock times, as the real ones do; the sunset is Thursday's.
    #[test]
    fn clock_times_on_a_day_the_clock_skipped() {
        let pole = location(-90.0, 0.0, jiff::tz::get!("Pacific/Apia"));
        let day = |d| Date::from_ymd_opt(2011, 12, d).unwrap();
        let at = |d, h| {
            jiff::tz::get!("Pacific/Apia")
                .at_ymd_hms(2011, 12, d, h, 0, 0)
                .unwrap()
        };
        assert_eq!(pole.sunrise(day(30)).unwrap().timestamp(), at(31, 6));
        assert_eq!(pole.solar_noon(day(30)).unwrap().timestamp(), at(31, 12));
        assert_eq!(pole.sunset(day(30)).unwrap().timestamp(), at(29, 18));
    }

    // "Supported range" in docs/design.md: the last day is the one 19 ‘Alá’
    // 1155 ends on, with a clock time (the South Pole) as with the Sun. Off
    // Chile on UTC+2 the last sunset is after midnight on the clock, already
    // the day after; the moment before it is still on 19 ‘Alá’ 1155.
    #[test]
    fn the_last_supported_day() {
        let last_date = BadiDate::new(1155, BadiMonth::Ala, 19).unwrap();
        let last = Date::from(last_date);
        let ship = location(-55.0, -100.0, jiff::tz::get!("Etc/GMT-2"));
        assert!(ship.sunset(last).unwrap().date() > last);
        for place in [
            Location::TEHRAN,
            location(-90.0, 0.0, TimeZone::UTC),
            ship.clone(),
        ] {
            let sunset = place.sunset(last).unwrap();
            assert!(place.sunrise(last).is_ok(), "{place:?}");
            assert!(place.solar_noon(last).is_ok(), "{place:?}");
            for after in [last.tomorrow().unwrap(), "3500-06-01".parse().unwrap()] {
                for found in [
                    place.sunset(after),
                    place.sunrise(after),
                    place.solar_noon(after),
                ] {
                    assert!(
                        matches!(found, Err(BadiDateError::DateNotSupported)),
                        "{place:?} {after} {found:?}"
                    );
                }
            }
            let before = sunset.timestamp() - SignedDuration::from_nanos(1);
            let moment = BadiMoment::at(before, &place).unwrap();
            assert_eq!(moment.date(), last_date, "{place:?}");
            assert!(matches!(
                BadiMoment::at(sunset.timestamp(), &place),
                Err(BadiDateError::DateNotSupported)
            ));
        }
    }

    // A zone Jiff doesn't know cannot be saved, so it cannot be read either.
    #[test]
    fn an_unknown_time_zone_is_not_read() {
        let json = r#"{"coordinates":{"latitude":39.6,"longitude":-105.0},"time_zone":"Etc/Unknown","approximate":false}"#;
        assert!(serde_json::from_str::<Location>(json).is_err());
        assert!(
            serde_json::from_str::<Location>(&json.replace("Etc/Unknown", "Asia/Tehran")).is_ok()
        );
    }

    // On Jiff's last day, 18:00 at UTC−6 is past Jiff's last moment:
    // the fallback's sunset there is not supported, not a panic.
    #[test]
    fn clock_time_past_the_end_of_jiff() {
        let pole = location(-90.0, 0.0, jiff::tz::get!("Etc/GMT+6"));
        assert!(matches!(
            pole.sunset(Date::MAX),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}
