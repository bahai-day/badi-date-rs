//! Shared by the tests in this folder; each file uses only some of it.
#![allow(dead_code)]

use badi_date::{Coordinates, Location};
use jiff::tz::TimeZone;

/// The place at these coordinates, on the clock of the time zone `zone`.
pub fn place(latitude: f64, longitude: f64, zone: &str) -> Location {
    Location::new(
        Coordinates::new(latitude, longitude).unwrap(),
        TimeZone::get(zone).unwrap(),
    )
}

/// Littleton, Colorado.
pub fn littleton() -> Location {
    place(39.613319, -105.016647, "America/Denver")
}
