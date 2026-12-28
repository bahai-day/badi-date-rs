//! Dates saved as JSON and read back. The Gregorian day of Naw-Rúz 183,
//! 21 March 2026, is from the official dates (`docs/README.md`).

use badi_date::{
    BadiDate, BadiDateLike, BadiMonth, BahaiHolyDay, Coordinates, HolyDayProviding, LocalBadiDate,
    LocalBadiDateLike, ToDateTime,
};
use chrono::NaiveDate;
use chrono_tz::Africa::Nairobi;

// Each date's day of the year, counted by hand: 13 months of 19 days and
// 5 days, and 18 months of 19 days and 2 days.
#[test]
fn a_saved_date_is_read_back_whole() {
    for (json, month, day, day_of_year, holy_day) in [
        (
            r#"{"year":183,"month":{"Month":1},"day":1}"#,
            BadiMonth::Month(1),
            1,
            1,
            Some(BahaiHolyDay::NawRuz),
        ),
        (
            r#"{"year":183,"month":{"Month":14},"day":5}"#,
            BadiMonth::Month(14),
            5,
            252,
            None,
        ),
        (
            r#"{"year":183,"month":"AyyamIHa","day":2}"#,
            BadiMonth::AyyamIHa,
            2,
            344,
            None,
        ),
    ] {
        let date = BadiDate::new(183, month, day).unwrap();
        assert_eq!(serde_json::to_string(&date).unwrap(), json);
        let read: BadiDate = serde_json::from_str(json).unwrap();
        assert_eq!(read, date, "{json}");
        assert_eq!(read.day_of_year(), day_of_year, "{json}");
        assert_eq!(read.holy_day(), holy_day, "{json}");
    }
}

#[test]
fn a_saved_local_date_is_read_back_whole() {
    let json = r#"{"year":183,"month":{"Month":1},"day":1,"timezone":"Africa/Nairobi","coordinates":{"latitude":-1.2921,"longitude":36.8219}}"#;
    let coordinates = Coordinates::new(-1.2921, 36.8219).unwrap();
    let date = LocalBadiDate::new(183, BadiMonth::Month(1), 1, Nairobi, Some(coordinates)).unwrap();
    assert_eq!(serde_json::to_string(&date).unwrap(), json);
    let read: LocalBadiDate = serde_json::from_str(json).unwrap();
    assert_eq!(read, date);
    assert_eq!(read.coordinates(), Some(coordinates));
    assert_eq!(read.holy_day(), Some(BahaiHolyDay::NawRuz));
    assert_eq!(
        read.midnight().date_naive(),
        NaiveDate::from_ymd_opt(2026, 3, 21).unwrap()
    );
}

// No month 20, no day 20, 4 days of Ayyám-i-Há in 183 BE, and years 1 to 221.
#[test]
fn a_date_that_does_not_exist_is_an_error() {
    for date in [
        r#""year":183,"month":{"Month":20},"day":1"#,
        r#""year":183,"month":{"Month":1},"day":20"#,
        r#""year":183,"month":{"Month":1},"day":0"#,
        r#""year":183,"month":"AyyamIHa","day":5"#,
        r#""year":222,"month":{"Month":1},"day":1"#,
        r#""year":0,"month":{"Month":1},"day":1"#,
    ] {
        let json = format!("{{{date}}}");
        assert!(serde_json::from_str::<BadiDate>(&json).is_err(), "{json}");
        let json = format!(r#"{{{date},"timezone":"Africa/Nairobi","coordinates":null}}"#);
        assert!(
            serde_json::from_str::<LocalBadiDate>(&json).is_err(),
            "{json}"
        );
    }
}
