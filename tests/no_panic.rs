//! Calls at the edges of the supported range, around daylight-saving changes,
//! and with bad input must return a value or an error. They must never panic.

use std::cmp::Ordering;

use badi_date::{
    BadiDateLike, BadiDateTime, BadiMonth, BahaiHolyDay, Coordinates, CoordinatesError, Location,
    NaiveBadiDate,
};
use chrono::{MappedLocalTime, NaiveDate, NaiveTime, TimeZone};
use chrono_tz::America::{Denver, Edmonton, Santiago};

fn first_day() -> NaiveBadiDate {
    NaiveBadiDate::new(1, BadiMonth::Month(1), 1).unwrap()
}

// "Supported range" in docs/design.md: the last day of 1155 BE.
fn last_day() -> NaiveBadiDate {
    NaiveBadiDate::new(1155, BadiMonth::Month(19), 19).unwrap()
}

fn littleton() -> Location {
    Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver)
}

// Events and Holy Days at the edges of the supported range

#[test]
fn next_day_with_events_after_last_supported_day_is_err() {
    assert!(last_day().next_day_with_events().is_err());
}

#[test]
fn previous_day_with_events_before_first_supported_day_is_err() {
    assert!(first_day().previous_day_with_events().is_err());
}

#[test]
fn next_holy_day_after_last_supported_holy_day_is_err() {
    let ascension = NaiveBadiDate::new(1155, BadiMonth::Month(14), 6).unwrap();
    assert_eq!(
        ascension.holy_day(),
        Some(BahaiHolyDay::AscensionOfAbdulBaha)
    );
    assert!(ascension.next_holy_day().is_err());
}

#[test]
fn previous_holy_day_before_first_supported_holy_day_is_err() {
    assert!(first_day().previous_holy_day().is_err());
}

// Gregorian moments past the end of 1155 BE (Naw-Rúz 1156, March 2999)

#[test]
fn from_datetime_after_last_supported_year_is_err() {
    let tehran = chrono_tz::Asia::Tehran;
    let last_evening = tehran.with_ymd_and_hms(2999, 3, 1, 12, 0, 0).unwrap();
    assert!(BadiDateTime::from_datetime(&last_evening, &Location::TEHRAN).is_ok());
    for (year, month) in [(2999, 6), (3001, 6)] {
        let date = tehran.with_ymd_and_hms(year, month, 1, 12, 0, 0).unwrap();
        assert!(matches!(
            BadiDateTime::from_datetime(&date, &Location::TEHRAN),
            Err(badi_date::BadiDateError::DateNotSupported)
        ));
    }
}

// Day of the year

#[test]
fn day_of_year_zero_is_err() {
    assert!(first_day().with_year_and_doy(181, 0).is_err());
}

#[test]
fn day_of_year_after_last_day_of_year_is_err() {
    // 181 BE has 4 days of Ayyám-i-Há, so 365 days
    assert!(first_day().with_year_and_doy(181, 365).is_ok());
    assert!(first_day().with_year_and_doy(181, 366).is_err());
}

// Months

#[test]
fn previous_of_invalid_month_is_none() {
    assert_eq!(BadiMonth::Month(0).previous(), None);
    assert_eq!(BadiMonth::Month(20).previous(), None);
}

// Daylight-saving changes

#[test]
fn from_datetime_day_after_spring_forward() {
    // 02:30 on 10 March 2024 did not exist in Denver
    let date = Denver.with_ymd_and_hms(2024, 3, 11, 2, 30, 0).unwrap();
    assert_eq!(
        BadiDateTime::from_datetime(&date, &littleton())
            .unwrap()
            .date(),
        NaiveBadiDate::new(180, BadiMonth::Month(19), 11).unwrap(),
    );
}

#[test]
fn from_datetime_day_after_fall_back() {
    // 01:30 on 3 November 2024 happened twice in Denver
    let date = Denver.with_ymd_and_hms(2024, 11, 4, 1, 30, 0).unwrap();
    assert_eq!(
        BadiDateTime::from_datetime(&date, &littleton())
            .unwrap()
            .date(),
        NaiveBadiDate::new(181, BadiMonth::Month(13), 2).unwrap(),
    );
}

#[test]
fn clock_times_when_daylight_saving_skips_midnight() {
    // Chile went from 00:00 straight to 01:00 on 8 September 2024 (2 ‘Izzat 181)
    assert!(
        Santiago
            .with_ymd_and_hms(2024, 9, 8, 0, 0, 0)
            .earliest()
            .is_none()
    );
    let santiago = Location::new(Coordinates::new(-33.4489, -70.6693).unwrap(), Santiago);
    let date = NaiveBadiDate::new(181, BadiMonth::Month(10), 2).unwrap();
    assert_eq!(
        NaiveDate::from(date.clone()),
        NaiveDate::from_ymd_opt(2024, 9, 8).unwrap()
    );
    let at = |h, m| {
        date.and_time(NaiveTime::from_hms_opt(h, m, 0).unwrap())
            .and_location(&santiago)
            .unwrap()
    };
    assert!(matches!(at(0, 0), MappedLocalTime::None));
    assert!(matches!(at(0, 30), MappedLocalTime::None));
    let one = at(1, 0).single().unwrap();
    assert_eq!(one.date(), date);
    assert!(date.start(&santiago).unwrap() < one && one < date.end(&santiago).unwrap());
}

// Coordinates

#[test]
fn coordinates_out_of_range_are_err() {
    assert!(Coordinates::new(90.0, 180.0).is_ok());
    assert!(Coordinates::new(-90.0, -180.0).is_ok());
    assert_eq!(
        Coordinates::new(90.1, 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(-90.1, 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, 180.1),
        Err(CoordinatesError::LongitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, -180.1),
        Err(CoordinatesError::LongitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(f64::NAN, 0.0),
        Err(CoordinatesError::LatitudeInvalid)
    );
    assert_eq!(
        Coordinates::new(0.0, f64::INFINITY),
        Err(CoordinatesError::LongitudeInvalid)
    );
}

// Serde

#[test]
fn deserialized_badi_date_equals_original() {
    let naw_ruz = NaiveBadiDate::new(181, BadiMonth::Month(1), 1).unwrap();
    let json = serde_json::to_string(&naw_ruz).unwrap();
    let back: NaiveBadiDate = serde_json::from_str(&json).unwrap();
    assert_eq!(back, naw_ruz);
    assert_eq!(back.holy_day(), Some(BahaiHolyDay::NawRuz));
}

#[test]
fn deserialized_badi_date_time_equals_original() {
    let naw_ruz = NaiveBadiDate::new(181, BadiMonth::Month(1), 1)
        .unwrap()
        .start(&littleton())
        .unwrap();
    let json = serde_json::to_string(&naw_ruz).unwrap();
    let back: BadiDateTime = serde_json::from_str(&json).unwrap();
    assert_eq!(back, naw_ruz);
    assert_eq!(back.date().holy_day(), Some(BahaiHolyDay::NawRuz));
}

#[test]
fn deserializing_invalid_badi_date_is_err() {
    for json in [
        r#"{"year":0,"month":{"Month":1},"day":1}"#,
        r#"{"year":1156,"month":{"Month":1},"day":1}"#,
        r#"{"year":181,"month":{"Month":0},"day":1}"#,
        r#"{"year":181,"month":{"Month":20},"day":1}"#,
        r#"{"year":181,"month":{"Month":1},"day":0}"#,
        r#"{"year":181,"month":{"Month":1},"day":20}"#,
        r#"{"year":181,"month":"AyyamIHa","day":5}"#,
    ] {
        assert!(
            serde_json::from_str::<NaiveBadiDate>(json).is_err(),
            "{json}"
        );
    }
}

// Equality and ordering of BadiDateTime

#[test]
fn badi_date_time_equality_agrees_with_ordering() {
    // The same moment in Denver and Edmonton, which share a UTC offset
    let moment = Denver.with_ymd_and_hms(2024, 3, 20, 12, 0, 0).unwrap();
    let edmonton = Location::new(Coordinates::new(53.5461, -113.4938).unwrap(), Edmonton);
    let here = BadiDateTime::from_datetime(&moment, &littleton()).unwrap();
    let there = BadiDateTime::from_datetime(&moment, &edmonton).unwrap();
    assert_eq!(here, there);
    assert_eq!(here.cmp(&there), Ordering::Equal);
}

// chrono can hold a leap second, 23:59:60, as a clock time. Placing it and
// moving it return a value or an error, never a panic.
#[test]
fn leap_second_clock_time() {
    let leap = NaiveTime::from_hms_nano_opt(23, 59, 59, 1_500_000_000).unwrap();
    let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver);
    let date = NaiveBadiDate::new(183, BadiMonth::Month(1), 1).unwrap();
    let naive = date.and_time(leap);
    assert_eq!(naive.next_day().unwrap().time(), leap);
    if let Ok(MappedLocalTime::Single(moment)) = naive.and_location(&littleton) {
        let _ = moment.next_day();
        let _ = moment.next_feast();
    }
}
