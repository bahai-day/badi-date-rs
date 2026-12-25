use crate::test_support::TimeZoneTestExt as _;
use jiff::SignedDuration;
// A clock shows the time; it does not move the sun. At the same
// coordinates, the sunsets that begin and end the Badí‘ date in progress
// are the same moments, to the nanosecond, on the place's own clock as on
// UTC, through every daylight-saving change, odd offset and zone change of
// a year ("When a day begins" in docs/design.md). Only the dates' names may
// differ, where the two clocks are on different sides of the date line.

use crate::{BadiDateLike, BadiMoment, Location};

use crate::test_support::location;

/// Places closer to the equator than 60°, where the day begins at sunset,
/// with the year to check: clock changes at 02:00, at midnight, of half an
/// hour, for Ramadan, a zone moving, and offsets of 3:30, 5:45, 12:45, 14.
fn places() -> Vec<(&'static str, Location, i32)> {
    vec![
        (
            "New York",
            location(40.7128, -74.006, jiff::tz::get!("America/New_York")),
            2026,
        ),
        (
            "Los Angeles",
            location(34.0522, -118.2437, jiff::tz::get!("America/Los_Angeles")),
            2026,
        ),
        (
            "Chicago",
            location(41.8781, -87.6298, jiff::tz::get!("America/Chicago")),
            2026,
        ),
        (
            "Denver",
            location(39.7392, -104.9903, jiff::tz::get!("America/Denver")),
            2026,
        ),
        (
            "Phoenix",
            location(33.4484, -112.074, jiff::tz::get!("America/Phoenix")),
            2026,
        ),
        (
            "Tuba City",
            location(36.135, -111.2399, jiff::tz::get!("America/Denver")),
            2026,
        ),
        (
            "Honolulu",
            location(21.3069, -157.8583, jiff::tz::get!("Pacific/Honolulu")),
            2026,
        ),
        (
            "St. John's",
            location(47.5615, -52.7126, jiff::tz::get!("America/St_Johns")),
            2026,
        ),
        (
            "Havana",
            location(23.1136, -82.3666, jiff::tz::get!("America/Havana")),
            2026,
        ),
        (
            "Santiago",
            location(-33.4489, -70.6693, jiff::tz::get!("America/Santiago")),
            2026,
        ),
        (
            "Casablanca",
            location(33.5731, -7.5898, jiff::tz::get!("Africa/Casablanca")),
            2027,
        ),
        (
            "Cairo",
            location(30.0444, 31.2357, jiff::tz::get!("Africa/Cairo")),
            2026,
        ),
        (
            "Beirut",
            location(33.8938, 35.5018, jiff::tz::get!("Asia/Beirut")),
            2026,
        ),
        ("Ṭihrán", Location::TEHRAN, 2016),
        (
            "Almaty",
            location(43.222, 76.8512, jiff::tz::get!("Asia/Almaty")),
            2024,
        ),
        (
            "Kathmandu",
            location(27.7172, 85.324, jiff::tz::get!("Asia/Kathmandu")),
            2026,
        ),
        (
            "Sydney",
            location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney")),
            2026,
        ),
        (
            "Lord Howe",
            location(-31.5553, 159.0821, jiff::tz::get!("Australia/Lord_Howe")),
            2026,
        ),
        (
            "Chatham",
            location(-43.9535, -176.5597, jiff::tz::get!("Pacific/Chatham")),
            2026,
        ),
        (
            "Apia",
            location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia")),
            2026,
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati")),
            2026,
        ),
    ]
}

#[test]
fn the_same_sunsets_on_any_clock() {
    for (name, place, year) in places() {
        let on_utc = Location::new(place.coordinates(), jiff::tz::TimeZone::UTC);
        let first = jiff::tz::TimeZone::UTC
            .at_ymd_hms(year, 1, 1, 0, 0, 0)
            .unwrap();
        // Every 7 hours 7 minutes, so the moments drift through the day.
        for step in 0..1_230 {
            let moment = first + SignedDuration::from_mins(427 * step);
            let local = BadiMoment::at(moment, place.clone()).unwrap();
            let utc = BadiMoment::at(moment, on_utc.clone()).unwrap();
            let context = format!("{name} {moment}");
            // The same moments, to the nanosecond.
            assert_eq!(local.start(), utc.start(), "{context}");
            assert_eq!(local.end().unwrap(), utc.end().unwrap(), "{context}");
            assert!(local.start().zoned().timestamp() <= moment, "{context}");
            assert!(
                moment < local.end().unwrap().zoned().timestamp(),
                "{context}"
            );
            // The same date, or a day apart where the two clocks are on
            // different sides of the date line.
            let days = [
                utc.date().previous_day().unwrap(),
                utc.date(),
                utc.date().next_day().unwrap(),
            ];
            assert!(
                days.contains(&local.date()),
                "{context}: {} and {}",
                local.date(),
                utc.date()
            );
        }
    }
}

// The 180th meridian with a clock on each side of the date line: the same
// sunsets, and the date on the UTC+12 side one day ahead.
#[test]
fn the_date_line_names_the_same_sunset_twice() {
    let east = location(0.0, 180.0, jiff::tz::get!("Etc/GMT-12"));
    let west = location(0.0, -180.0, jiff::tz::get!("Etc/GMT+12"));
    let first = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 1, 1, 0, 0, 0)
        .unwrap();
    for step in 0..400 {
        let moment = first + SignedDuration::from_mins(1_301 * step);
        let ahead = BadiMoment::at(moment, east.clone()).unwrap();
        let behind = BadiMoment::at(moment, west.clone()).unwrap();
        assert_eq!(ahead.start(), behind.start(), "{moment}");
        assert_eq!(ahead.date(), behind.date().next_day().unwrap(), "{moment}");
    }
}
