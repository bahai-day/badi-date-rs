use crate::test_support::TimeZoneTestExt as _;
use jiff::SignedDuration;
// A clock far from the sun's time: coordinates kept on UTC, as a server
// might, or a traveller's home clock. At Dhaka (90° E) on UTC the sunset
// comes between 11:15 and 12:50 on the clock, so through the year it
// crosses noon on the clock. Every Badí‘ date there still runs from one
// sunset to the next, about a day, and every moment has a date ("When a
// day begins" in docs/design.md: sunset at the coordinates; the clock only
// shows the time).

use crate::{BadiMoment, Location};

use crate::test_support::location;

fn places() -> Vec<(&'static str, Location)> {
    vec![
        (
            "Dhaka on UTC",
            location(23.8103, 90.4125, jiff::tz::TimeZone::UTC),
        ),
        (
            "Almaty on UTC",
            location(43.222, 76.8512, jiff::tz::TimeZone::UTC),
        ),
        (
            "London on Chicago time",
            location(51.5074, -0.1278, jiff::tz::get!("America/Chicago")),
        ),
    ]
}

#[test]
fn every_moment_has_a_date_of_about_a_day() {
    for (name, place) in places() {
        let first = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 1, 1, 0, 0, 0)
            .unwrap();
        for hour in 0..24 * 365 {
            let moment = first + SignedDuration::from_hours(hour);
            let badi = BadiMoment::at(moment, place.clone())
                .unwrap_or_else(|error| panic!("{name} {moment}: {error}"));
            let length = badi.day_length();
            assert!(
                SignedDuration::from_hours(23) < length && length < SignedDuration::from_hours(25),
                "{name} {moment}: {} lasts {length}",
                badi.date()
            );
        }
    }
}
