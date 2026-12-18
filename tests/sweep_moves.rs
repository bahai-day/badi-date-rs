//! Moves of a `BadiDateTime` ("Arithmetic" in docs/design.md), at the
//! places and seasons of the sunset sweep.
//!
//! Whether a move lands on one moment, two or none depends only on the date
//! moved to and the clock time, so each case moves onto that date by one
//! day, forward and back, at the clock times where the answer can change:
//! just before and exactly at the sunset that begins the date and the one
//! that ends it, and on a daylight-saving change, in the skipped or repeated
//! hour. How far a move goes is tested on `NaiveBadiDate`
//! (`tests/date_arithmetic.rs`).
//!
//! The expected moments come from another route than the code under test:
//! the clock time on each nearby Gregorian day, kept when
//! `BadiDateTime::from_datetime` puts it on the date.

use badi_date::{BadiDateError, BadiDateLike, BadiDateTime, Location, NaiveBadiDate};
use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, Offset, TimeDelta, TimeZone};
use chrono_tz::Tz;

mod common;
use common::{cases, day_at};

/// Every moment at `location` when its clock shows `time` and its Badí‘
/// date is `date`.
fn moments_on(date: &NaiveBadiDate, time: NaiveTime, location: &Location) -> Vec<DateTime<Tz>> {
    let ends_on = NaiveDate::from(date.clone());
    let tz = location.time_zone();
    (-2..=2)
        .map(|offset| ends_on + TimeDelta::days(offset))
        .flat_map(|day| match tz.from_local_datetime(&day.and_time(time)) {
            MappedLocalTime::Single(a) => vec![a],
            MappedLocalTime::Ambiguous(a, b) => vec![a, b],
            MappedLocalTime::None => vec![],
        })
        .filter(|moment| {
            BadiDateTime::from_datetime(moment, location)
                .unwrap()
                .date()
                == *date
        })
        .collect()
}

/// The clock times where the answer can change on `date`.
fn edge_times(location: &Location, start: DateTime<Tz>, end: DateTime<Tz>) -> Vec<NaiveTime> {
    let mut times = Vec::new();
    for sunset in [start, end] {
        times.push(sunset.time());
        times.push((sunset - TimeDelta::nanoseconds(1)).time());
    }
    // A clock change between the two sunsets: the last clock time before
    // it, the first after it, and the middle of the hour (or half hour, or
    // two) the clocks skip or repeat.
    let tz = location.time_zone();
    let offset = |moment: DateTime<Tz>| tz.offset_from_utc_datetime(&moment.naive_utc()).fix();
    if offset(start) != offset(end) {
        let (mut before, mut after) = (start, end);
        while after - before > TimeDelta::nanoseconds(1) {
            let middle = before + (after - before) / 2;
            if offset(middle) == offset(start) {
                before = middle;
            } else {
                after = middle;
            }
        }
        let (old, new) = (before.time(), after.time());
        let middle = if old < new {
            old + (new - old) / 2
        } else {
            new + (old - new) / 2
        };
        times.extend([old, new, middle]);
    }
    times
}

#[test]
fn moves_onto_a_date_near_its_edges() {
    let (mut once, mut twice, mut never) = (0, 0, 0);
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(&location, day);
        let before = date.previous_day().unwrap();
        let after = date.next_day().unwrap();
        for time in edge_times(&location, start, end) {
            let expected = moments_on(&date, time, &location);
            let moves = moments_on(&before, time, &location)
                .into_iter()
                .map(|moment| ("forward", moment, 1))
                .chain(
                    moments_on(&after, time, &location)
                        .into_iter()
                        .map(|moment| ("back", moment, -1)),
                );
            for (direction, moment, days) in moves {
                let from = BadiDateTime::from_datetime(&moment, &location).unwrap();
                let context = format!("{name} {day}: {time} {direction} from {moment}");
                let moved = if days > 0 {
                    from.next_day()
                } else {
                    from.previous_day()
                };
                match (expected.as_slice(), moved) {
                    ([only], Ok(moved)) => {
                        assert_eq!(moved.datetime(), *only, "{context}");
                        assert_eq!(moved.date(), date, "{context}");
                        assert_eq!(moved.time(), time, "{context}");
                        assert_eq!(moved.location(), &location, "{context}");
                        once += 1;
                    }
                    (
                        [] | [_, _],
                        Err(BadiDateError::ClockTimeNotSingle {
                            date: error_date,
                            time: error_time,
                        }),
                    ) => {
                        assert_eq!(error_date, date, "{context}");
                        assert_eq!(error_time, time, "{context}");
                        if expected.is_empty() {
                            never += 1;
                        } else {
                            twice += 1;
                        }
                    }
                    (expected, got) => panic!("{context}: expected {expected:?}, got {got:?}"),
                }
            }
        }
    }
    // The edges reach all three outcomes.
    assert!(once > 0 && twice > 0 && never > 0, "{once} {twice} {never}");
}
