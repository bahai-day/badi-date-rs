// Rules: "Place and time zone" in docs/design.md.

use badi_date::{Coordinates, Location};
use chrono_tz::{America::Denver, Asia::Tehran};

fn littleton() -> Coordinates {
    Coordinates::new(39.613319, -105.016647).unwrap()
}

#[test]
fn known_place() {
    let place = Location::new(littleton(), Denver);
    assert_eq!(place.coordinates(), littleton());
    assert_eq!(place.time_zone(), Denver);
    assert!(!place.is_approximate());
}

#[test]
fn approximate_place() {
    assert!(Location::new_approximate(littleton(), Denver).is_approximate());
    let marked = Location::new(littleton(), Denver).approximate();
    assert!(marked.is_approximate());
    assert_eq!(marked.coordinates(), littleton());
    assert_eq!(marked.time_zone(), Denver);
}

#[test]
fn tehran() {
    assert_eq!(Location::TEHRAN.coordinates(), Coordinates::TEHRAN);
    assert_eq!(Location::TEHRAN.time_zone(), Tehran);
    assert!(!Location::TEHRAN.is_approximate());
}

// "Errors": deserializing checks a value the same way as creating it.
#[test]
fn deserializing_checks_coordinates() {
    let place = Location::new(littleton(), Denver);
    let json = serde_json::to_string(&place).unwrap();
    assert_eq!(serde_json::from_str::<Location>(&json).unwrap(), place);
    let bad_latitude = json.replace("39.613319", "91.0");
    assert!(serde_json::from_str::<Location>(&bad_latitude).is_err());
    let bad_longitude = r#"{"latitude":0.0,"longitude":-181.0}"#;
    assert!(serde_json::from_str::<Coordinates>(bad_longitude).is_err());
}
