use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};

use crate::BadiDateError;

/// A geographic point on Earth in WGS-84 latitude and longitude (as used by GPS).
///
/// Used by [`Location`](crate::Location) to calculate local sunrise, solar
/// noon, and sunset times. Values must be created with [`Coordinates::new`] or
/// [`Coordinates::constant`], which validate the ranges:
///
/// ```compile_fail
/// use badi_date::Coordinates;
/// let invalid = Coordinates { latitude: f64::NAN, longitude: 0.0 };
/// ```
///
/// Both values are rounded to `0.00001°` (about 1 meter), which shifts sunset
/// by only a few milliseconds. Two `Coordinates` are equal when their rounded
/// values match, so equal coordinates always produce the same sun times.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Coordinates {
    latitude: f64,
    longitude: f64,
}

/// [`Coordinates::new`] refuses NaN, the one number not equal to itself.
impl Eq for Coordinates {}

/// Deserializes through [`Coordinates::new`], so the values are checked.
impl<'de> Deserialize<'de> for Coordinates {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Fields {
            latitude: f64,
            longitude: f64,
        }
        let Fields {
            latitude,
            longitude,
        } = Fields::deserialize(deserializer)?;
        Self::new(latitude, longitude).map_err(serde::de::Error::custom)
    }
}

/// Equal coordinates hash alike: [`Coordinates::new`] leaves no −0.0, which
/// would equal 0.0 with other bits.
impl std::hash::Hash for Coordinates {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.latitude.to_bits().hash(state);
        self.longitude.to_bits().hash(state);
    }
}

impl fmt::Display for Coordinates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.5},{:.5}", self.latitude, self.longitude)
    }
}

impl Coordinates {
    /// Ṭihrán, the point of reference for Naw-Rúz and the Twin Holy Birthdays
    /// (Universal House of Justice, letter of 10 July 2014). Its time zone is
    /// `jiff::tz::get!("Asia/Tehran")`.
    pub const TEHRAN: Coordinates = Coordinates {
        latitude: 35.6892,
        longitude: 51.3890,
    };

    /// Returns the latitude in degrees (`-90.0` to `90.0`, north positive).
    pub const fn latitude(&self) -> f64 {
        self.latitude
    }

    /// Returns the longitude in degrees (`-180.0` to `180.0`, east positive).
    pub const fn longitude(&self) -> f64 {
        self.longitude
    }

    /// Creates validated WGS-84 coordinates, rounded to `0.00001°` (about 1 m).
    ///
    /// Pair coordinates with a time zone in [`Location::new`](crate::Location::new).
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::LatitudeInvalid`] if `latitude` is outside `-90.0..=90.0`,
    ///   `NaN`, or infinite.
    /// - [`BadiDateError::LongitudeInvalid`] if `longitude` is outside `-180.0..=180.0`,
    ///   `NaN`, or infinite.
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, BadiDateError> {
        let latitude = rounded(latitude, 90.0).ok_or(BadiDateError::LatitudeInvalid)?;
        let longitude = rounded(longitude, 180.0).ok_or(BadiDateError::LongitudeInvalid)?;
        Ok(Self {
            latitude,
            longitude,
        })
    }

    /// Creates coordinates from fixed values in your code, rounded as by
    /// [`Self::new`]. For values that might be invalid, such as user input,
    /// use [`Self::new`].
    ///
    /// ```
    /// use badi_date::Coordinates;
    ///
    /// const LITTLETON: Coordinates = Coordinates::constant(39.613319, -105.016647);
    /// ```
    ///
    /// In a `const`, invalid coordinates do not compile. Latitude stops at 90°:
    ///
    /// ```compile_fail,E0080
    /// use badi_date::Coordinates;
    ///
    /// const LITTLETON: Coordinates = Coordinates::constant(99.613319, -105.016647);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics when [`Coordinates::new`] would return an error.
    pub const fn constant(latitude: f64, longitude: f64) -> Self {
        match (rounded(latitude, 90.0), rounded(longitude, 180.0)) {
            (Some(latitude), Some(longitude)) => Self {
                latitude,
                longitude,
            },
            _ => panic!("invalid coordinates"),
        }
    }
}

/// `degrees` rounded to 0.00001°, or `None` if it is `NaN` or outside
/// `-limit..=limit`. `const`, for [`Coordinates::new`] and
/// [`Coordinates::constant`] to share.
const fn rounded(degrees: f64, limit: f64) -> Option<f64> {
    if -limit <= degrees && degrees <= limit {
        // Adding 0.0 makes −0.0 into 0.0.
        Some((degrees * 1e5).round() / 1e5 + 0.0)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::{
        DateTestExt as _, TimeTestExt as _, TimeZoneTestExt as _, ZonedTestExt as _,
    };
    use jiff::{
        SignedDuration, Timestamp,
        civil::{Date, Time},
    };
    // Rules: "Location and time zone" in docs/design.md. Range checks for finite
    // values are in `the_limits_are_inside`.

    use std::collections::HashSet;

    use crate::{
        BadiDate, BadiDateError, BadiMoment, Coordinates, Location, test_support::location,
    };

    #[test]
    fn rejects_nan_and_infinity() {
        assert!(matches!(
            Coordinates::new(0.0, f64::NAN),
            Err(BadiDateError::LongitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(f64::INFINITY, 0.0),
            Err(BadiDateError::LatitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(f64::NEG_INFINITY, 0.0),
            Err(BadiDateError::LatitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(0.0, f64::INFINITY),
            Err(BadiDateError::LongitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(0.0, f64::NEG_INFINITY),
            Err(BadiDateError::LongitudeInvalid)
        ));
    }

    #[test]
    fn tehran() {
        assert_eq!(Coordinates::TEHRAN.latitude(), 35.6892);
        assert_eq!(Coordinates::TEHRAN.longitude(), 51.3890);
    }

    #[test]
    fn display_prints_latitude_first() {
        let littleton = Coordinates::new(39.613319, -105.016647).unwrap();
        let shown = littleton.to_string();
        let (first, second) = shown.split_once(',').unwrap();
        assert_eq!(first.trim().parse::<f64>().unwrap(), 39.61332);
        assert_eq!(second.trim().parse::<f64>().unwrap(), -105.01665);
    }

    #[test]
    fn display_has_no_zero_padding() {
        let sydney = Coordinates::new(-33.8688, 151.2093).unwrap();
        assert_eq!(sydney.to_string(), "-33.86880,151.20930");
    }

    // The edges of WGS-84 coordinates: the poles, the 180th meridian, the 60th
    // parallels and just beyond, negative zero, numbers too
    // small to matter, and equal coordinates hashing alike ("Location and time
    // zone", "When a day begins" and "Clock times in the far north and south"
    // in docs/design.md). Sun times from the US Naval Observatory, rounded to
    // the minute: https://aa.usno.navy.mil/api/rstt/oneday

    fn evening() -> Date {
        Date::from_ymd_opt(2026, 3, 20).unwrap()
    }

    fn at(hour: u32) -> Time {
        Time::from_hms_opt(hour, 0, 0).unwrap()
    }

    /// `moment` is within a minute of the USNO time `h:m` UT on `day`.
    fn near_usno(moment: Timestamp, day: u32, h: u32, m: u32) {
        let usno = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 3, day, h, m, 0)
            .unwrap();
        let gap = (moment.with_timezone(&jiff::tz::TimeZone::UTC) - usno).abs();
        assert!(
            gap <= SignedDuration::from_secs(60),
            "{moment} vs USNO {usno}"
        );
    }

    // ±90° and ±180° are inside the range; the next number out is not.
    #[test]
    fn the_limits_are_inside() {
        for (latitude, longitude) in [
            (90.0, 180.0),
            (-90.0, -180.0),
            (90.0, -180.0),
            (-90.0, 180.0),
        ] {
            assert!(Coordinates::new(latitude, longitude).is_ok());
        }
        assert!(matches!(
            Coordinates::new(90.0_f64.next_up(), 0.0),
            Err(BadiDateError::LatitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new((-90.0_f64).next_down(), 0.0),
            Err(BadiDateError::LatitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(0.0, 180.0_f64.next_up()),
            Err(BadiDateError::LongitudeInvalid)
        ));
        assert!(matches!(
            Coordinates::new(0.0, (-180.0_f64).next_down()),
            Err(BadiDateError::LongitudeInvalid)
        ));
    }

    // At both poles, at every longitude, outside every region: the day begins
    // at 18:00 and the sunrise is 06:00 on the clock, in polar day and night.
    #[test]
    fn the_poles() {
        for latitude in [90.0, -90.0] {
            for longitude in [-180.0, -150.0, -100.0, 0.0, 20.0, 180.0] {
                for tz in [jiff::tz::TimeZone::UTC, jiff::tz::get!("America/Anchorage")] {
                    let pole = location(latitude, longitude, tz);
                    for day in [(2026, 3, 20), (2026, 6, 21), (2026, 12, 21)] {
                        let day = Date::from_ymd_opt(day.0, day.1, day.2).unwrap();
                        let start = pole.sunset(day).unwrap();
                        assert_eq!(start.datetime(), day.and_time(at(18)), "{pole:?} {day}");
                        let sunrise = BadiDate::try_from(day).unwrap().sunrise(&pole).unwrap();
                        assert_eq!(
                            sunrise.zoned().datetime(),
                            day.and_time(at(6)),
                            "{pole:?} {day}"
                        );
                    }
                }
            }
        }
    }

    // Where the equator meets the prime meridian, and on the 180th meridian
    // from each side, at the equinox: the USNO times.
    #[test]
    fn null_island_and_the_date_line() {
        let null_island = location(0.0, 0.0, jiff::tz::TimeZone::UTC);
        near_usno(
            null_island.sunset(evening()).unwrap().timestamp(),
            20,
            18,
            11,
        );
        let date = BadiDate::try_from(evening()).unwrap();
        near_usno(
            date.sunrise(&null_island).unwrap().zoned().timestamp(),
            20,
            6,
            4,
        );
        // On UTC+12 the sunset at 06:11 UT is 18:11 on the clock.
        for longitude in [180.0, -180.0] {
            let line = location(0.0, longitude, jiff::tz::get!("Etc/GMT-12"));
            near_usno(line.sunset(evening()).unwrap().timestamp(), 20, 6, 11);
        }
    }

    // Coordinates are rounded to 0.00001°, about 1 m: numbers that round
    // alike are one place, with one hash and one sunset, also at 60°, where
    // the day begins at sunset and just beyond at 18:00.
    #[test]
    fn rounded_to_five_decimals() {
        let place = |latitude, longitude| Coordinates::new(latitude, longitude).unwrap();
        let littleton = place(39.613_319, -105.016_647);
        assert_eq!(littleton.latitude(), 39.613_32);
        assert_eq!(littleton.longitude(), -105.016_65);
        let sunset = |coordinates| {
            Location::new(coordinates, jiff::tz::TimeZone::UTC)
                .sunset(evening())
                .unwrap()
        };
        let here = place(60.0, 17.0);
        for same in [
            place(60.000_004, 17.0),
            place(59.999_996, 17.000_004),
            place(60.0_f64.next_up(), 17.0_f64.next_down()),
        ] {
            assert_eq!(here, same);
            let set: HashSet<Coordinates> = [here, same].into_iter().collect();
            assert_eq!(set.len(), 1, "{same:?}");
            assert_eq!(sunset(here), sunset(same), "{same:?}");
        }
        for other in [place(60.000_01, 17.0), place(60.0, 17.000_01)] {
            assert_ne!(here, other);
            let set: HashSet<Coordinates> = [here, other].into_iter().collect();
            assert_eq!(set.len(), 2, "{other:?}");
        }
    }

    // Saved as JSON and read back, coordinates are the same. These have
    // more digits than serde_json reads exactly.
    #[test]
    fn json_keeps_the_coordinates() {
        for step in 0..20_000 {
            let share = f64::from(step) / 19_999.0;
            let place = Coordinates::new(share * 180.0 - 90.0, share * 360.0 - 180.0).unwrap();
            let json = serde_json::to_string(&place).unwrap();
            let back: Coordinates = serde_json::from_str(&json).unwrap();
            assert_eq!(back, place, "{json}");
        }
    }

    // Negative zero is zero, and numbers too small to measure are too: the
    // same coordinates and hash.
    #[test]
    fn negative_zero_and_tiny_numbers() {
        let zero = Coordinates::new(0.0, 0.0).unwrap();
        for (latitude, longitude) in [
            (-0.0, -0.0),
            (-0.0, 0.0),
            (f64::MIN_POSITIVE, -f64::MIN_POSITIVE),
            (-5e-324, 5e-324),
            (-0.000_004, 0.000_004),
        ] {
            let other = Coordinates::new(latitude, longitude).unwrap();
            assert_eq!(other, zero);
            let set: HashSet<Coordinates> = [zero, other].into_iter().collect();
            assert_eq!(set.len(), 1, "{other:?}");
        }
    }

    // The 60th parallels belong to the sunset side; the next coordinate beyond
    // them, outside the regions, begins the day at 18:00.
    #[test]
    fn the_60th_parallels() {
        for (latitude, beyond) in [(60.0, 60.000_01), (-60.0, -60.000_01)] {
            let on = location(latitude, -45.0, jiff::tz::TimeZone::UTC);
            let off = location(beyond, -45.0, jiff::tz::TimeZone::UTC);
            let start = on.sunset(evening()).unwrap();
            assert!(
                start.second() != 0 || start.nanosecond() != 0,
                "{latitude}: {start}"
            );
            assert_eq!(
                off.sunset(evening()).unwrap().datetime(),
                evening().and_time(at(18)),
                "{beyond}"
            );
        }
    }

    // The same moment at two places is equal (`BadiMoment` docs), so it
    // hashes alike too.
    #[test]
    fn the_same_moment_at_two_places_hashes_alike() {
        // After sunset in Ṭihrán (Naw-Rúz 183), before it on Null Island.
        let moment = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 3, 20, 16, 0, 0)
            .unwrap();
        let tehran = BadiMoment::at(moment, &Location::TEHRAN).unwrap();
        let null_island =
            BadiMoment::at(moment, &location(0.0, 0.0, jiff::tz::TimeZone::UTC)).unwrap();
        assert_eq!(tehran, null_island);
        assert_ne!(tehran.date(), null_island.date());
        let set: HashSet<BadiMoment> = [tehran.clone(), null_island].into_iter().collect();
        assert_eq!(set.len(), 1);
        let later = tehran.checked_add(SignedDuration::from_nanos(1)).unwrap();
        let set: HashSet<BadiMoment> = [tehran, later].into_iter().collect();
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn constant_works_in_a_const() {
        const LITTLETON: Coordinates = Coordinates::constant(39.613_319, -105.016_647);
        assert_eq!(LITTLETON.latitude(), 39.613_32);
        assert_eq!(LITTLETON.longitude(), -105.016_65);
        const CORNER: Coordinates = Coordinates::constant(-90.0, 180.0);
        assert_eq!(CORNER.latitude(), -90.0);
        assert_eq!(CORNER.longitude(), 180.0);
    }

    #[test]
    #[should_panic(expected = "invalid coordinates")]
    fn constant_panics_on_invalid_latitude() {
        Coordinates::constant(100.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "invalid coordinates")]
    fn constant_panics_on_invalid_longitude() {
        Coordinates::constant(0.0, f64::NAN);
    }
}
