use crate::test_support::{DateTestExt as _, TimeTestExt as _, TimeZoneTestExt as _};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
};
// "Sweep tests" in docs/design.md: at several locations and seasons, every
// minute across sunset.

use std::collections::BTreeSet;

use crate::{BadiDate, BadiMoment, Location};

use crate::test_support::{cases, day_at, minutes_around};

/// The date `days` (1 or −1) from the one ending on `day`, among the dates
/// that happen at the location: those ending on a day its clock did not skip (Samoa
/// skipped 30 December 2011).
fn neighbour(location: Location, day: &str, days: i64) -> BadiDate {
    let tz = location.time_zone();
    let mut day = day.parse::<Date>().unwrap() + SignedDuration::from_hours(24 * (days));
    let noon = Time::from_hms_opt(12, 0, 0).unwrap();
    while let crate::LocalMoments::None = tz.resolve_local(&day.and_time(noon)) {
        day += SignedDuration::from_hours(24 * (days));
    }
    BadiDate::try_from(day).unwrap()
}

// 1. Moment to date: the Badí‘ date never goes backward, and changes
// exactly once, at sunset: the day before until the start, then the date,
// then the next from the end. A date that never happens at the location
// begins and ends at the same sunset.
#[test]
fn moment_to_date() {
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(location.clone(), day);
        let before = neighbour(location.clone(), day, -1);
        let after = neighbour(location.clone(), day, 1);
        for moment in minutes_around(start).chain(minutes_around(end)) {
            let got = BadiMoment::at(moment, location.clone()).unwrap().date();
            let expected = if moment < start {
                &before
            } else if moment < end {
                &date
            } else {
                &after
            };
            assert_eq!(&got, expected, "{name} {day}: {moment}");
        }
        let at = |moment| BadiMoment::at(moment, location.clone()).unwrap().date();
        assert_eq!(
            at(start - SignedDuration::from_nanos(1)),
            before,
            "{name} {day}"
        );
        assert_eq!(at(end), after, "{name} {day}: end");
        if start < end {
            assert_eq!(at(start), date, "{name} {day}: start");
            assert_eq!(
                at(end - SignedDuration::from_nanos(1)),
                date,
                "{name} {day}"
            );
        }
    }
}

// 2. Round trip: moment, then date and clock time, then back at the same
// location gives the same moment, alone or as one of two.
#[test]
fn round_trip() {
    for (name, location, day) in cases() {
        let (_, start, end) = day_at(location.clone(), day);
        for moment in minutes_around(start).chain(minutes_around(end)) {
            let badi = BadiMoment::at(moment, location.clone()).unwrap();
            let back = badi.local().and_location(location.clone()).unwrap();
            let found = match &back {
                crate::LocalMoments::One(a) => a == &badi,
                crate::LocalMoments::Two { earlier, later } => earlier == &badi || later == &badi,
                crate::LocalMoments::None => false,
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
        let (date, start, end) = day_at(location.clone(), day);
        let first_clock = start
            .to_zoned_datetime(location.time_zone().clone())
            .time()
            .with()
            .second(0)
            .build()
            .unwrap()
            .with()
            .subsec_nanosecond(0)
            .build()
            .unwrap();
        let first_clock =
            if first_clock < start.to_zoned_datetime(location.time_zone().clone()).time() {
                first_clock + SignedDuration::from_mins(1)
            } else {
                first_clock
            };
        let mut previous: Option<Timestamp> = None;
        let mut returned = BTreeSet::new();
        for minute in 0..24 * 60 {
            let clock: Time = first_clock + SignedDuration::from_mins(minute);
            let moments: Vec<Timestamp> =
                match date.and_time(clock).and_location(location.clone()).unwrap() {
                    crate::LocalMoments::One(a) => vec![a.zoned().timestamp()],
                    crate::LocalMoments::Two { earlier, later } => {
                        vec![earlier.zoned().timestamp(), later.zoned().timestamp()]
                    }
                    crate::LocalMoments::None => vec![],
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
        let civil = start
            .to_zoned_datetime(location.time_zone().clone())
            .datetime();
        let truncated = civil.with().second(0).subsec_nanosecond(0).build().unwrap();
        let mut moment = location.time_zone().to_timestamp(truncated).unwrap();
        while moment < start {
            moment += SignedDuration::from_mins(1);
        }
        while moment < end {
            every_minute.insert(moment);
            moment += SignedDuration::from_mins(1);
        }
        assert_eq!(returned, every_minute, "{name} {day}");
    }
}
