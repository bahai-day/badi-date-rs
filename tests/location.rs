// Rules: "Location and time zone" in docs/design.md.

use badi_date::{BadiDateError, Coordinates, Location};
use chrono_tz::{America::Denver, Asia::Tehran, Tz};

fn littleton() -> Coordinates {
    Coordinates::new(39.613319, -105.016647).unwrap()
}

#[test]
fn known_place() {
    let location = Location::new(littleton(), Denver);
    assert_eq!(location.coordinates(), littleton());
    assert_eq!(location.time_zone(), Denver);
    assert!(!location.is_approximate());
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

fn from_zone(time_zone: Tz) -> Location {
    Location::approximate_from_time_zone(time_zone).unwrap()
}

/// Whether `location` lies within `degrees` of `latitude`, `longitude`.
fn near(location: Location, latitude: f64, longitude: f64, degrees: f64) -> bool {
    let Coordinates {
        latitude: lat,
        longitude: lon,
    } = location.coordinates();
    (lat - latitude).abs() < degrees && (lon - longitude).abs() < degrees
}

// The zone's main city, from IANA's zone.tab (tz 2025b): America/Denver is
// +394421-1045903, that is 39°44′21″ N, 104°59′03″ W. The location is
// approximate, and its clock is the zone passed in.
#[test]
fn from_time_zone() {
    let denver = from_zone(Denver);
    assert!(denver.is_approximate());
    assert_eq!(denver.time_zone(), Denver);
    let latitude = 39.0 + 44.0 / 60.0 + 21.0 / 3600.0;
    let longitude = -(104.0 + 59.0 / 60.0 + 3.0 / 3600.0);
    assert!(near(denver, latitude, longitude, 1e-9), "{denver:?}");
}

// The coordinates are the real cities: within 0.1° of the locations used
// elsewhere in the tests and the design.
#[test]
fn from_time_zone_real_places() {
    use chrono_tz::{Australia::Sydney, Europe::Helsinki};
    let Coordinates {
        latitude,
        longitude,
    } = Coordinates::TEHRAN;
    assert!(near(from_zone(Tehran), latitude, longitude, 0.1));
    assert!(near(from_zone(Sydney), -33.8688, 151.2093, 0.1));
    assert!(near(from_zone(Helsinki), 60.1699, 24.9384, 0.1));
}

// zone.tab lists Oslo, Stockholm and Copenhagen with their own cities;
// zone1970.tab would give them Berlin's.
#[test]
fn from_time_zone_prefers_zone_tab() {
    use chrono_tz::Europe::{Copenhagen, Oslo, Stockholm};
    assert!(near(from_zone(Oslo), 59.9139, 10.7522, 0.1));
    assert!(near(from_zone(Stockholm), 59.3293, 18.0686, 0.1));
    assert!(near(from_zone(Copenhagen), 55.6761, 12.5683, 0.1));
}

// Other names map to their zones (IANA's `backward`): US/Mountain and
// MST7MDT to America/Denver, EST to America/Panama. The clock stays the
// name passed in.
#[test]
fn from_time_zone_other_names() {
    let denver = from_zone(Denver).coordinates();
    let mountain = from_zone(Tz::US__Mountain);
    assert_eq!(mountain.coordinates(), denver);
    assert_eq!(mountain.time_zone(), Tz::US__Mountain);
    assert_eq!(from_zone(Tz::MST7MDT).coordinates(), denver);
    let panama = from_zone(chrono_tz::America::Panama).coordinates();
    assert_eq!(from_zone(Tz::EST).coordinates(), panama);
}

// Exactly the zones the design lists have no location: UTC, GMT and their
// other names, and the 26 fixed offsets Etc/GMT-14 to Etc/GMT+12.
#[test]
fn from_time_zone_no_place() {
    let names = [
        "UTC",
        "UCT",
        "Universal",
        "Zulu",
        "GMT",
        "GMT0",
        "GMT+0",
        "GMT-0",
        "Greenwich",
    ];
    let mut expected: Vec<String> = names
        .iter()
        .flat_map(|name| [name.to_string(), format!("Etc/{name}")])
        .chain((1..=12).map(|hours| format!("Etc/GMT+{hours}")))
        .chain((1..=14).map(|hours| format!("Etc/GMT-{hours}")))
        .collect();
    expected.sort();
    let mut none: Vec<String> = Vec::new();
    for time_zone in chrono_tz::TZ_VARIANTS {
        match Location::approximate_from_time_zone(time_zone) {
            Ok(_) => {}
            Err(BadiDateError::TimeZoneHasNoLocation(tz)) => {
                assert_eq!(tz, time_zone);
                none.push(time_zone.name().to_string());
            }
            Err(error) => panic!("{time_zone}: {error}"),
        }
    }
    none.sort();
    assert_eq!(none, expected);
}

// "Errors": deserializing checks a value the same way as creating it.
#[test]
fn deserializing_checks_coordinates() {
    let location = Location::new(littleton(), Denver);
    let json = serde_json::to_string(&location).unwrap();
    assert_eq!(serde_json::from_str::<Location>(&json).unwrap(), location);
    let bad_latitude = json.replace("39.613319", "91.0");
    assert!(serde_json::from_str::<Location>(&bad_latitude).is_err());
    let bad_longitude = r#"{"latitude":0.0,"longitude":-181.0}"#;
    assert!(serde_json::from_str::<Coordinates>(bad_longitude).is_err());
}
