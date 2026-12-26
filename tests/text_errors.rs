//! Text that a format cannot read, each with the error it gives; and the
//! clock-time codes on a morning time.
//!
//! 5 Qawl 183 is day 252 of the year (13 months of 19 days, then 5), a
//! Friday (weekday 7), in year 12 of Váḥid 10 of Kull-i-S͟hay’ 1.
#![cfg(feature = "unstable-format")]

use std::assert_matches;

use badi_date::{
    BadiDate, BadiDateError, BadiDateTime, BadiMonth,
    format::{DateFormat, DateTimeFormat},
};
use jiff::civil::Time;

fn read_date(text: &str, format: &str) -> Result<BadiDate, BadiDateError> {
    BadiDate::parse_from_str(text, &DateFormat::parse(format).unwrap())
}

fn read_date_time(text: &str, format: &str) -> Result<BadiDateTime, BadiDateError> {
    BadiDateTime::parse_from_str(text, &DateTimeFormat::parse(format).unwrap())
}

fn qawl_5() -> BadiDate {
    BadiDate::new(183, BadiMonth::Qawl, 5).unwrap()
}

// The same part given twice must be the same both times, for every number.
#[test]
fn a_part_given_twice_must_agree() {
    for (code, value, other) in [
        ("%Y", "183", "184"),
        ("%m", "14", "15"),
        ("%d", "05", "06"),
        ("%j", "252", "253"),
        ("%u", "7", "6"),
        ("%:K", "1", "2"),
        ("%:V", "10", "11"),
        ("%:y", "12", "13"),
    ] {
        let format = format!("%Y-%m-%d {code} {code}");
        let agreeing = format!("183-14-05 {value} {value}");
        assert_eq!(read_date(&agreeing, &format).unwrap(), qawl_5(), "{code}");
        let conflicting = format!("183-14-05 {value} {other}");
        assert_matches!(
            read_date(&conflicting, &format),
            Err(BadiDateError::TextConflicting),
            "{code}"
        );
    }
}

// A part that is not the date's own is a conflict, not ignored.
#[test]
fn a_part_that_is_not_the_dates_is_a_conflict() {
    for (text, format) in [
        // Day 252 is in month 14, and is its 5th day.
        ("183 252 15", "%Y %j %m"),
        ("183 252 06", "%Y %j %d"),
        ("183-14-05 253", "%F %j"),
        ("183-14-05 6", "%F %u"),
        ("183-14-05 2", "%F %:K"),
        ("183-14-05 11", "%F %:V"),
        ("183-14-05 13", "%F %:y"),
    ] {
        assert_matches!(
            read_date(text, format),
            Err(BadiDateError::TextConflicting),
            "{text}"
        );
    }
}

// Numbers no date has give the error that names them.
#[test]
fn numbers_out_of_range_are_named() {
    assert_matches!(
        read_date("183-20-05", "%F"),
        Err(BadiDateError::MonthInvalid(20))
    );
    assert_matches!(
        read_date("183-14-05 8", "%F %u"),
        Err(BadiDateError::WeekdayInvalid(8))
    );
    assert_matches!(
        read_date("183-14-05 20", "%F %:y"),
        Err(BadiDateError::YearInVahidInvalid(20))
    );
    assert_matches!(
        read_date("1 20 12 14-05", "%:K %:V %:y %m-%d"),
        Err(BadiDateError::VahidInvalid(20))
    );
    // 183 BE has 365 days: 361 in its months and 4 of Ayyám-i-Há.
    assert_matches!(
        read_date("183 366", "%Y %j"),
        Err(BadiDateError::DayOfYearInvalid {
            day_of_year: 366,
            days_in_year: 365
        })
    );
    assert_matches!(
        read_date_time("183-14-20 09:05", "%F %R"),
        Err(BadiDateError::DayInvalid { day: 20, .. })
    );
    assert_matches!(
        read_date("1156-01-01", "%F"),
        Err(BadiDateError::DateNotSupported)
    );
}

// Text where a number should be gives the byte it was expected at.
#[test]
fn letters_in_place_of_a_number() {
    assert_matches!(
        read_date("183-xx-05", "%F"),
        Err(BadiDateError::TextNotMatching(4))
    );
    for (text, format) in [
        ("183-14-05 x", "%F %f"),
        ("183-14-05 24", "%F %H"),
        ("183-14-05 noon", "%F %p"),
        ("183-14-05 x", "%F %P"),
    ] {
        assert_matches!(
            read_date_time(text, format),
            Err(BadiDateError::TextNotMatching(10)),
            "{text}"
        );
    }
}

#[test]
fn clock_parts_that_disagree() {
    for (text, format) in [
        ("183-14-05 09:05:01 AM PM", "%F %T %p %p"),
        ("183-14-05 09:05:01 000000005 000000006", "%F %T %f %f"),
        ("183-14-05 09:05 PM", "%F %R %p"),
        ("183-14-05 09:05 08", "%F %R %I"),
    ] {
        assert_matches!(
            read_date_time(text, format),
            Err(BadiDateError::TextConflicting),
            "{text}"
        );
    }
}

// In the morning, and with a fraction of whole milliseconds, of whole
// microseconds, of nanoseconds, and none.
#[test]
fn a_morning_time_and_its_fraction() {
    for (nanoseconds, expected) in [
        (0, "AM 09:05:01"),
        (26_000_000, "AM 09:05:01.026"),
        (26_490_000, "AM 09:05:01.026490"),
        (26_490_123, "AM 09:05:01.026490123"),
    ] {
        let time = Time::new(9, 5, 1, nanoseconds).unwrap();
        let date_time = qawl_5().and_time(time);
        let format = DateTimeFormat::parse("%p %T%.f").unwrap();
        assert_eq!(date_time.format(&format).to_string(), expected);
        // It reads back.
        let format = DateTimeFormat::parse("%F %p %T%.f").unwrap();
        let text = format!("183-14-05 {expected}");
        let read = BadiDateTime::parse_from_str(&text, &format).unwrap();
        assert_eq!(read, date_time);
    }
}
