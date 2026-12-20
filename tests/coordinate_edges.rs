// The edges of WGS-84 coordinates: the poles, the 180th meridian, the 60th
// parallels to the last floating-point number, negative zero, numbers too
// small to matter, and equal coordinates hashing alike ("Location and time
// zone", "When a day begins" and "Clock times in the far north and south"
// in docs/design.md). Sun times from the US Naval Observatory, rounded to
// the minute: https://aa.usno.navy.mil/api/rstt/oneday

use std::collections::HashSet;

use badi_date::{BadiDateTime, Coordinates, CoordinatesError, Location, NaiveBadiDate, get_sunset};
use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Timelike, Utc};
use chrono_tz::{America, Tz};

mod common;
use common::location;

fn evening() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 20).unwrap()
}

fn at(hour: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, 0, 0).unwrap()
}

/// `moment` is within a minute of the USNO time `h:m` UT on `day`.
fn near_usno(moment: DateTime<Tz>, day: u32, h: u32, m: u32) {
    let usno = Utc.with_ymd_and_hms(2026, 3, day, h, m, 0).unwrap();
    let gap = (moment.with_timezone(&Utc) - usno).abs();
    assert!(gap <= TimeDelta::seconds(60), "{moment} vs USNO {usno}");
}

// ±90° and ±180° are inside the range; the next number out is not.
#[test]
fn the_limits_are_inside() {
    for (latitude, longitude) in [
        (90.0, 180.0),
        (-90.0, -180.0),
        (90.0, -180.0),
        (-90.0, 180.0),
    ] {
        assert!(Coordinates::new(latitude, longitude).is_ok());
    }
    assert_eq!(
        Coordinates::new(90.0_f64.next_up(), 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new((-90.0_f64).next_down(), 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, 180.0_f64.next_up()),
        Err(CoordinatesError::LongitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, (-180.0_f64).next_down()),
        Err(CoordinatesError::LongitudeInvalid)
    );
}

// At both poles, at every longitude, outside every region: the day begins
// at 18:00 and the sunrise is 06:00 on the clock, in polar day and night.
#[test]
fn the_poles() {
    for latitude in [90.0, -90.0] {
        for longitude in [-180.0, -150.0, -100.0, 0.0, 20.0, 180.0] {
            for tz in [Tz::UTC, America::Anchorage] {
                let pole = location(latitude, longitude, tz);
                for day in [(2026, 3, 20), (2026, 6, 21), (2026, 12, 21)] {
                    let day = NaiveDate::from_ymd_opt(day.0, day.1, day.2).unwrap();
                    let start = get_sunset(pole, day).unwrap();
                    assert_eq!(start.naive_local(), day.and_time(at(18)), "{pole:?} {day}");
                    let sunrise = NaiveBadiDate::try_from(day).unwrap().sunrise(pole).unwrap();
                    assert_eq!(
                        sunrise.datetime().naive_local(),
                        day.and_time(at(6)),
                        "{pole:?} {day}"
                    );
                }
            }
        }
    }
}

// Where the equator meets the prime meridian, and on the 180th meridian
// from each side, at the equinox: the USNO times.
#[test]
fn null_island_and_the_date_line() {
    let null_island = location(0.0, 0.0, Tz::UTC);
    near_usno(get_sunset(null_island, evening()).unwrap(), 20, 18, 11);
    let date = NaiveBadiDate::try_from(evening()).unwrap();
    near_usno(date.sunrise(null_island).unwrap().datetime(), 20, 6, 4);
    // On UTC+12 the sunset at 06:11 UT is 18:11 on the clock.
    for longitude in [180.0, -180.0] {
        let line = location(0.0, longitude, Tz::Etc__GMTMinus12);
        near_usno(get_sunset(line, evening()).unwrap(), 20, 6, 11);
    }
}

// Negative zero is zero, and numbers too small to measure are too: the
// same coordinates, hash and sunset.
#[test]
fn negative_zero_and_tiny_numbers() {
    let zero = Coordinates::new(0.0, 0.0).unwrap();
    let others = [
        Coordinates::new(-0.0, -0.0).unwrap(),
        Coordinates::new(f64::MIN_POSITIVE, -f64::MIN_POSITIVE).unwrap(),
        Coordinates::new(5e-324, -5e-324).unwrap(),
        Coordinates::new(-f64::MIN_POSITIVE, f64::MIN_POSITIVE).unwrap(),
        Coordinates::new(0.000_4, -0.000_4).unwrap(),
        Coordinates::new(-0.000_4, 0.000_4).unwrap(),
    ];
    let sunset = get_sunset(Location::new(zero, Tz::UTC), evening()).unwrap();
    for other in others {
        assert_eq!(other, zero);
        let set: HashSet<Coordinates> = [zero, other].into_iter().collect();
        assert_eq!(set.len(), 1, "{other:?}");
        let gap = (get_sunset(Location::new(other, Tz::UTC), evening()).unwrap() - sunset).abs();
        assert!(gap < TimeDelta::milliseconds(100), "{other:?}: {gap}");
    }
    // A thousandth of a degree (about 111 m) apart is another place.
    assert_ne!(Coordinates::new(0.001, 0.0).unwrap(), zero);
    assert_ne!(Coordinates::new(0.0, -0.001).unwrap(), zero);
}

// The 60th parallels belong to the sunset side; the next number beyond
// them, outside the regions, begins the day at 18:00.
#[test]
fn the_60th_parallels_to_the_last_number() {
    for (latitude, beyond) in [(60.0, 60.0_f64.next_up()), (-60.0, (-60.0_f64).next_down())] {
        let on = location(latitude, -45.0, Tz::UTC);
        let off = location(beyond, -45.0, Tz::UTC);
        let start = get_sunset(on, evening()).unwrap();
        assert!(
            start.second() != 0 || start.nanosecond() != 0,
            "{latitude}: {start}"
        );
        assert_eq!(
            get_sunset(off, evening()).unwrap().naive_local(),
            evening().and_time(at(18)),
            "{beyond}"
        );
    }
}

// The same moment at two places is equal (`BadiDateTime` docs), so it
// hashes alike too.
#[test]
fn the_same_moment_at_two_places_hashes_alike() {
    // After sunset in Ṭihrán (Naw-Rúz 183), before it on Null Island.
    let moment = Utc.with_ymd_and_hms(2026, 3, 20, 16, 0, 0).unwrap();
    let tehran = BadiDateTime::at(moment, Location::TEHRAN).unwrap();
    let null_island = BadiDateTime::at(moment, location(0.0, 0.0, Tz::UTC)).unwrap();
    assert_eq!(tehran, null_island);
    assert_ne!(tehran.date(), null_island.date());
    let set: HashSet<BadiDateTime> = [tehran.clone(), null_island].into_iter().collect();
    assert_eq!(set.len(), 1);
    let later = tehran
        .checked_add_signed(TimeDelta::nanoseconds(1))
        .unwrap();
    let set: HashSet<BadiDateTime> = [tehran, later].into_iter().collect();
    assert_eq!(set.len(), 2);
}
