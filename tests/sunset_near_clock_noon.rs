// A clock far from the sun's time: coordinates kept on UTC, as a server
// might, or a traveller's home clock. At Dhaka (90° E) on UTC the sunset
// comes between 11:15 and 12:50 on the clock, so through the year it
// crosses noon on the clock. Every Badí‘ date there still runs from one
// sunset to the next, about a day, and every moment has a date ("When a
// day begins" in docs/design.md: sunset at the coordinates; the clock only
// shows the time).

use badi_date::{BadiDateTime, Location};
use chrono::{TimeDelta, TimeZone, Utc};
use chrono_tz::{America, Tz};

mod common;
use common::location;

fn places() -> Vec<(&'static str, Location)> {
    vec![
        ("Dhaka on UTC", location(23.8103, 90.4125, Tz::UTC)),
        ("Almaty on UTC", location(43.222, 76.8512, Tz::UTC)),
        (
            "London on Chicago time",
            location(51.5074, -0.1278, America::Chicago),
        ),
    ]
}

#[test]
fn every_moment_has_a_date_of_about_a_day() {
    for (name, place) in places() {
        let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        for hour in 0..24 * 365 {
            let moment = first + TimeDelta::hours(hour);
            let badi = BadiDateTime::at(moment, place)
                .unwrap_or_else(|error| panic!("{name} {moment}: {error}"));
            let length = badi.day_length();
            assert!(
                TimeDelta::hours(23) < length && length < TimeDelta::hours(25),
                "{name} {moment}: {} lasts {length}",
                badi.date()
            );
        }
    }
}
