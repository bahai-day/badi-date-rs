//! "Sweep tests" in docs/design.md: at several places and seasons, every
//! minute across sunset.

use std::collections::BTreeSet;

use badi_date::{BadiDateTime, Location, NaiveBadiDate};
use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Timelike};
use chrono_tz::Tz;

mod common;
use common::{cases, day_at, minutes_around};

/// The date `days` (1 or −1) from the one ending on `day`, among the dates
/// that happen at the place: those ending on a day its clock shows (Samoa
/// skipped 30 December 2011).
fn neighbour(location: &Location, day: &str, days: i64) -> NaiveBadiDate {
    let tz = location.time_zone();
    let mut day = day.parse::<NaiveDate>().unwrap() + TimeDelta::days(days);
    let noon = NaiveTime::from_hms_opt(12, 0, 0).unwrap();
    while let MappedLocalTime::None = tz.from_local_datetime(&day.and_time(noon)) {
        day += TimeDelta::days(days);
    }
    NaiveBadiDate::try_from(day).unwrap()
}

// 1. Moment to date: the Badí‘ date never goes backward, and changes
// exactly once, at sunset: the day before until the start, then the date,
// then the next from the end. A date that never happens at the place
// begins and ends at the same sunset.
#[test]
fn moment_to_date() {
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(&location, day);
        let before = neighbour(&location, day, -1);
        let after = neighbour(&location, day, 1);
        for moment in minutes_around(start).chain(minutes_around(end)) {
            let got = BadiDateTime::from_datetime(&moment, &location)
                .unwrap()
                .date();
            let expected = if moment < start {
                &before
            } else if moment < end {
                &date
            } else {
                &after
            };
            assert_eq!(&got, expected, "{name} {day}: {moment}");
        }
        let at = |moment| {
            BadiDateTime::from_datetime(&moment, &location)
                .unwrap()
                .date()
        };
        assert_eq!(
            at(start - TimeDelta::nanoseconds(1)),
            before,
            "{name} {day}"
        );
        assert_eq!(at(end), after, "{name} {day}: end");
        if start < end {
            assert_eq!(at(start), date, "{name} {day}: start");
            assert_eq!(at(end - TimeDelta::nanoseconds(1)), date, "{name} {day}");
        }
    }
}

// 2. Round trip: moment, then date and clock time, then back at the same
// place gives the same moment, alone or as one of two.
#[test]
fn round_trip() {
    for (name, location, day) in cases() {
        let (_, start, end) = day_at(&location, day);
        for moment in minutes_around(start).chain(minutes_around(end)) {
            let badi = BadiDateTime::from_datetime(&moment, &location).unwrap();
            let back = badi.naive().and_location(&location).unwrap();
            let found = match &back {
                MappedLocalTime::Single(a) => a == &badi,
                MappedLocalTime::Ambiguous(a, b) => a == &badi || b == &badi,
                MappedLocalTime::None => false,
            };
            assert!(found, "{name} {day}: {moment} came back as {back:?}");
        }
    }
}

// 3. Through one Badí‘ day in Badí‘ order, every clock time from the one at
// its start, around to the one before: every moment returned lies inside the
// day, the earliest moments only move forward, and together they are every
// whole minute of the day.
#[test]
fn through_one_day() {
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(&location, day);
        let first_clock = start
            .time()
            .with_second(0)
            .unwrap()
            .with_nanosecond(0)
            .unwrap();
        let first_clock = if first_clock < start.time() {
            first_clock + TimeDelta::minutes(1)
        } else {
            first_clock
        };
        let mut previous: Option<DateTime<Tz>> = None;
        let mut returned = BTreeSet::new();
        for minute in 0..24 * 60 {
            let clock: NaiveTime = first_clock + TimeDelta::minutes(minute);
            let moments: Vec<DateTime<Tz>> = match date.and_time(clock).and_location(&location) {
                Ok(MappedLocalTime::Single(a)) => vec![a.datetime()],
                Ok(MappedLocalTime::Ambiguous(a, b)) => vec![a.datetime(), b.datetime()],
                Ok(MappedLocalTime::None) => vec![],
                Err(error) => panic!("{name} {day} {clock}: {error}"),
            };
            for moment in &moments {
                assert!(
                    start <= *moment && *moment < end,
                    "{name} {day} {clock}: {moment}"
                );
            }
            if let Some(&earliest) = moments.first() {
                if let Some(previous) = previous {
                    assert!(previous < earliest, "{name} {day} {clock}: {earliest}");
                }
                previous = Some(earliest);
            }
            returned.extend(moments);
        }
        let mut every_minute = BTreeSet::new();
        let mut moment = start + TimeDelta::nanoseconds(1);
        moment = moment
            - TimeDelta::seconds(i64::from(moment.second()))
            - TimeDelta::nanoseconds(i64::from(moment.nanosecond()))
            + TimeDelta::minutes(1);
        if start.second() == 0 && start.nanosecond() == 0 {
            moment = start;
        }
        while moment < end {
            every_minute.insert(moment);
            moment += TimeDelta::minutes(1);
        }
        assert_eq!(returned, every_minute, "{name} {day}");
    }
}
