use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::Coordinates;

/// A place: its [`Coordinates`], its time zone, and whether it is known or
/// approximate ("Place and time zone" in `docs/design.md`).
///
/// The coordinates decide when each Badí' day begins there. The time zone is
/// the place's clock: it reads clock times given there, and sets the 18:00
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

    /// A known place.
    pub fn new(coordinates: Coordinates, time_zone: Tz) -> Self {
        Self {
            coordinates,
            time_zone,
            approximate: false,
        }
    }

    /// An approximate place, such as a phone's approximate location.
    pub fn new_approximate(coordinates: Coordinates, time_zone: Tz) -> Self {
        Self {
            approximate: true,
            ..Self::new(coordinates, time_zone)
        }
    }

    /// The same place, marked as approximate.
    pub fn approximate(self) -> Self {
        Self {
            approximate: true,
            ..self
        }
    }

    /// Whether the place is approximate.
    pub fn is_approximate(&self) -> bool {
        self.approximate
    }

    /// The place's coordinates.
    pub fn coordinates(&self) -> Coordinates {
        self.coordinates
    }

    /// The place's time zone: its clock.
    pub fn time_zone(&self) -> Tz {
        self.time_zone
    }
}
