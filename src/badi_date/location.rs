use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::{BadiDateError, Coordinates, badi_date::zone_locations::zone_coordinates};

/// A location: its [`Coordinates`], its time zone, and whether it is known or
/// approximate ("Location and time zone" in `docs/design.md`).
///
/// The coordinates decide when each Badí‘ day begins there. The time zone is
/// the location's clock: it reads clock times given there, and sets the 18:00
/// start where there is no sunset.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Location {
    coordinates: Coordinates,
    time_zone: Tz,
    approximate: bool,
}

impl Location {
    /// Ṭihrán, the point of reference for Naw-Rúz and the Twin Holy
    /// Birthdays, with its time zone.
    pub const TEHRAN: Location = Location {
        coordinates: Coordinates::TEHRAN,
        time_zone: Tz::Asia__Tehran,
        approximate: false,
    };

    /// A known location.
    pub fn new(coordinates: Coordinates, time_zone: Tz) -> Self {
        Self {
            coordinates,
            time_zone,
            approximate: false,
        }
    }

    /// An approximate location, such as a phone's approximate location.
    pub fn new_approximate(coordinates: Coordinates, time_zone: Tz) -> Self {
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
    pub fn approximate_from_time_zone(time_zone: Tz) -> Result<Self, BadiDateError> {
        Ok(Self::new_approximate(
            zone_coordinates(time_zone)?,
            time_zone,
        ))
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
    pub fn time_zone(&self) -> Tz {
        self.time_zone
    }
}
