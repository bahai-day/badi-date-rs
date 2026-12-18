// Days a place's clock skipped or repeated ("When a day begins" in
// docs/design.md).
//
// Samoa moved across the International Date Line at midnight on Thursday
// 29 December 2011 (International Date Line Act 2011, quoted in the time
// zone database, `australasia`): its clocks went from Thursday to Saturday,
// and Friday 30 December never happened there. So the Badí‘ date that would
// end on it, 19 Masá’il 168, never happens there either, and 1 S͟haraf 168
// runs from Thursday's sunset to Saturday's, one whole day.
//
// Alaska went the other way in 1867: Sitka's clocks went from 15:28:47 on
// 19 October back to 15:28:47 on 18 October (time zone database,
// `northamerica`, America/Sitka), so that day happened twice. Alaska's day
// begins at 18:00 ("Clock times in the far north and south"), so the date
// that ends on 19 October runs from the first 18:00 on 18 October to 18:00
// on 19 October: two whole days, as the clock repeated one.

use badi_date::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate,
};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::{America::Sitka, Pacific::Apia, Tz};

fn apia() -> Location {
    Location::new(Coordinates::new(-13.8333, -171.7667).unwrap(), Apia)
}

fn masail_19() -> NaiveBadiDate {
    NaiveBadiDate::new(168, BadiMonth::MASAIL, 19).unwrap()
}

fn sharaf_1() -> NaiveBadiDate {
    NaiveBadiDate::new(168, BadiMonth::SHARAF, 1).unwrap()
}

fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Tz> {
    Apia.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

#[test]
fn the_skipped_date_never_happens() {
    let date = masail_19();
    assert_eq!(date.start(&apia()).unwrap(), date.end(&apia()).unwrap());
    for hour in [0, 6, 12, 18, 21] {
        let time = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
        let moments = date.and_time(time).and_location(&apia()).unwrap();
        assert!(
            matches!(moments, chrono::MappedLocalTime::None),
            "{time}: {moments:?}"
        );
    }
}

#[test]
fn the_next_date_runs_from_thursdays_sunset_to_saturdays() {
    let date = sharaf_1();
    let start = date.start(&apia()).unwrap().datetime();
    let end = date.end(&apia()).unwrap().datetime();
    assert_eq!(start.date_naive().to_string(), "2011-12-29");
    assert_eq!(end.date_naive().to_string(), "2011-12-31");
    let length = end - start;
    assert!(
        (length - TimeDelta::hours(24)).abs() < TimeDelta::minutes(2),
        "{length}"
    );
    // The date before ends at Thursday's sunset, where this one begins.
    let masail_18 = NaiveBadiDate::new(168, BadiMonth::MASAIL, 18).unwrap();
    assert_eq!(masail_18.end(&apia()).unwrap().datetime(), start);
}

#[test]
fn moments_after_thursdays_sunset_are_on_the_next_date() {
    for moment in [
        local(2011, 12, 29, 21, 0),
        local(2011, 12, 31, 0, 0),
        local(2011, 12, 31, 8, 0),
        local(2011, 12, 31, 15, 0),
    ] {
        let badi = BadiDateTime::from_datetime(&moment, &apia()).unwrap();
        assert_eq!(badi.date(), sharaf_1(), "{moment}");
    }
}

#[test]
fn a_move_onto_the_skipped_date_is_an_error() {
    let noon_thursday = BadiDateTime::from_datetime(&local(2011, 12, 29, 12, 0), &apia()).unwrap();
    assert_eq!(noon_thursday.date().next_day().unwrap(), masail_19());
    assert!(matches!(
        noon_thursday.next_day(),
        Err(BadiDateError::ClockTimeNotSingle { .. })
    ));
    let next = noon_thursday.add_days(2).unwrap();
    assert_eq!(next.date(), sharaf_1());
    assert_eq!(next.datetime(), local(2011, 12, 31, 12, 0));
}

fn sitka() -> Location {
    Location::new(Coordinates::new(57.0531, -135.33).unwrap(), Sitka)
}

/// 18:00 on `day` at Sitka's clock offset before the change (+14:58:47)
/// or after it (−9:01:13).
fn sitka_six(day: &str, before_change: bool) -> DateTime<FixedOffset> {
    let offset = if before_change {
        FixedOffset::east_opt(14 * 3600 + 58 * 60 + 47)
    } else {
        FixedOffset::west_opt(9 * 3600 + 60 + 13)
    }
    .unwrap();
    let day: NaiveDate = day.parse().unwrap();
    offset
        .from_local_datetime(&day.and_hms_opt(18, 0, 0).unwrap())
        .unwrap()
}

#[test]
fn a_repeated_day_makes_a_date_of_two_days() {
    let ends_on = |day: &str| NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let span = |day: &str| {
        let date = ends_on(day);
        (
            date.start(&sitka()).unwrap().datetime(),
            date.end(&sitka()).unwrap().datetime(),
        )
    };
    assert_eq!(
        span("1867-10-18"),
        (
            sitka_six("1867-10-17", true).with_timezone(&Sitka),
            sitka_six("1867-10-18", true).with_timezone(&Sitka)
        )
    );
    assert_eq!(
        span("1867-10-19"),
        (
            sitka_six("1867-10-18", true).with_timezone(&Sitka),
            sitka_six("1867-10-19", false).with_timezone(&Sitka)
        )
    );
    assert_eq!(
        span("1867-10-20"),
        (
            sitka_six("1867-10-19", false).with_timezone(&Sitka),
            sitka_six("1867-10-20", false).with_timezone(&Sitka)
        )
    );
    // 20:00 on 18 October, the first time and the second, is the same date.
    for before_change in [true, false] {
        let evening = sitka_six("1867-10-18", before_change) + TimeDelta::hours(2);
        let badi = BadiDateTime::from_datetime(&evening, &sitka()).unwrap();
        assert_eq!(badi.date(), ends_on("1867-10-19"), "{evening}");
    }
}
