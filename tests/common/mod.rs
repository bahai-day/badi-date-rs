//! Shared by the tests in this folder; each file uses only some of it.
#![allow(dead_code)]

use badi_date::{BadiDate, Coordinates, Location};
use jiff::{civil::Date, tz::TimeZone};

/// The place at these coordinates, on the clock of the time zone `zone`.
pub fn place(latitude: f64, longitude: f64, zone: &str) -> Location {
    Location::new(
        Coordinates::new(latitude, longitude).unwrap(),
        TimeZone::get(zone).unwrap(),
    )
}

/// The Badí‘ date that ends on a Gregorian day (`YYYY-MM-DD`).
pub fn ending(day: &str) -> BadiDate {
    BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap()
}
