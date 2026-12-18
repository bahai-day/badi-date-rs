use chrono::{MappedLocalTime, NaiveTime};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

use crate::{
    BadiDateError, BadiDateTime, BadiMonth, Coordinates, NaiveBadiDate,
    badi_date::zone_locations::zone_coordinates,
};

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

    /// The moments at this location when its clock shows `hour:min:sec` on
    /// the Badí‘ date `year`, `month`, `day`, as chrono's
    /// `TimeZone::with_ymd_and_hms`: one, two (earliest first) or none
    /// ([`NaiveBadiDateTime::and_location`](crate::NaiveBadiDateTime::and_location)). A clock time that does not
    /// exist, such as 24:00, is none, as in chrono. A date not in the
    /// calendar is an error, as in [`NaiveBadiDate::new`].
    pub fn with_ymd_and_hms(
        &self,
        year: u16,
        month: BadiMonth,
        day: u16,
        hour: u32,
        min: u32,
        sec: u32,
    ) -> Result<MappedLocalTime<BadiDateTime>, BadiDateError> {
        let date = NaiveBadiDate::new(year, month, day)?;
        match NaiveTime::from_hms_opt(hour, min, sec) {
            Some(time) => date.and_time(time).and_location(*self),
            None => Ok(MappedLocalTime::None),
        }
    }
}
