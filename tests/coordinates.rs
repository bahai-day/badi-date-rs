// Rules: "Location and time zone" in docs/design.md. Range checks for finite
// values are in tests/no_panic.rs.

use badi_date::{Coordinates, CoordinatesError};

#[test]
fn rejects_nan_and_infinity() {
    assert_eq!(
        Coordinates::new(0.0, f64::NAN),
        Err(CoordinatesError::LongitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(f64::INFINITY, 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(f64::NEG_INFINITY, 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, f64::INFINITY),
        Err(CoordinatesError::LongitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, f64::NEG_INFINITY),
        Err(CoordinatesError::LongitudeInvalid)
    );
}

#[test]
fn tehran() {
    assert_eq!(Coordinates::TEHRAN.latitude, 35.6892);
    assert_eq!(Coordinates::TEHRAN.longitude, 51.3890);
}

#[test]
fn display_prints_latitude_first() {
    let littleton = Coordinates::new(39.613319, -105.016647).unwrap();
    let shown = littleton.to_string();
    let (first, second) = shown.split_once(',').unwrap();
    assert_eq!(first.trim().parse::<f64>().unwrap(), 39.613319);
    assert_eq!(second.trim().parse::<f64>().unwrap(), -105.016647);
}

#[test]
fn display_has_no_zero_padding() {
    let sydney = Coordinates::new(-33.8688, 151.2093).unwrap();
    assert_eq!(sydney.to_string(), "-33.868800,151.209300");
}
