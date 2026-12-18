//! "Sweep tests" in docs/design.md, for the moves of `BadiDateLike`: from
//! every minute around sunset, at the places and seasons of the sunset
//! sweep. Each answer is checked against another route than the code under
//! test: the date from chrono's Gregorian day count, and the moment from
//! trying the clock time on each nearby Gregorian day and keeping the
//! moments whose Badí‘ date, from `BadiDateTime::from_datetime`, is the one
//! moved to.

use badi_date::{BadiDateError, BadiDateLike, BadiDateTime, Location, NaiveBadiDate};
use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::Tz;

mod common;
use common::{cases, day_at, minutes_around};

/// The Badí‘ date `days` days after `date`, through the Gregorian calendar.
fn days_later(date: &NaiveBadiDate, days: i32) -> NaiveBadiDate {
    let gregorian = NaiveDate::from(date.clone()) + TimeDelta::days(i64::from(days));
    NaiveBadiDate::try_from(gregorian).unwrap()
}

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
        .filter(|moment| BadiDateTime::from_datetime(moment, location).unwrap().date() == *date)
        .collect()
}

/// Forward and back: a day, across a Feast, Ayyám-i-Há, Naw-Rúz, and one
/// and two years, through Gregorian leap and common years.
const DAYS: [i32; 16] = [
    -731, -366, -365, -19, -7, -2, -1, 0, 1, 2, 7, 19, 365, 366, 731, 1461,
];

#[test]
fn add_days_from_around_sunset() {
    let (mut once, mut twice, mut never) = (0, 0, 0);
    for (name, location, day) in cases() {
        let (_, start, end) = day_at(&location, day);
        for moment in minutes_around(start).chain(minutes_around(end)) {
            let from = BadiDateTime::from_datetime(&moment, &location).unwrap();
            let time = from.time();
            for days in DAYS {
                let date = days_later(&from.date(), days);
                let context = format!("{name} {day}: {moment} + {days} days");

                let naive = from.naive().add_days(days).unwrap();
                assert_eq!(naive.date(), date, "{context}");
                assert_eq!(naive.time(), time, "{context}");

                let expected = moments_on(&date, time, &location);
                match (expected.as_slice(), from.add_days(days)) {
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
    // The sweep reaches all three outcomes.
    assert!(once > 0 && twice > 0 && never > 0, "{once} {twice} {never}");
    println!("once {once}, twice {twice}, never {never}");
}
