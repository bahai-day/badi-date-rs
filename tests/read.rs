//! Reading dates from text ("Reading dates from text" in `docs/design.md`).
//!
//! 5 Qawl 183 ends on Friday 27 November 2026 (Istiqlál): bahai.org gives
//! the Day of the Covenant (4 Qawl) in 183 B.E. as 26 November 2026. It is
//! day 252 of the year (13 months of 19 days, then 5), and 183 BE is year 12
//! (Javáb) of Váḥid 10 of Kull-i-S͟hay’ 1 (A. Bolhuis, "The First
//! Kull-i-S͟hay’ of the Bahá’í Era",
//! <https://bahai-library.com/bolhuis_kull_shay>).
#![cfg(feature = "unstable-format")]

use badi_date::format::{DateFormat, NaiveDateTimeFormat};
use badi_date::{BadiDateError, BadiDateLike, BadiMonth, NaiveBadiDate, langid};
use chrono::NaiveTime;

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

fn qawl_5() -> NaiveBadiDate {
    date(183, BadiMonth::Qawl, 5)
}

/// Reads `text` with the format string `format`, in English.
fn read(text: &str, format: &str) -> Result<NaiveBadiDate, BadiDateError> {
    NaiveBadiDate::parse_from_str(text, &DateFormat::parse(format).unwrap())
}

#[test]
fn ready_made_format() {
    assert_eq!(
        NaiveBadiDate::parse_from_str("5 Qawl 183", &DateFormat::DAY_MONTH_YEAR),
        Ok(qawl_5())
    );
    assert_eq!(
        NaiveBadiDate::parse_from_str("Istiqlál, 5 Qawl 183", &DateFormat::WEEKDAY_DAY_MONTH_YEAR),
        Ok(qawl_5())
    );
}

// The plain text form, as Display writes it.
#[test]
fn plain_text_form() {
    assert_eq!("183-14-05".parse::<NaiveBadiDate>(), Ok(qawl_5()));
    assert_eq!(
        "183-00-01".parse::<NaiveBadiDate>(),
        Ok(date(183, BadiMonth::AyyamIHa, 1))
    );
    assert_eq!(
        "019-01-01".parse::<NaiveBadiDate>(),
        Ok(date(19, BadiMonth::Baha, 1))
    );
}

// Numbers are read padded or not, from 1 digit up to their width.
#[test]
fn numbers() {
    for text in ["05 14 183", "5 14 183", " 5 14 0183"] {
        assert_eq!(read(text, "%d %m %Y"), Ok(qawl_5()), "{text}");
    }
    assert_eq!(read(" 5/14/183", "%e/%m/%Y"), Ok(qawl_5()));
    assert_eq!(read("183 252", "%Y %j"), Ok(qawl_5()));
    assert_eq!(read("183 252 7", "%Y %j %u"), Ok(qawl_5()));
}

// Spaces in the format match any spaces in the text, as in chrono.
#[test]
fn spaces() {
    for text in ["5 Qawl 183", "5   Qawl  183", "5Qawl183"] {
        assert_eq!(read(text, "%-d %B %Y"), Ok(qawl_5()), "{text}");
    }
}

// Names ignore capitals, and are read with their marks or typed plainly.
#[test]
fn names_spelled_plainly() {
    let masail_5 = date(183, BadiMonth::Masail, 5);
    for text in [
        "5 Masá’il 183",
        "5 Masa'il 183",
        "5 Masail 183",
        "5 MASAIL 183",
        "5 masá’il 183",
    ] {
        assert_eq!(read(text, "%-d %B %Y"), Ok(masail_5.clone()), "{text}");
    }
    let sharaf_1 = date(183, BadiMonth::Sharaf, 1);
    for text in ["1 S͟haraf 183", "1 Sharaf 183"] {
        assert_eq!(read(text, "%-d %B %Y"), Ok(sharaf_1.clone()), "{text}");
    }
    let ala_1 = date(183, BadiMonth::Ala, 1);
    for text in ["1 ‘Alá’ 183", "1 'Ala' 183", "1 Ala 183"] {
        assert_eq!(read(text, "%-d %B %Y"), Ok(ala_1.clone()), "{text}");
    }
    // An accent written as a separate mark (a + U+0301) reads the same.
    assert_eq!(read("5 Masa\u{301}’il 183", "%-d %B %Y"), Ok(masail_5));
}

// Each name code reads its own form: the name, the transliteration or the
// meaning.
#[test]
fn name_forms() {
    assert_eq!(read("5 Speech 183", "%-d %=B %Y"), Ok(qawl_5()));
    assert_eq!(read("5 speech 183", "%-d %=B %Y"), Ok(qawl_5()));
    assert_eq!(read("5 Qawl 183", "%-d %~B %Y"), Ok(qawl_5()));
    assert!(matches!(
        read("5 Speech 183", "%-d %B %Y"),
        Err(BadiDateError::TextNotMatching(2))
    ));
    assert_eq!(
        read("Independence 5 Qawl 183", "%=A %-d %B %Y"),
        Ok(qawl_5())
    );
}

// Names in a chosen language, as format_localized writes them.
#[test]
fn names_in_a_language() {
    let format = DateFormat::parse("%-d %B %Y").unwrap();
    assert_eq!(
        NaiveBadiDate::parse_from_str_localized("5 قول 183", &format, &langid!("ar")),
        Ok(qawl_5())
    );
    // A language the crate doesn't have: the name is the transliteration,
    // the meaning English.
    assert_eq!(
        NaiveBadiDate::parse_from_str_localized("5 Qawl 183", &format, &langid!("ja")),
        Ok(qawl_5())
    );
    let meaning = DateFormat::parse("%-d %=B %Y").unwrap();
    assert_eq!(
        NaiveBadiDate::parse_from_str_localized("5 Speech 183", &meaning, &langid!("ja")),
        Ok(qawl_5())
    );
}

// The year from its Kull-i-S͟hay’, Váḥid and year in the Váḥid; the longest
// year name that fits is taken.
#[test]
fn cycles() {
    assert_eq!(read("1 10 12 14 05", "%:K %:V %:y %m %d"), Ok(qawl_5()));
    assert_eq!(read("Javáb 10 1 14 5", "%:Y %:V %:K %m %d"), Ok(qawl_5()));
    // Years 3 (Ab), 18 (Abhá), 9 (Bahá), 11 (Bahháj) and 17 (Bahí) of
    // Váḥid 10: (10 − 1) × 19 + the year in the Váḥid.
    for (name, year) in [
        ("Ab", 174),
        ("Abhá", 189),
        ("Bahá", 180),
        ("Bahháj", 182),
        ("Bahí", 188),
    ] {
        assert_eq!(
            read(&format!("{name} 10 1 1 1"), "%:Y %:V %:K %m %d").map(|d| d.year()),
            Ok(year),
            "{name}"
        );
    }
}

// Every part read must agree with the date.
#[test]
fn conflicting_parts() {
    for (text, format) in [
        ("Jalál 5 Qawl 183", "%A %-d %B %Y"),
        ("1 5 Qawl 183", "%u %-d %B %Y"),
        ("13 5 Qawl 183", "%m %-d %B %Y"),
        ("183 11 14 5", "%Y %:y %m %d"),
        ("183 9 14 5", "%Y %:V %m %d"),
        ("183 251 14 5", "%Y %j %m %d"),
        ("Unity 183 14 5", "%=:Y %Y %m %d"),
    ] {
        assert_eq!(
            read(text, format),
            Err(BadiDateError::TextConflicting),
            "{text}"
        );
    }
    // The same part twice, agreeing, is fine.
    assert_eq!(read("14 Qawl 5 183", "%m %B %d %Y"), Ok(qawl_5()));
}

#[test]
fn incomplete() {
    for (text, format) in [
        ("5 Qawl", "%-d %B"),
        ("Qawl 183", "%B %Y"),
        ("5 183", "%d %Y"),
        ("10 12 14 5", "%:V %:y %m %d"),
    ] {
        assert_eq!(
            read(text, format),
            Err(BadiDateError::TextIncomplete),
            "{text}"
        );
    }
}

#[test]
fn not_matching() {
    for (text, format, at) in [
        ("5 Qawl, 183", "%-d %B %Y", 6),
        ("5 Foo 183", "%-d %B %Y", 2),
        ("5-14-183", "%-d/%m/%Y", 1),
        ("x5 Qawl 183", "%-d %B %Y", 0),
        ("5 Qawl", "%-d %B %Y", 6),
    ] {
        assert_eq!(
            read(text, format),
            Err(BadiDateError::TextNotMatching(at)),
            "{text}"
        );
    }
}

#[test]
fn too_long() {
    assert_eq!(
        read("5 Qawl 183 B.E.", "%-d %B %Y"),
        Err(BadiDateError::TextTooLong(10))
    );
    assert_eq!(read("5 Qawl 183 B.E.", "%-d %B %Y B.E."), Ok(qawl_5()));
}

// A date not in the calendar is the same error as from NaiveBadiDate::new.
#[test]
fn out_of_range() {
    assert_eq!(
        read("20 Qawl 183", "%-d %B %Y"),
        NaiveBadiDate::new(183, BadiMonth::Qawl, 20)
    );
    assert_eq!(
        read("5 Qawl 1200", "%-d %B %Y"),
        Err(BadiDateError::DateNotSupported)
    );
    assert_eq!(
        read("5 25 183", "%d %m %Y"),
        Err(BadiDateError::MonthInvalid(25))
    );
}

// Every day of 183 BE, written with names in every form, reads back.
#[test]
fn every_day_reads_back() {
    let format = DateFormat::parse("%A (%=A) %-d %B (%=B) %Y, %:Y %:V %:K, %j").unwrap();
    for language in [langid!("en"), langid!("ar"), langid!("ja")] {
        for day in date(183, BadiMonth::Baha, 1)
            .iter_days()
            .take_while(|day| day.year() == 183)
        {
            let text = day.format_localized(&format, &language).to_string();
            assert_eq!(
                NaiveBadiDate::parse_from_str_localized(&text, &format, &language),
                Ok(day.clone()),
                "{text}"
            );
        }
    }
}

#[test]
fn date_times() {
    let format = NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME;
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str("5 Qawl 183 14:05", &format),
        Ok(qawl_5().and_time(NaiveTime::from_hms_opt(14, 5, 0).unwrap()))
    );
    let format = NaiveDateTimeFormat::parse("%-d %B %Y, %l:%M:%S%.f %p").unwrap();
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str("5 Qawl 183,  2:05:09.026 PM", &format),
        Ok(qawl_5().and_time(NaiveTime::from_hms_milli_opt(14, 5, 9, 26).unwrap()))
    );
    // No clock time in the text.
    let format = NaiveDateTimeFormat::parse("%-d %B %Y").unwrap();
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str("5 Qawl 183", &format),
        Err(BadiDateError::TextIncomplete)
    );
    // A 24-hour and a 12-hour clock that disagree.
    let format = NaiveDateTimeFormat::parse("%-d %B %Y %H %I %M %p").unwrap();
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str("5 Qawl 183 14 03 05 PM", &format),
        Err(BadiDateError::TextConflicting)
    );
    // A clock time that doesn't fit.
    let format = NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME;
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str("5 Qawl 183 x4:05", &format),
        Err(BadiDateError::TextNotMatching(11))
    );
    // Names in a chosen language.
    assert_eq!(
        badi_date::NaiveBadiDateTime::parse_from_str_localized(
            "5 قول 183 14:05",
            &format,
            &langid!("ar")
        ),
        Ok(qawl_5().and_time(NaiveTime::from_hms_opt(14, 5, 0).unwrap()))
    );
}
