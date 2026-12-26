//! Shared by the tests in this folder.

use badi_date::{Coordinates, Location};

/// Littleton, Colorado.
pub fn littleton() -> Location {
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        jiff::tz::get!("America/Denver"),
    )
}
