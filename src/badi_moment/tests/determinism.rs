use crate::test_support::TimeZoneTestExt as _;
use jiff::{SignedDuration, Timestamp};
// The same inputs give the same answers, every time and on every thread,
// including the first use of the shared tables (clock regions, zone
// locations), which eight threads race to load.

use std::thread;

use crate::{BadiDate, BadiMoment, Location};

use crate::test_support::location;

type Answer = (BadiDate, Timestamp, Timestamp, Timestamp);

fn answers() -> Vec<Answer> {
    let places = [
        Location::TEHRAN,
        location(39.613319, -105.016647, jiff::tz::get!("America/Denver")),
        location(64.8378, -147.7164, jiff::tz::get!("America/Anchorage")),
        location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki")),
        Location::approximate_from_time_zone(jiff::tz::get!("Asia/Tokyo")).unwrap(),
    ];
    let first = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 2, 20, 0, 0, 0)
        .unwrap();
    places
        .iter()
        .flat_map(|place| {
            (0..40).map(move |step| {
                let moment = first + SignedDuration::from_mins(1_013 * step);
                let badi = BadiMoment::at(moment, place.clone()).unwrap();
                (
                    badi.date(),
                    badi.start().zoned().timestamp(),
                    badi.end().unwrap().zoned().timestamp(),
                    badi.date()
                        .sunrise(place.clone())
                        .unwrap()
                        .zoned()
                        .timestamp(),
                )
            })
        })
        .collect()
}

#[test]
fn every_thread_and_every_call_agree() {
    let threads: Vec<_> = (0..8).map(|_| thread::spawn(answers)).collect();
    let results: Vec<Vec<Answer>> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let again = answers();
    for result in &results {
        assert_eq!(*result, again);
    }
    assert_eq!(answers(), again);
}
