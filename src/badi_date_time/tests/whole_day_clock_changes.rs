// Days a location's clock skipped or repeated ("When a day begins" in
// docs/design.md).
//
// Samoa moved across the International Date Line at midnight on Thursday
// 29 December 2011 (International Date Line Act 2011, quoted in the time
// zone database, `australasia`): its clocks went from Thursday to Saturday,
// and Friday 30 December never happened there. So the Badí‘ date that would
// end on it, 19 Masá’il 168, never happens there either, and 1 S͟haraf 168
// runs from Thursday's sunset to Saturday's, one whole day.
//
// Alaska went the other way in 1867: Anchorage's clocks went from 14:31:37
// on 19 October back to 14:31:37 on 18 October (time zone database,
// `northamerica`, America/Anchorage), so that day happened twice. Beyond
// 60° the day begins at 18:00 ("Clock times in the far north and south"),
// so the date that ends on 19 October runs from the first 18:00 on
// 18 October to 18:00 on 19 October: two whole days, as the clock repeated
// one.

use crate::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate,
};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::{America::Anchorage, Pacific::Apia, Tz};

use crate::test_support::assert_moved;

fn apia() -> Location {
    Location::new(Coordinates::new(-13.8333, -171.7667).unwrap(), Apia)
}

fn masail_19() -> NaiveBadiDate {
    NaiveBadiDate::new(168, BadiMonth::Masail, 19).unwrap()
}

fn sharaf_1() -> NaiveBadiDate {
    NaiveBadiDate::new(168, BadiMonth::Sharaf, 1).unwrap()
}

fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Tz> {
    Apia.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

#[test]
fn the_skipped_date_never_happens() {
    let date = masail_19();
    let start = date.start(apia()).unwrap();
    assert_eq!(start, date.end(apia()).unwrap());
    assert_eq!(
        date.sunrise(apia()).unwrap_err(),
        BadiDateError::DateNeverHappens(date.clone())
    );
    assert_eq!(
        start.sunrise().unwrap(),
        sharaf_1().sunrise(apia()).unwrap()
    );
    assert_eq!(
        start.midnight().unwrap(),
        sharaf_1().midnight(apia()).unwrap()
    );
    for hour in [0, 6, 12, 18, 21] {
        let time = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
        let moments = date.and_time(time).and_location(apia()).unwrap();
        assert!(
            matches!(moments, chrono::MappedLocalTime::None),
            "{time}: {moments:?}"
        );
    }
}

#[test]
fn the_next_date_runs_from_thursdays_sunset_to_saturdays() {
    let date = sharaf_1();
    let start = date.start(apia()).unwrap().datetime();
    let end = date.end(apia()).unwrap().datetime();
    assert_eq!(start.date_naive().to_string(), "2011-12-29");
    assert_eq!(end.date_naive().to_string(), "2011-12-31");
    let length = end - start;
    assert!(
        (length - TimeDelta::hours(24)).abs() < TimeDelta::minutes(2),
        "{length}"
    );
    // The date before ends at Thursday's sunset, where this one begins.
    let masail_18 = NaiveBadiDate::new(168, BadiMonth::Masail, 18).unwrap();
    assert_eq!(masail_18.end(apia()).unwrap().datetime(), start);
}

#[test]
fn moments_after_thursdays_sunset_are_on_the_next_date() {
    for moment in [
        local(2011, 12, 29, 21, 0),
        local(2011, 12, 31, 0, 0),
        local(2011, 12, 31, 8, 0),
        local(2011, 12, 31, 15, 0),
    ] {
        let badi = BadiDateTime::at(moment, apia()).unwrap();
        assert_eq!(badi.date(), sharaf_1(), "{moment}");
    }
}

#[test]
fn a_move_onto_the_skipped_date_is_an_error() {
    let noon_thursday = BadiDateTime::at(local(2011, 12, 29, 12, 0), apia()).unwrap();
    assert_eq!(noon_thursday.date().next_day().unwrap(), masail_19());
    assert_eq!(
        noon_thursday.next_day(),
        Err(BadiDateError::DateNeverHappens(masail_19()))
    );
    assert_eq!(
        noon_thursday.next_day().unwrap_err().to_string(),
        "168-15-19 never happens at this location: its clock skipped the day it ends on"
    );
    // 1 S͟haraf is one whole day long, so noon lands near noon.
    let next = noon_thursday.add_days(2);
    assert_moved("1 S͟haraf", &noon_thursday, next, &sharaf_1());
}

fn anchorage() -> Location {
    Location::new(Coordinates::new(61.2181, -149.9003).unwrap(), Anchorage)
}

/// 18:00 on `day` at Anchorage's clock offset before the change
/// (+14:00:24) or after it (−9:59:36).
fn anchorage_six(day: &str, before_change: bool) -> DateTime<FixedOffset> {
    let offset = if before_change {
        FixedOffset::east_opt(14 * 3600 + 24)
    } else {
        FixedOffset::west_opt(9 * 3600 + 59 * 60 + 36)
    }
    .unwrap();
    let day: NaiveDate = day.parse().unwrap();
    offset
        .from_local_datetime(&day.and_hms_opt(18, 0, 0).unwrap())
        .unwrap()
}

// A day onto the two-day date, and off it, keeps the share: the middle of
// a one-day date lands a whole day into the two-day one, and back.
#[test]
fn moves_onto_and_off_a_date_of_two_days() {
    let ends_on = |day: &str| NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let middle = anchorage_six("1867-10-17", true) + TimeDelta::hours(12);
    let from = BadiDateTime::at(middle, anchorage()).unwrap();
    assert_eq!(from.date(), ends_on("1867-10-18"));
    let onto = from.next_day();
    assert_moved("onto", &from, onto.clone(), &ends_on("1867-10-19"));
    let onto = onto.unwrap();
    assert_eq!(
        onto.datetime(),
        anchorage_six("1867-10-18", true) + TimeDelta::hours(24)
    );
    assert_moved("off", &onto, onto.next_day(), &ends_on("1867-10-20"));
    assert_eq!(onto.previous_day().unwrap().datetime(), middle);
}

#[test]
fn a_repeated_day_makes_a_date_of_two_days() {
    let ends_on = |day: &str| NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let span = |day: &str| {
        let date = ends_on(day);
        (
            date.start(anchorage()).unwrap().datetime(),
            date.end(anchorage()).unwrap().datetime(),
        )
    };
    assert_eq!(
        span("1867-10-18"),
        (
            anchorage_six("1867-10-17", true).with_timezone(&Anchorage),
            anchorage_six("1867-10-18", true).with_timezone(&Anchorage)
        )
    );
    assert_eq!(
        span("1867-10-19"),
        (
            anchorage_six("1867-10-18", true).with_timezone(&Anchorage),
            anchorage_six("1867-10-19", false).with_timezone(&Anchorage)
        )
    );
    assert_eq!(
        span("1867-10-20"),
        (
            anchorage_six("1867-10-19", false).with_timezone(&Anchorage),
            anchorage_six("1867-10-20", false).with_timezone(&Anchorage)
        )
    );
    // 20:00 on 18 October, the first time and the second, is the same date.
    for before_change in [true, false] {
        let evening = anchorage_six("1867-10-18", before_change) + TimeDelta::hours(2);
        let badi = BadiDateTime::at(evening, anchorage()).unwrap();
        assert_eq!(badi.date(), ends_on("1867-10-19"), "{evening}");
    }
}
