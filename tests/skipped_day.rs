// A day a place's clock skipped. Samoa moved across the International Date
// Line at midnight on Thursday 29 December 2011 (International Date Line
// Act 2011, quoted in the time zone database, `australasia`): its clocks
// went from Thursday to Saturday, and Friday 30 December never happened
// there. So the Badí‘ date that would end on it, 19 Masá’il 168, never
// happens there either, and 1 S͟haraf 168 runs from Thursday's sunset to
// Saturday's, one whole day.

use badi_date::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate,
};
use chrono::{DateTime, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::{Pacific::Apia, Tz};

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
