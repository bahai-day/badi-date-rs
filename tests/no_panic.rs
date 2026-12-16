//! Calls at the edges of the supported range, around daylight-saving changes,
//! and with bad input must return a value or an error. They must never panic.

use std::cmp::Ordering;

use badi_date::{
    BadiDateLike, BadiMonth, BahaiEventsProviding, BahaiHolyDay, Coordinates, CoordinatesError,
    FromDateTime, HolyDayProviding, LocalBadiDate, NaiveBadiDate,
};
use chrono::TimeZone;
use chrono_tz::{
    America::{Denver, Edmonton, Santiago},
    Europe::Oslo,
};

fn first_day() -> NaiveBadiDate {
    NaiveBadiDate::new(1, BadiMonth::Month(1), 1).unwrap()
}

// "Supported range" in docs/design.md: the last day of 1155 BE.
fn last_day() -> NaiveBadiDate {
    NaiveBadiDate::new(1155, BadiMonth::Month(19), 19).unwrap()
}

fn denver_coordinates() -> Option<Coordinates> {
    Some(Coordinates::new(39.613319, -105.016647).unwrap())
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
    assert!(LocalBadiDate::from_datetime(last_evening, None).is_ok());
    for (year, month) in [(2999, 6), (3001, 6)] {
        let date = tehran.with_ymd_and_hms(year, month, 1, 12, 0, 0).unwrap();
        assert!(matches!(
            LocalBadiDate::from_datetime(date, Some(Coordinates::TEHRAN)),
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
    for coordinates in [denver_coordinates(), None] {
        assert_eq!(
            LocalBadiDate::from_datetime(date, coordinates).unwrap(),
            LocalBadiDate::new(180, BadiMonth::Month(19), 11, Denver, coordinates).unwrap(),
        );
    }
}

#[test]
fn from_datetime_day_after_fall_back() {
    // 01:30 on 3 November 2024 happened twice in Denver
    let date = Denver.with_ymd_and_hms(2024, 11, 4, 1, 30, 0).unwrap();
    for coordinates in [denver_coordinates(), None] {
        assert_eq!(
            LocalBadiDate::from_datetime(date, coordinates).unwrap(),
            LocalBadiDate::new(181, BadiMonth::Month(13), 2, Denver, coordinates).unwrap(),
        );
    }
}

#[test]
fn display_when_daylight_saving_skips_midnight() {
    // Chile went from 00:00 straight to 01:00 on 8 September 2024 (2 ‘Izzat 181)
    assert!(
        Santiago
            .with_ymd_and_hms(2024, 9, 8, 0, 0, 0)
            .earliest()
            .is_none()
    );
    let date = LocalBadiDate::new(181, BadiMonth::Month(10), 2, Santiago, None).unwrap();
    assert!(date.to_string().starts_with("181-10-02"));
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
fn deserialized_local_badi_date_equals_original() {
    let naw_ruz =
        LocalBadiDate::new(181, BadiMonth::Month(1), 1, Denver, denver_coordinates()).unwrap();
    let json = serde_json::to_string(&naw_ruz).unwrap();
    let back: LocalBadiDate = serde_json::from_str(&json).unwrap();
    assert_eq!(back, naw_ruz);
    assert_eq!(back.holy_day(), Some(BahaiHolyDay::NawRuz));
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

// Equality and ordering of LocalBadiDate

#[test]
fn local_badi_date_equality_agrees_with_ordering() {
    // No coordinates, and coordinates above 66° latitude, both start the day at 18:00
    let arctic = Some(Coordinates::new(70.0, 25.0).unwrap());
    let no_coordinates = LocalBadiDate::new(181, BadiMonth::Month(1), 1, Oslo, None).unwrap();
    let in_arctic = LocalBadiDate::new(181, BadiMonth::Month(1), 1, Oslo, arctic).unwrap();
    assert_eq!(
        no_coordinates == in_arctic,
        no_coordinates.cmp(&in_arctic) == Ordering::Equal
    );

    // Denver and Edmonton share a UTC offset
    let denver = LocalBadiDate::new(181, BadiMonth::Month(1), 1, Denver, None).unwrap();
    let edmonton = LocalBadiDate::new(181, BadiMonth::Month(1), 1, Edmonton, None).unwrap();
    assert_eq!(denver == edmonton, denver.cmp(&edmonton) == Ordering::Equal);
}
