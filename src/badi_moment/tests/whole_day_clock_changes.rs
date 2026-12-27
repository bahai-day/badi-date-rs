use std::assert_matches;

use crate::test_support::{TimeTestExt as _, TimeZoneTestExt as _};
use jiff::{
    SignedDuration, Timestamp, ToSpan,
    civil::{Date, Time},
};
// Days a location's clock skipped or repeated.
//
// Samoa moved across the International Date Line at midnight on Thursday
// 29 December 2011 (International Date Line Act 2011, quoted in the time
// zone database, `australasia`): its clocks went from Thursday to Saturday,
// and Friday 30 December never happened there. So the Badí‘ date that would
// end on it, 19 Masá’il 168, never happens there either, and 1 S͟haraf 168
// runs from Thursday's sunset to Saturday's, one whole day.
//
// Alaska went the other way in 1867: America/Anchorage's clocks went from 14:31:37
// on 19 October back to 14:31:37 on 18 October (time zone database,
// `northamerica`, America/Anchorage), so that day happened twice. Beyond
// 60° the day begins at 18:00,
// so the date that ends on 19 October runs from the first 18:00 on
// 18 October to 18:00 on 19 October: two whole days, as the clock repeated
// one.

use crate::{BadiDate, BadiDateLike, BadiMoment, BadiMonth, Coordinates, Location};

use crate::test_support::{assert_moved, location};

fn apia() -> Location {
    Location::new(
        Coordinates::new(-13.8333, -171.7667).unwrap(),
        jiff::tz::get!("Pacific/Apia"),
    )
}

fn masail_19() -> BadiDate {
    BadiDate::new(168, BadiMonth::Masail, 19).unwrap()
}

fn sharaf_1() -> BadiDate {
    BadiDate::new(168, BadiMonth::Sharaf, 1).unwrap()
}

fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> Timestamp {
    jiff::tz::get!("Pacific/Apia")
        .at_ymd_hms(y, mo, d, h, mi, 0)
        .unwrap()
}

#[test]
fn the_skipped_date_never_happens() {
    let date = masail_19();
    let start = date.start(&apia());
    assert_eq!(start, date.end(&apia()).unwrap());
    assert_eq!(start.sunrise(), sharaf_1().sunrise(&apia()));
    assert_eq!(
        start.standard_midnight(),
        sharaf_1().standard_midnight(&apia())
    );
    for hour in [0, 6, 12, 18, 21] {
        let time = Time::hms(hour, 0, 0);
        let moments = date.and_time(time).and_location(&apia()).unwrap();
        assert_matches!(moments, crate::LocalMoments::None, "{time}: {moments:?}");
    }
}

#[test]
fn the_next_date_runs_from_thursdays_sunset_to_saturdays() {
    let date = sharaf_1();
    let start = date.start(&apia()).zoned().timestamp();
    let end = date.end(&apia()).unwrap().zoned().timestamp();
    assert_eq!(
        start
            .to_zoned_datetime(apia().time_zone().clone())
            .date()
            .to_string(),
        "2011-12-29"
    );
    assert_eq!(
        end.to_zoned_datetime(apia().time_zone().clone())
            .date()
            .to_string(),
        "2011-12-31"
    );
    let length = end - start;
    assert!(
        (length - SignedDuration::from_hours(24)).abs() < SignedDuration::from_mins(2),
        "{length}"
    );
    // The date before ends at Thursday's sunset, where this one begins.
    let masail_18 = BadiDate::new(168, BadiMonth::Masail, 18).unwrap();
    assert_eq!(masail_18.end(&apia()).unwrap().zoned().timestamp(), start);
}

#[test]
fn moments_after_thursdays_sunset_are_on_the_next_date() {
    for moment in [
        local(2011, 12, 29, 21, 0),
        local(2011, 12, 31, 0, 0),
        local(2011, 12, 31, 8, 0),
        local(2011, 12, 31, 15, 0),
    ] {
        let badi = BadiMoment::at(moment, &apia()).unwrap();
        assert_eq!(badi.date(), sharaf_1(), "{moment}");
    }
}

#[test]
fn a_move_onto_the_skipped_date_lands_on_the_next() {
    let noon_thursday = BadiMoment::at(local(2011, 12, 29, 12, 0), &apia()).unwrap();
    assert_eq!(noon_thursday.date().next_day().unwrap(), masail_19());
    // 1 S͟haraf is one whole day long, so noon lands near noon.
    for days in [1, 2] {
        let next = noon_thursday.checked_add(days.days());
        assert_moved("1 S͟haraf", &noon_thursday, next, &sharaf_1());
    }
    // Back from 1 S͟haraf, the skipped date gives 1 S͟haraf again, as Jiff's
    // `yesterday` gives Saturday again.
    let saturday = BadiMoment::at(local(2011, 12, 31, 12, 0), &apia()).unwrap();
    assert_eq!(saturday.previous_day().unwrap().date(), sharaf_1());
    assert_eq!(
        saturday.zoned().yesterday().unwrap().date(),
        saturday.zoned().date()
    );
}

fn anchorage() -> Location {
    Location::new(
        Coordinates::new(61.2181, -149.9003).unwrap(),
        jiff::tz::get!("America/Anchorage"),
    )
}

/// 18:00 on `day` at jiff::tz::get!("America/Anchorage")'s clock offset before the change
/// (+14:00:24) or after it (−9:59:36).
fn anchorage_six(day: &str, before_change: bool) -> Timestamp {
    let offset = if before_change {
        jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(14 * 3600 + 24).unwrap())
    } else {
        jiff::tz::TimeZone::fixed(
            jiff::tz::Offset::from_seconds(-(9 * 3600 + 59 * 60 + 36)).unwrap(),
        )
    };
    let day: Date = day.parse().unwrap();
    offset.only(day.at(18, 0, 0, 0))
}

// A day onto the two-day date, and off it, keeps the share: the middle of
// a one-day date lands a whole day into the two-day one, and back.
#[test]
fn moves_onto_and_off_a_date_of_two_days() {
    let ends_on = |day: &str| BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap();
    let middle = anchorage_six("1867-10-17", true) + SignedDuration::from_hours(12);
    let from = BadiMoment::at(middle, &anchorage()).unwrap();
    assert_eq!(from.date(), ends_on("1867-10-18"));
    let onto = from.next_day();
    assert_moved("onto", &from, onto.clone(), &ends_on("1867-10-19"));
    let onto = onto.unwrap();
    assert_eq!(
        onto.zoned().timestamp(),
        anchorage_six("1867-10-18", true) + SignedDuration::from_hours(24)
    );
    assert_moved("off", &onto, onto.next_day(), &ends_on("1867-10-20"));
    assert_eq!(onto.previous_day().unwrap().zoned().timestamp(), middle);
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
        let ahead = BadiMoment::at(moment, &east).unwrap();
        let behind = BadiMoment::at(moment, &west).unwrap();
        assert_eq!(ahead.start(), behind.start(), "{moment}");
        assert_eq!(ahead.date(), behind.date().next_day().unwrap(), "{moment}");
    }
}

#[test]
fn a_repeated_day_makes_a_date_of_two_days() {
    let ends_on = |day: &str| BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap();
    let span = |day: &str| {
        let date = ends_on(day);
        (
            date.start(&anchorage()).zoned().timestamp(),
            date.end(&anchorage()).unwrap().zoned().timestamp(),
        )
    };
    assert_eq!(
        span("1867-10-18"),
        (
            anchorage_six("1867-10-17", true),
            anchorage_six("1867-10-18", true)
        )
    );
    assert_eq!(
        span("1867-10-19"),
        (
            anchorage_six("1867-10-18", true),
            anchorage_six("1867-10-19", false)
        )
    );
    assert_eq!(
        span("1867-10-20"),
        (
            anchorage_six("1867-10-19", false),
            anchorage_six("1867-10-20", false)
        )
    );
    // 20:00 on 18 October, the first time and the second, is the same date.
    for before_change in [true, false] {
        let evening = anchorage_six("1867-10-18", before_change) + SignedDuration::from_hours(2);
        let badi = BadiMoment::at(evening, &anchorage()).unwrap();
        assert_eq!(badi.date(), ends_on("1867-10-19"), "{evening}");
    }
}
