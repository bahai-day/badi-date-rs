// A clock shows the time; it does not move the sun. At the same
// coordinates, the sunsets that begin and end the Badí‘ date in progress
// are the same moments on the place's own clock as on a fixed clock of the
// nearest whole hour, through every daylight-saving change, odd offset and
// zone change of a year ("When a day begins" in docs/design.md). Only the
// dates' names may differ, where the two clocks are on different sides of
// the date line. (A clock far from the sun's time: sunset_near_clock_noon.rs.)

use badi_date::{BadiDateLike, BadiDateTime, Location};
use chrono::{TimeDelta, TimeZone, Utc};
use chrono_tz::{Africa, America, Asia, Australia, Pacific, Tz};

mod common;
use common::location;

/// Places closer to the equator than 60°, where the day begins at sunset,
/// with the year to check: clock changes at 02:00, at midnight, of half an
/// hour, for Ramadan, a zone moving, and offsets of 3:30, 5:45, 12:45, 14.
fn places() -> Vec<(&'static str, Location, i32)> {
    vec![
        (
            "New York",
            location(40.7128, -74.006, America::New_York),
            2026,
        ),
        (
            "Los Angeles",
            location(34.0522, -118.2437, America::Los_Angeles),
            2026,
        ),
        (
            "Chicago",
            location(41.8781, -87.6298, America::Chicago),
            2026,
        ),
        (
            "Denver",
            location(39.7392, -104.9903, America::Denver),
            2026,
        ),
        (
            "Phoenix",
            location(33.4484, -112.074, America::Phoenix),
            2026,
        ),
        (
            "Tuba City",
            location(36.135, -111.2399, America::Denver),
            2026,
        ),
        (
            "Honolulu",
            location(21.3069, -157.8583, Pacific::Honolulu),
            2026,
        ),
        (
            "St. John's",
            location(47.5615, -52.7126, America::St_Johns),
            2026,
        ),
        ("Havana", location(23.1136, -82.3666, America::Havana), 2026),
        (
            "Santiago",
            location(-33.4489, -70.6693, America::Santiago),
            2026,
        ),
        (
            "Casablanca",
            location(33.5731, -7.5898, Africa::Casablanca),
            2027,
        ),
        ("Cairo", location(30.0444, 31.2357, Africa::Cairo), 2026),
        ("Beirut", location(33.8938, 35.5018, Asia::Beirut), 2026),
        ("Ṭihrán", Location::TEHRAN, 2016),
        ("Almaty", location(43.222, 76.8512, Asia::Almaty), 2024),
        (
            "Kathmandu",
            location(27.7172, 85.324, Asia::Kathmandu),
            2026,
        ),
        (
            "Sydney",
            location(-33.8688, 151.2093, Australia::Sydney),
            2026,
        ),
        (
            "Lord Howe",
            location(-31.5553, 159.0821, Australia::Lord_Howe),
            2026,
        ),
        (
            "Chatham",
            location(-43.9535, -176.5597, Pacific::Chatham),
            2026,
        ),
        ("Apia", location(-13.8333, -171.7667, Pacific::Apia), 2026),
        (
            "Kiritimati",
            location(1.8721, -157.4278, Pacific::Kiritimati),
            2026,
        ),
    ]
}

#[test]
fn the_same_sunsets_on_any_clock() {
    let mut worst = TimeDelta::zero();
    for (name, place, year) in places() {
        // Etc/GMT zones count hours west as positive.
        let hours = -(place.coordinates().longitude / 15.0).round() as i32;
        let fixed: Tz = format!("Etc/GMT{hours:+}").parse().unwrap();
        let on_fixed = Location::new(place.coordinates(), fixed);
        let first = Utc.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
        // Every 7 hours 7 minutes, so the moments drift through the day.
        for step in 0..1_230 {
            let moment = first + TimeDelta::minutes(427 * step);
            let local = BadiDateTime::at(moment, place).unwrap();
            let fixed_time = BadiDateTime::at(moment, on_fixed).unwrap();
            let context = format!("{name} {moment}");
            let gap = |a: BadiDateTime, b: BadiDateTime| (a.datetime() - b.datetime()).abs();
            let start_gap = gap(local.start().unwrap(), fixed_time.start().unwrap());
            let end_gap = gap(local.end().unwrap(), fixed_time.end().unwrap());
            worst = worst.max(start_gap).max(end_gap);
            // The search settles to 0.01 s (`sunset_near` in
            // src/badi_date/util.rs).
            let precision = TimeDelta::milliseconds(10);
            assert!(start_gap < precision, "{context}: {start_gap}");
            assert!(end_gap < precision, "{context}: {end_gap}");
            assert!(local.start().unwrap().datetime() <= moment, "{context}");
            assert!(moment < local.end().unwrap().datetime(), "{context}");
            // The same date, or the next one where the clock is a day ahead
            // across the date line.
            let days = (local.date() == fixed_time.date())
                || (local.date() == fixed_time.date().next_day().unwrap());
            assert!(
                days,
                "{context}: {} and {}",
                local.date(),
                fixed_time.date()
            );
        }
    }
    println!("largest gap: {worst}");
}

// The 180th meridian with a clock on each side of the date line: the same
// sunsets, and the date on the UTC+12 side one day ahead.
#[test]
fn the_date_line_names_the_same_sunset_twice() {
    let east = location(0.0, 180.0, Tz::Etc__GMTMinus12);
    let west = location(0.0, -180.0, Tz::Etc__GMTPlus12);
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    for step in 0..400 {
        let moment = first + TimeDelta::minutes(1_301 * step);
        let ahead = BadiDateTime::at(moment, east).unwrap();
        let behind = BadiDateTime::at(moment, west).unwrap();
        assert_eq!(ahead.start().unwrap(), behind.start().unwrap(), "{moment}");
        assert_eq!(ahead.date(), behind.date().next_day().unwrap(), "{moment}");
    }
}
