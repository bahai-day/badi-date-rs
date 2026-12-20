// The same inputs give the same answers, every time and on every thread,
// including the first use of the shared tables (clock regions, zone
// locations), which eight threads race to load.

use std::thread;

use badi_date::{BadiDateTime, Location, NaiveBadiDate};
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{America, Europe};

mod common;
use common::location;

type Answer = (
    NaiveBadiDate,
    DateTime<chrono_tz::Tz>,
    DateTime<chrono_tz::Tz>,
    DateTime<chrono_tz::Tz>,
);

fn answers() -> Vec<Answer> {
    let places = [
        Location::TEHRAN,
        location(39.613319, -105.016647, America::Denver),
        location(64.8378, -147.7164, America::Anchorage),
        location(60.1699, 24.9384, Europe::Helsinki),
        Location::approximate_from_time_zone(chrono_tz::Asia::Tokyo).unwrap(),
    ];
    let first = Utc.with_ymd_and_hms(2026, 2, 20, 0, 0, 0).unwrap();
    places
        .iter()
        .flat_map(|place| {
            (0..40).map(move |step| {
                let moment = first + TimeDelta::minutes(1_013 * step);
                let badi = BadiDateTime::at(moment, *place).unwrap();
                (
                    badi.date(),
                    badi.start().unwrap().datetime(),
                    badi.end().unwrap().datetime(),
                    badi.date().sunrise(*place).unwrap().datetime(),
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
