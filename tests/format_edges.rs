//! Formatting at the edges ("Formatting" and "Reading dates from text" in
//! `docs/design.md`, codes in `docs/format.md`): every day of the World
//! Centre table and the year after printed and read back, the first and
//! last supported years, a leap second, and text around the codes.
//!
//! Cycles: 1155 BE is 1154 years after 1 BE, 3 × 361 + 71, so Kull-i-S͟hay’
//! 4; 71 = 3 × 19 + 14, so Váḥid 4, year 15, Vidád (A. Bolhuis, "The First
//! Kull-i-S͟hay’ of the Bahá’í Era",
//! <https://bahai-library.com/bolhuis_kull_shay>).
#![cfg(feature = "unstable-format")]

use badi_date::format::{DateFormat, DateTimeFormat, NaiveDateTimeFormat};
use badi_date::{BadiDateError, BadiDateLike, BadiMonth, NaiveBadiDate, NaiveBadiDateTime};
use chrono::NaiveTime;

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

fn show(day: &NaiveBadiDate, format: &str) -> String {
    day.format(DateFormat::parse(format).unwrap()).to_string()
}

#[test]
fn every_day_of_the_table_reads_back() {
    let formats = [
        DateFormat::YEAR_MONTH_DAY,
        DateFormat::DAY_MONTH_YEAR,
        DateFormat::WEEKDAY_DAY_MONTH_YEAR,
        DateFormat::parse("%j %Y").unwrap(),
        DateFormat::parse("%~B %e, %:K %:V %:y").unwrap(),
    ];
    for day in date(172, BadiMonth::Baha, 1)
        .iter_days()
        .take_while(|day| day.year() <= 222)
    {
        let plain = day.to_string();
        assert_eq!(plain.parse::<NaiveBadiDate>(), Ok(day.clone()), "{plain}");
        for format in &formats {
            let text = day.format(format).to_string();
            assert_eq!(
                NaiveBadiDate::parse_from_str(&text, format),
                Ok(day.clone()),
                "{text}"
            );
        }
    }
}

#[test]
fn the_first_and_last_supported_years() {
    let first = date(1, BadiMonth::Baha, 1);
    assert_eq!(show(&first, "%F"), "001-01-01");
    assert_eq!(show(&first, "%Y %0Y %-Y"), "1 001 1");
    assert_eq!(show(&first, "%:K %:V %:y %:Y"), "1 01 01 Alif");
    let last = date(1155, BadiMonth::Ala, 19);
    assert_eq!(show(&last, "%F"), "1155-19-19");
    assert_eq!(show(&last, "%:K %:V %:y %:Y"), "4 04 15 Vidád");
    assert_eq!("1155-19-19".parse::<NaiveBadiDate>(), Ok(last));
    assert_eq!(
        "1156-01-01".parse::<NaiveBadiDate>(),
        Err(BadiDateError::DateNotSupported)
    );
    assert_eq!(
        "000-19-19".parse::<NaiveBadiDate>(),
        Err(BadiDateError::DateNotSupported)
    );
}

// The fifth day of Ayyám-i-Há, which only some years have.
#[test]
fn the_fifth_day_of_ayyamiha() {
    let fifth = date(174, BadiMonth::AyyamIHa, 5);
    assert_eq!(show(&fifth, "%F %B"), "174-00-05 Ayyám-i-Há");
    assert_eq!("174-00-05".parse::<NaiveBadiDate>(), Ok(fifth));
    assert!(matches!(
        "173-00-05".parse::<NaiveBadiDate>(),
        Err(BadiDateError::DayInvalid(BadiMonth::AyyamIHa, 5, 4))
    ));
}

// chrono writes a leap second as :60.
#[test]
fn a_leap_second() {
    let leap = NaiveTime::from_hms_nano_opt(23, 59, 59, 1_500_000_000).unwrap();
    let moment = date(183, BadiMonth::Baha, 1).and_time(leap);
    let format = NaiveDateTimeFormat::parse("%F %H:%M:%S%.3f").unwrap();
    assert_eq!(moment.format(&format).to_string(), "183-01-01 23:59:60.500");
}

// Text around the codes is kept as it is: emoji, right-to-left marks,
// Persian digits.
#[test]
fn text_around_the_codes() {
    let day = date(183, BadiMonth::Qawl, 5);
    assert_eq!(show(&day, "📅 %F \u{200f}۱۸۳"), "📅 183-14-05 \u{200f}۱۸۳");
    assert_eq!(show(&day, ""), "");
    assert_eq!(
        NaiveBadiDate::parse_from_str("", &DateFormat::parse("").unwrap()),
        Err(BadiDateError::TextIncomplete)
    );
}

// Formats read from text with `parse()`, as with `DateFormat`.
#[test]
fn formats_from_str() {
    let naive: NaiveDateTimeFormat = "%F %H:%M".parse().unwrap();
    assert_eq!(naive, NaiveDateTimeFormat::parse("%F %H:%M").unwrap());
    let zoned: DateTimeFormat = "%F %H:%M %Z".parse().unwrap();
    assert_eq!(zoned, DateTimeFormat::parse("%F %H:%M %Z").unwrap());
    assert_eq!(
        "%.4f".parse::<NaiveDateTimeFormat>(),
        Err(BadiDateError::FormatCodeInvalid("%.4f".to_string()))
    );
}

// The year written out, and again as its whole cycle, must agree: 1 10 11
// is 182 BE.
#[test]
fn the_year_and_its_cycle_disagree() {
    let format = DateFormat::parse("%Y %:K %:V %:y %m %d").unwrap();
    assert_eq!(
        NaiveBadiDate::parse_from_str("183 1 10 11 14 05", &format),
        Err(BadiDateError::TextConflicting)
    );
    assert_eq!(
        NaiveBadiDate::parse_from_str("183 1 10 12 14 05", &format),
        Ok(date(183, BadiMonth::Qawl, 5))
    );
}

// Text left over after a date time's format.
#[test]
fn a_date_time_with_text_left_over() {
    let format = NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME;
    assert_eq!(
        NaiveBadiDateTime::parse_from_str("5 Qawl 183 14:05 extra", &format),
        Err(BadiDateError::TextTooLong(16))
    );
}
