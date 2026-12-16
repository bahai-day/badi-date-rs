//! Date operations return a `Result`: an error when the answer would fall
//! outside the supported range (1–1155 BE), never a panic.

use badi_date::{
    BadiDateOps, BadiMonth, DayChangeAction, LocalBadiDate, NaiveBadiDate, ToDateTime,
};
use chrono::{NaiveDate, TimeZone};
use chrono_tz::{America::Santiago, Asia::Tehran};

fn date(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::Month(month), day).unwrap()
}

fn first_day() -> NaiveBadiDate {
    date(1, 1, 1)
}

fn last_day() -> NaiveBadiDate {
    date(1155, 19, 19)
}

// Days

#[test]
fn add_days_within_range_is_ok() {
    assert_eq!(date(181, 19, 19).add_days(1).unwrap(), date(182, 1, 1));
    assert_eq!(date(182, 1, 1).add_days(-1).unwrap(), date(181, 19, 19));
    assert_eq!(date(182, 1, 1).next_day().unwrap(), date(182, 1, 2));
    assert_eq!(date(182, 1, 1).previous_day().unwrap(), date(181, 19, 19));
}

#[test]
fn add_days_after_last_supported_day_is_err() {
    assert!(last_day().add_days(1).is_err());
    assert!(last_day().next_day().is_err());
}

#[test]
fn add_days_before_first_supported_day_is_err() {
    assert!(first_day().add_days(-1).is_err());
    assert!(first_day().previous_day().is_err());
}

#[test]
fn add_days_extreme_values_are_err() {
    assert!(first_day().add_days(i32::MAX).is_err());
    assert!(last_day().add_days(i32::MIN).is_err());
}

// Months and Feasts

#[test]
fn add_months_after_last_supported_month_is_err() {
    assert!(
        last_day()
            .add_months(1, DayChangeAction::Keep, false)
            .is_err()
    );
    assert!(last_day().next_month(false).is_err());
    assert!(last_day().next_feast().is_err());
}

#[test]
fn add_months_before_first_supported_month_is_err() {
    assert!(
        first_day()
            .add_months(-1, DayChangeAction::Keep, false)
            .is_err()
    );
    assert!(first_day().previous_month(false).is_err());
    assert!(first_day().previous_feast().is_err());
}

#[test]
fn add_months_extreme_values_are_err() {
    assert!(
        first_day()
            .add_months(i32::MAX, DayChangeAction::Keep, true)
            .is_err()
    );
    assert!(
        last_day()
            .add_months(i32::MIN, DayChangeAction::Keep, true)
            .is_err()
    );
}

#[test]
fn previous_or_current_feast_on_first_supported_day_is_that_day() {
    assert_eq!(
        first_day().previous_or_current_feast().unwrap(),
        first_day()
    );
}

// Naw-Rúz

#[test]
fn next_naw_ruz_after_last_supported_year_is_err() {
    assert!(last_day().next_naw_ruz().is_err());
    assert_eq!(date(1154, 5, 5).next_naw_ruz().unwrap(), date(1155, 1, 1));
    assert_eq!(date(221, 5, 5).next_naw_ruz().unwrap(), date(222, 1, 1));
}

#[test]
fn previous_naw_ruz_before_first_supported_year_is_err() {
    assert!(first_day().previous_naw_ruz().is_err());
    assert_eq!(date(2, 1, 1).previous_naw_ruz().unwrap(), first_day());
}

// Start, end and midnight of a LocalBadiDate

#[test]
fn local_times_when_daylight_saving_skips_midnight() {
    // Chile went from 00:00 straight to 01:00 on 8 September 2024 (2 ‘Izzat 181)
    assert!(
        Santiago
            .with_ymd_and_hms(2024, 9, 8, 0, 0, 0)
            .earliest()
            .is_none()
    );
    let date = LocalBadiDate::new(181, BadiMonth::Month(10), 2, Santiago, None).unwrap();
    let midnight = date.midnight().unwrap();
    assert_eq!(
        midnight.date_naive(),
        NaiveDate::from_ymd_opt(2024, 9, 8).unwrap()
    );
    let start = date.start().unwrap();
    let end = date.end().unwrap();
    assert!(start < midnight && midnight < end);
}

#[test]
fn local_times_on_first_and_last_supported_days() {
    for (year, month, day) in [(1, 1, 1), (1155, 19, 19)] {
        let date = LocalBadiDate::new(year, BadiMonth::Month(month), day, Tehran, None).unwrap();
        let start = date.start().unwrap();
        let midnight = date.midnight().unwrap();
        let end = date.end().unwrap();
        assert!(start < midnight && midnight < end);
    }
}
