//! Errors can be compared and copied, and each has one plain message.

use badi_date::{BadiDateError, BadiMonth, Coordinates, CoordinatesError, NaiveBadiDate};

#[test]
fn errors_compare_with_eq() {
    let error = NaiveBadiDate::new(181, BadiMonth::Month(1), 20).unwrap_err();
    assert_eq!(error.clone(), error);
    assert_eq!(
        NaiveBadiDate::new(1156, BadiMonth::Month(1), 1).unwrap_err(),
        BadiDateError::DateNotSupported,
    );
    assert_eq!(
        Coordinates::new(91.0, 0.0).unwrap_err(),
        CoordinatesError::LatitudeInvalid,
    );
}

#[test]
fn day_invalid_names_the_month() {
    let error = NaiveBadiDate::new(181, BadiMonth::Month(1), 20).unwrap_err();
    assert_eq!(
        error.to_string(),
        "day 20 is not in the month of Bahá, which has days 1–19",
    );
    let error = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 6).unwrap_err();
    assert_eq!(
        error.to_string(),
        "day 6 is not in Ayyám-i-Há, which has days 1–4",
    );
}

#[test]
fn month_invalid_gives_the_number() {
    let error = NaiveBadiDate::new(181, BadiMonth::Month(20), 1).unwrap_err();
    assert_eq!(error, BadiDateError::MonthInvalid(20));
    assert_eq!(error.to_string(), "month 20 is not in the range 1–19");
}

#[test]
fn date_not_supported_gives_the_range() {
    assert_eq!(
        BadiDateError::DateNotSupported.to_string(),
        "the date is not supported: years must be 1–1155 BE",
    );
}
