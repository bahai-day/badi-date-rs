use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};
use wherror::Error;

/// WGS-84 GPS coordinates used to calculate sunset times at a [`Location`][`crate::Location`]
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Coordinates {
    /// The latitude `(-90...=90.)` in the WGS-84 coordinate system
    pub latitude: f64,
    /// The longitude `(-180...=180.)` in the WGS-84 coordinate system
    pub longitude: f64,
}

/// Implement `PartialEq` by rounding each coordinate to nearest 1e-3 degree
/// (about 111 m), which moves sunset by less than a second.
impl PartialEq for Coordinates {
    fn eq(&self, other: &Self) -> bool {
        ((self.latitude * 1e3).round() as i64) == ((other.latitude * 1e3).round() as i64)
            && ((self.longitude * 1e3).round() as i64) == ((other.longitude * 1e3).round() as i64)
    }
}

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

/// Implement `Hash` by rounding each coordinate to nearest 1e-3 degree,
/// matching `PartialEq`.
impl std::hash::Hash for Coordinates {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        ((self.latitude * 1e3).round() as i64).hash(state);
        ((self.longitude * 1e3).round() as i64).hash(state);
    }
}

/// Error returned for invalid [`Coordinates`]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Error, PartialEq, Serialize)]
pub enum CoordinatesError {
    /// The latitude is not within `(-90...=90.)` (inclusive)
    #[error("Latitude must be between -90.0 and 90.0 (inclusive)")]
    LatitudeInvalid,

    /// The longitude is not within `(-180...=180.)` inclusive
    #[error("Longitude must be between -180.0 and 180.0 (inclusive)")]
    LongitudeInvalid,
}

impl fmt::Display for Coordinates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.6},{:.6}", self.latitude, self.longitude)
    }
}

impl CoordinatesError {
    /// Message to display for the [`CoordinatesError`]
    pub fn message(&self) -> String {
        match self {
            CoordinatesError::LatitudeInvalid => {
                "Latitude must be between -90.0 and 90.0 (inclusive)".to_string()
            }
            CoordinatesError::LongitudeInvalid => {
                "Longitude must be between -180.0 and 180.0 (inclusive)".to_string()
            }
        }
    }
}

impl Coordinates {
    /// Ṭihrán, the point of reference for Naw-Rúz and the Twin Holy Birthdays
    /// (Universal House of Justice, letter of 10 July 2014). Its time zone is
    /// `chrono_tz::Asia::Tehran`.
    pub const TEHRAN: Coordinates = Coordinates {
        latitude: 35.6892,
        longitude: 51.3890,
    };

    /// Create a new set of WGS-84 GPS coordinates used in calculating sunset times
    /// (ensure these match the time zone being used!)
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, CoordinatesError> {
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(CoordinatesError::LatitudeInvalid);
        }
        if !(-180.0..=180.0).contains(&longitude) {
            return Err(CoordinatesError::LongitudeInvalid);
        }
        Ok(Self {
            latitude,
            longitude,
        })
    }
}
