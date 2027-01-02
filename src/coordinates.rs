#[cfg(feature = "unstable-format")]
use std::{fmt, str::FromStr};

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize};

use crate::Error;

/// A geographic point on Earth in World Geodetic System 1984 (WGS-84) latitude
/// and longitude, as used by the Global Positioning System (GPS).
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
///
/// # Formatting and parsing
///
/// With the `unstable-format` feature, `{}` prints a short form that `parse`
/// reads back, and `{:#}` prints a pretty form for people. Both give the
/// latitude first, then the longitude.
///
/// ```
/// # #[cfg(feature = "unstable-format")]
/// # {
/// use badi_date::Coordinates;
///
/// let lima = Coordinates::new(-12.0464, -77.0428)?;
/// assert_eq!(format!("{lima}"), "12.0464S,77.0428W");
/// assert_eq!(format!("{lima:#}"), "12.04640° S, 77.04280° W");
/// assert_eq!("12.0464S,77.0428W".parse::<Coordinates>()?, lima);
/// # }
/// # Ok::<(), badi_date::Error>(())
/// ```
///
/// Without the feature, print [`latitude()`](Self::latitude) and
/// [`longitude()`](Self::longitude).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct Coordinates {
    latitude: f64,
    longitude: f64,
}

/// [`Coordinates::new`] refuses NaN, the one number not equal to itself.
impl Eq for Coordinates {}

/// Deserializes through [`Coordinates::new`], so the values are checked.
#[cfg(feature = "serde")]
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

/// Writes the forms described in the [`Coordinates`] docs.
#[cfg(feature = "unstable-format")]
impl fmt::Display for Coordinates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            return f.write_str(&self.pretty_text());
        }
        let (north_south, east_west) = self.hemispheres();
        let (latitude, longitude) = (self.latitude.abs(), self.longitude.abs());
        write!(f, "{latitude}{north_south},{longitude}{east_west}")
    }
}

/// Reads the text that `{}` writes, such as `12.0464S,77.0428W`.
///
/// # Errors
///
/// - [`Error::CoordinatesTextInvalid`] if the text is in another form.
/// - [`Error::LatitudeInvalid`] or [`Error::LongitudeInvalid`] as in
///   [`Coordinates::new`].
#[cfg(feature = "unstable-format")]
impl FromStr for Coordinates {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // `f64` also reads signs, exponents and `NaN`.
        let degrees = |text: &str, positive: char, negative: char| {
            let number = text.strip_suffix([positive, negative])?;
            let plain = number.bytes().all(|b| b.is_ascii_digit() || b == b'.');
            let degrees: f64 = number.parse().ok().filter(|_| plain)?;
            Some(if text.ends_with(negative) {
                -degrees
            } else {
                degrees
            })
        };
        let (latitude, longitude) = text
            .split_once(',')
            .and_then(|(latitude, longitude)| {
                Some((degrees(latitude, 'N', 'S')?, degrees(longitude, 'E', 'W')?))
            })
            .ok_or_else(|| Error::CoordinatesTextInvalid(text.to_string()))?;
        Self::new(latitude, longitude)
    }
}

impl Coordinates {
    /// The letters of the hemispheres: `N` or `S`, and `E` or `W`.
    fn hemispheres(&self) -> (char, char) {
        (
            if self.latitude < 0.0 { 'S' } else { 'N' },
            if self.longitude < 0.0 { 'W' } else { 'E' },
        )
    }

    /// The coordinates for people to read, such as `12.04640° S, 77.04280° W`:
    /// what `{:#}` writes, and what this crate's errors say without the
    /// `unstable-format` feature too.
    pub(crate) fn pretty_text(&self) -> String {
        let (north_south, east_west) = self.hemispheres();
        let (latitude, longitude) = (self.latitude.abs(), self.longitude.abs());
        format!("{latitude:.5}° {north_south}, {longitude:.5}° {east_west}")
    }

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

    /// Creates validated World Geodetic System 1984 (WGS-84) coordinates,
    /// rounded to `0.00001°` (about 1 m).
    ///
    /// Pair coordinates with a time zone in [`Location::new`](crate::Location::new).
    ///
    /// # Errors
    ///
    /// - [`Error::LatitudeInvalid`] if `latitude` is outside `-90.0..=90.0`,
    ///   `NaN`, or infinite.
    /// - [`Error::LongitudeInvalid`] if `longitude` is outside `-180.0..=180.0`,
    ///   `NaN`, or infinite.
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, Error> {
        let latitude = rounded(latitude, 90.0).ok_or(Error::LatitudeInvalid)?;
        let longitude = rounded(longitude, 180.0).ok_or(Error::LongitudeInvalid)?;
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
    /// const MUMBAI: Coordinates = Coordinates::constant(19.0760, 72.8777);
    /// ```
    ///
    /// In a `const`, invalid coordinates do not compile. Latitude stops at 90°:
    ///
    /// ```compile_fail,E0080
    /// use badi_date::Coordinates;
    ///
    /// const MUMBAI: Coordinates = Coordinates::constant(99.0760, 72.8777);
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
    use std::{assert_matches, collections::HashSet};

    use jiff::civil::{Date, date};

    use crate::{BadiDate, Coordinates, Error, Location, test_support::location};

    // Range checks for finite values are in `the_limits_are_inside`.
    #[test]
    fn rejects_nan_and_infinity() {
        assert_matches!(
            Coordinates::new(0.0, f64::NAN),
            Err(Error::LongitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(f64::INFINITY, 0.0),
            Err(Error::LatitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(f64::NEG_INFINITY, 0.0),
            Err(Error::LatitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(0.0, f64::INFINITY),
            Err(Error::LongitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(0.0, f64::NEG_INFINITY),
            Err(Error::LongitudeInvalid)
        );
    }

    #[test]
    fn tehran() {
        assert_eq!(Coordinates::TEHRAN.latitude(), 35.6892);
        assert_eq!(Coordinates::TEHRAN.longitude(), 51.3890);
    }

    // Latitude first, then longitude, each with its hemisphere's letter: the
    // short form, which reads back as the same coordinates, and the pretty
    // form with five decimals.
    #[cfg(feature = "unstable-format")]
    #[test]
    fn short_and_pretty_text() {
        for (latitude, longitude, short, pretty) in [
            // Suva, Sydney, Ṭihrán, Quito and Lima.
            (
                -18.124_804,
                178.450_079,
                "18.1248S,178.45008E",
                "18.12480° S, 178.45008° E",
            ),
            (
                -33.8688,
                151.2093,
                "33.8688S,151.2093E",
                "33.86880° S, 151.20930° E",
            ),
            (
                35.6892,
                51.389,
                "35.6892N,51.389E",
                "35.68920° N, 51.38900° E",
            ),
            (
                -0.1807,
                -78.4678,
                "0.1807S,78.4678W",
                "0.18070° S, 78.46780° W",
            ),
            (
                -12.0464,
                -77.0428,
                "12.0464S,77.0428W",
                "12.04640° S, 77.04280° W",
            ),
            (0.0, 0.0, "0N,0E", "0.00000° N, 0.00000° E"),
            (-90.0, 180.0, "90S,180E", "90.00000° S, 180.00000° E"),
            (
                0.00001,
                -0.00001,
                "0.00001N,0.00001W",
                "0.00001° N, 0.00001° W",
            ),
        ] {
            let place = Coordinates::new(latitude, longitude).unwrap();
            assert_eq!(format!("{place}"), short);
            assert_eq!(format!("{place:#}"), pretty);
            assert_eq!(short.parse::<Coordinates>().unwrap(), place, "{short}");
        }
    }

    // Text may have more decimals than are kept, or fewer.
    #[cfg(feature = "unstable-format")]
    #[test]
    fn text_is_rounded_as_new_coordinates_are() {
        let suva = Coordinates::new(-18.124_804, 178.450_079).unwrap();
        for text in ["18.124804S,178.450079E", "18.12480S,178.45008E"] {
            assert_eq!(text.parse::<Coordinates>().unwrap(), suva, "{text}");
        }
        assert_eq!(
            "18S,178.E".parse::<Coordinates>().unwrap(),
            Coordinates::new(-18.0, 178.0).unwrap()
        );
    }

    #[cfg(feature = "unstable-format")]
    #[test]
    fn text_in_another_form_is_refused() {
        for text in [
            "",
            ",",
            "S,W",
            ".S,.W",
            "12.0464S",
            "12.0464,77.0428",
            "-12.0464,-77.0428",
            "-12.0464N,77.0428W",
            "77.0428W,12.0464S",
            "12.0464S,77.0428W,",
            "12.0464S, 77.0428W",
            " 12.0464S,77.0428W",
            "12.0464s,77.0428w",
            "12.0464° S, 77.0428° W",
            "NaNS,77.0428W",
            "infS,77.0428W",
            "1e1S,77.0428W",
            "12,0464S,77,0428W",
        ] {
            assert_matches!(
                text.parse::<Coordinates>(),
                Err(Error::CoordinatesTextInvalid(refused)) if refused == text,
                "{text}"
            );
        }
        assert_matches!(
            "90.1S,0E".parse::<Coordinates>(),
            Err(Error::LatitudeInvalid)
        );
        assert_matches!(
            "0N,180.1W".parse::<Coordinates>(),
            Err(Error::LongitudeInvalid)
        );
    }

    // The edges of WGS-84 coordinates: the poles, the 60th parallels and just
    // beyond, negative zero, numbers too small to matter, and equal
    // coordinates hashing alike.

    fn evening() -> Date {
        date(2026, 3, 20)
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
            assert_matches!(Coordinates::new(latitude, longitude), Ok(_));
        }
        assert_matches!(
            Coordinates::new(90.0_f64.next_up(), 0.0),
            Err(Error::LatitudeInvalid)
        );
        assert_matches!(
            Coordinates::new((-90.0_f64).next_down(), 0.0),
            Err(Error::LatitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(0.0, 180.0_f64.next_up()),
            Err(Error::LongitudeInvalid)
        );
        assert_matches!(
            Coordinates::new(0.0, (-180.0_f64).next_down()),
            Err(Error::LongitudeInvalid)
        );
    }

    // At both poles, at every longitude, outside every region: the day begins
    // at 18:00 and the sunrise is 06:00 on the clock, in polar day and night.
    // The North Pole has no clock of its own, so it is on UTC.
    #[test]
    fn the_poles() {
        for (latitude, tz) in [
            (90.0, jiff::tz::TimeZone::UTC),
            (-90.0, jiff::tz::get!("Antarctica/South_Pole")),
        ] {
            for longitude in [-180.0, -150.0, -100.0, 0.0, 20.0, 180.0] {
                let pole = location(latitude, longitude, tz.clone());
                for day in [date(2026, 3, 20), date(2026, 6, 21), date(2026, 12, 21)] {
                    let start = pole.sunset(day).unwrap();
                    assert_eq!(start.datetime(), day.at(18, 0, 0, 0), "{pole:?} {day}");
                    let sunrise = BadiDate::try_from(day).unwrap().sunrise(&pole);
                    assert_eq!(
                        sunrise.zoned_date_time().datetime(),
                        day.at(6, 0, 0, 0),
                        "{pole:?} {day}"
                    );
                }
            }
        }
    }

    // Coordinates are rounded to 0.00001°, about 1 m: numbers that round
    // alike are one place, with one hash and one sunset, also at 60°, where
    // the day begins at sunset and just beyond at 18:00.
    #[test]
    fn rounded_to_five_decimals() {
        let place = |latitude, longitude| Coordinates::new(latitude, longitude).unwrap();
        let dhaka = place(23.810_332, 90.412_518);
        assert_eq!(dhaka.latitude(), 23.810_33);
        assert_eq!(dhaka.longitude(), 90.412_52);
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
    #[cfg(feature = "serde")]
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
            let on = location(latitude, -45.0, jiff::tz::get!("Etc/GMT+3"));
            let off = location(beyond, -45.0, jiff::tz::get!("Etc/GMT+3"));
            let start = on.sunset(evening()).unwrap();
            assert!(
                start.second() != 0 || start.nanosecond() != 0,
                "{latitude}: {start}"
            );
            assert_eq!(
                off.sunset(evening()).unwrap().datetime(),
                evening().at(18, 0, 0, 0),
                "{beyond}"
            );
        }
    }

    #[test]
    fn constant_works_in_a_const() {
        const DAKAR: Coordinates = Coordinates::constant(14.716_677, -17.467_686);
        assert_eq!(DAKAR.latitude(), 14.716_68);
        assert_eq!(DAKAR.longitude(), -17.467_69);
        const CORNER: Coordinates = Coordinates::constant(-90.0, 180.0);
        assert_eq!(CORNER.latitude(), -90.0);
        assert_eq!(CORNER.longitude(), 180.0);
        // Outside a `const` too, it rounds the same: Suva.
        let suva = Coordinates::constant(-18.124_804, 178.450_079);
        assert_eq!(suva.latitude(), -18.124_8);
        assert_eq!(suva.longitude(), 178.450_08);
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
