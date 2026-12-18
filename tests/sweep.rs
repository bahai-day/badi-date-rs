//! "Sweep tests" in docs/design.md: at several places and seasons, every
//! minute across sunset.

use std::collections::BTreeSet;

use badi_date::{BadiDateLike, BadiDateTime, Coordinates, Location, NaiveBadiDate};
use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, Timelike};
use chrono_tz::Tz;

fn place(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Places and the Gregorian days whose Badí‘ dates are swept.
fn cases() -> Vec<(&'static str, Location, &'static str)> {
    use chrono_tz::{America, Asia, Australia, Europe, Pacific};
    let littleton = place(39.613319, -105.016647, America::Denver);
    let sydney = place(-33.8688, 151.2093, Australia::Sydney);
    let ship = place(-55.0, -100.0, chrono_tz::Etc::GMTPlus2);
    let fairbanks = place(64.8378, -147.7164, America::Anchorage);
    let helsinki = place(60.1699, 24.9384, Europe::Helsinki);
    let murmansk = place(68.9585, 33.0827, Europe::Moscow);
    let tromso = place(69.6492, 18.9553, Europe::Oslo);
    vec![
        // Sunsets getting later, and earlier (the design's examples).
        ("Littleton", littleton, "2026-04-28"),
        ("Littleton", littleton, "2026-09-27"),
        // Daylight saving begins (02:00 skipped) and ends (01:00 repeated).
        ("Littleton", littleton, "2026-03-08"),
        ("Littleton", littleton, "2026-11-01"),
        ("Littleton", littleton, "2026-12-21"),
        ("Ṭihrán", Location::TEHRAN, "2026-03-21"),
        // Southern hemisphere, with its daylight-saving changes.
        ("Sydney", sydney, "2026-04-05"),
        ("Sydney", sydney, "2026-10-04"),
        ("Sydney", sydney, "2026-12-21"),
        (
            "Quito",
            place(-0.1807, -78.4678, America::Guayaquil),
            "2026-06-21",
        ),
        // The sun sets after midnight on the clock: a ship keeping UTC−2.
        ("Ship", ship, "2026-12-21"),
        ("Ship", ship, "2026-12-22"),
        // Clock regions: Alaska at 19:00 in summer, 18:00 in winter;
        // Finland the same, but sunset around ‘Alá (2–20 March 2027);
        // Norway at 18:00.
        ("Fairbanks", fairbanks, "2026-06-22"),
        ("Fairbanks", fairbanks, "2026-12-21"),
        ("Helsinki", helsinki, "2026-06-21"),
        ("Helsinki", helsinki, "2027-03-02"),
        ("Helsinki", helsinki, "2027-03-21"),
        ("Tromsø", tromso, "2026-06-21"),
        ("Tromsø", tromso, "2026-03-20"),
        // Outside the regions beyond 60°: 18:00, with and without a sunset.
        ("Murmansk", murmansk, "2026-03-20"),
        ("Murmansk", murmansk, "2026-06-21"),
        // Far from the zone's meridian: solar noon near 15:00 on the clock;
        // and a zone at UTC+14.
        (
            "Kashgar",
            place(39.4704, 75.9898, Asia::Shanghai),
            "2026-06-21",
        ),
        (
            "Kiritimati",
            place(1.8721, -157.4278, Pacific::Kiritimati),
            "2026-03-20",
        ),
    ]
}

/// The Badí‘ date that ends on `day`, and its start and end at `location`.
fn day_at(location: &Location, day: &str) -> (NaiveBadiDate, DateTime<Tz>, DateTime<Tz>) {
    let date = NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let start = date.start(location).unwrap().datetime();
    let end = date.end(location).unwrap().datetime();
    (date, start, end)
}

/// Whole minutes from three hours before `around` to three hours after.
fn minutes_around(around: DateTime<Tz>) -> impl Iterator<Item = DateTime<Tz>> {
    let first = around - TimeDelta::hours(3);
    let first = first
        - TimeDelta::seconds(i64::from(first.second()))
        - TimeDelta::nanoseconds(i64::from(first.nanosecond()));
    (0..=360).map(move |minute| first + TimeDelta::minutes(minute))
}

// 1. Moment to date: the Badí‘ date never goes backward, and changes
// exactly once, at sunset: the day before until the start, then the date,
// then the next from the end.
#[test]
fn moment_to_date() {
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(&location, day);
        let before = date.add_days(-1).unwrap();
        let after = date.add_days(1).unwrap();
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
        assert_eq!(at(start), date, "{name} {day}: start");
        assert_eq!(
            at(start - TimeDelta::nanoseconds(1)),
            before,
            "{name} {day}"
        );
        assert_eq!(at(end), after, "{name} {day}: end");
        assert_eq!(at(end - TimeDelta::nanoseconds(1)), date, "{name} {day}");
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
