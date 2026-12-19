//! Formatting dates and date-times as text (`docs/format.md`; "Formatting"
//! in `docs/design.md`).
//!
//! The examples are for 5 Qawl 183: bahai.org gives the Day of the Covenant
//! (4 Qawl) in 183 B.E. as 26 November 2026, so 5 Qawl ends on Friday
//! 27 November 2026 (Istiqlál), day 252 of the year (13 months of 19 days,
//! then 5). 183 BE is year 12 (Javáb) of Váḥid 10 of Kull-i-S͟hay’ 1
//! (A. Bolhuis, "The First Kull-i-S͟hay’ of the Bahá’í Era",
//! <https://bahai-library.com/bolhuis_kull_shay>). The time codes and their
//! outputs are chrono's (`chrono::format::strftime`).
#![cfg(feature = "unstable-format")]

use std::borrow::Cow;

use badi_date::format::{
    DateFormat, DateItem, DateName, DateNumber, DateTimeFormat, NaiveDateTimeFormat, NameForm, Pad,
};
use badi_date::{
    BadiDateError, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate, langid,
};
use chrono::{NaiveTime, TimeZone};
use chrono_tz::Tz;

fn qawl_5() -> NaiveBadiDate {
    NaiveBadiDate::new(183, BadiMonth::Qawl, 5).unwrap()
}

/// The date formatted with a format string, in English.
fn text(date: &NaiveBadiDate, format: &str) -> String {
    date.format(&DateFormat::parse(format).unwrap()).to_string()
}

#[test]
fn numbers() {
    let date = qawl_5();
    let cases = [
        ("%Y", "183"),
        ("%m", "14"),
        ("%d", "05"),
        ("%e", " 5"),
        ("%j", "252"),
        ("%u", "7"),
        ("%:K", "1"),
        ("%:V", "10"),
        ("%:y", "12"),
    ];
    for (code, expected) in cases {
        assert_eq!(text(&date, code), expected, "{code}");
    }
}

#[test]
fn padding_signs() {
    let date = qawl_5();
    let cases = [
        ("%-d", "5"),
        ("%_d", " 5"),
        ("%0e", "05"),
        ("%-e", "5"),
        ("%0Y", "183"),
        ("%_j", "252"),
        ("%-:V", "10"),
    ];
    for (code, expected) in cases {
        assert_eq!(text(&date, code), expected, "{code}");
    }
    // `%0Y` pads the year to 3 digits.
    let year_19 = NaiveBadiDate::new(19, BadiMonth::Baha, 1).unwrap();
    assert_eq!(text(&year_19, "%0Y"), "019");
    assert_eq!(text(&year_19, "%_Y"), " 19");
    assert_eq!(text(&year_19, "%Y"), "19");
}

// Ayyám-i-Há is month 00.
#[test]
fn ayyam_i_ha() {
    let date = NaiveBadiDate::new(183, BadiMonth::AyyamIHa, 1).unwrap();
    assert_eq!(text(&date, "%m"), "00");
    assert_eq!(text(&date, "%-m"), "0");
    assert_eq!(text(&date, "%B"), "Ayyám-i-Há");
}

// The first year of Kull-i-S͟hay’ 2 (362 BE) is Alif, year 1 of Váḥid 1.
#[test]
fn cycles() {
    let date = NaiveBadiDate::new(362, BadiMonth::Baha, 1).unwrap();
    assert_eq!(text(&date, "%:K %:V %:y %:Y"), "2 01 01 Alif");
    assert_eq!(text(&date, "%_:V %-:y %=:Y"), " 1 1 A");
}

#[test]
fn names_in_english() {
    let date = qawl_5();
    let cases = [
        ("%B", "Qawl"),
        ("%~B", "Qawl"),
        ("%=B", "Speech"),
        ("%A", "Istiqlál"),
        ("%~A", "Istiqlál"),
        ("%=A", "Independence"),
        ("%:Y", "Javáb"),
        ("%~:Y", "Javáb"),
        ("%=:Y", "Answer"),
    ];
    for (code, expected) in cases {
        assert_eq!(text(&date, code), expected, "{code}");
    }
}

// In Arabic the name and its meaning are the Arabic word; the
// transliteration is the same in every language.
#[test]
fn names_in_arabic() {
    let format = DateFormat::parse("%B|%~B|%=B|%A|%=:Y").unwrap();
    assert_eq!(
        qawl_5()
            .format_localized(&format, &langid!("ar"))
            .to_string(),
        "قول|Qawl|قول|استقلال|جواب"
    );
}

// A language the crate doesn't have prints the transliteration for every
// name and English for every meaning, with no error.
#[test]
fn names_in_a_language_the_crate_does_not_have() {
    let format = DateFormat::parse("%B|%=B|%A|%=A|%:Y|%=:Y").unwrap();
    assert_eq!(
        qawl_5()
            .format_localized(&format, &langid!("ja"))
            .to_string(),
        "Qawl|Speech|Istiqlál|Independence|Javáb|Answer"
    );
}

#[test]
fn shortcuts_and_text() {
    let date = qawl_5();
    assert_eq!(text(&date, "%F"), "183-14-05");
    // %F is the same as the date's plain text form.
    assert_eq!(text(&date, "%F"), date.to_string());
    assert_eq!(text(&date, "100%%"), "100%");
    assert_eq!(text(&date, "a%nb%tc"), "a\nb\tc");
    assert_eq!(
        text(&date, "%-d — %B (%=B), %Y B.E."),
        "5 — Qawl (Speech), 183 B.E."
    );
    assert_eq!(text(&date, ""), "");
    assert_eq!(text(&date, "no codes"), "no codes");
}

// Text next to text is one piece.
#[test]
fn text_is_one_piece() {
    assert_eq!(
        DateFormat::parse("a%%b%nc%d").unwrap().items(),
        [
            DateItem::Text(Cow::Borrowed("a%b\nc")),
            DateItem::Number(DateNumber::Day, Pad::Zero),
        ]
    );
}

#[test]
fn ready_made_formats() {
    let date = qawl_5();
    assert_eq!(
        date.format(&DateFormat::DAY_MONTH_YEAR).to_string(),
        "5 Qawl 183"
    );
    assert_eq!(
        date.format(&DateFormat::WEEKDAY_DAY_MONTH_YEAR).to_string(),
        "Istiqlál, 5 Qawl 183"
    );
    assert_eq!(
        date.format(&DateFormat::YEAR_MONTH_DAY).to_string(),
        "183-14-05"
    );
    // The ready-made format matches its format string.
    assert_eq!(
        DateFormat::DAY_MONTH_YEAR,
        DateFormat::parse("%-d %B %Y").unwrap()
    );
    assert_eq!(DateFormat::YEAR_MONTH_DAY, DateFormat::parse("%F").unwrap());
}

// The ready-made formats are constants.
const MINE: DateFormat = DateFormat::DAY_MONTH_YEAR;

#[test]
fn ready_made_formats_are_constants() {
    assert_eq!(qawl_5().format(MINE).to_string(), "5 Qawl 183");
}

#[test]
fn written_by_hand() {
    let format = DateFormat::new(vec![
        DateItem::Name(DateName::Weekday, NameForm::Meaning),
        DateItem::Text(Cow::Borrowed(" ")),
        DateItem::Number(DateNumber::Day, Pad::Space),
        DateItem::Text(Cow::Owned(String::from("/"))),
        DateItem::Number(DateNumber::Month, Pad::None),
    ]);
    assert_eq!(qawl_5().format(&format).to_string(), "Independence  5/14");
}

// The result works with format!, its width and alignment, and to_string,
// as chrono's does.
#[test]
fn printable() {
    let formatted = qawl_5().format(DateFormat::DAY_MONTH_YEAR);
    assert_eq!(format!("[{formatted}]"), "[5 Qawl 183]");
    assert_eq!(format!("[{formatted:>12}]"), "[  5 Qawl 183]");
    assert_eq!(format!("[{formatted:<12}]"), "[5 Qawl 183  ]");
    let date_time = qawl_5().and_time(NaiveTime::from_hms_opt(14, 5, 0).unwrap());
    let formatted = date_time.format(NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME);
    assert_eq!(format!("[{formatted:>18}]"), "[  5 Qawl 183 14:05]");
    let formatted = littleton_qawl_5().format(DateTimeFormat::DAY_MONTH_YEAR_TIME_ZONE);
    assert_eq!(format!("[{formatted:>22}]"), "[  5 Qawl 183 09:05 MST]");
}

#[test]
fn parse_errors() {
    let invalid = [
        "%b", "%h", "%a", "%y", "%C", "%U", "%W", "%V", "%G", "%w", "%D", "%x", "%v", "%Q", "%",
        "%-", "%~", "%:", "%-B", "%0A", "%_:Y", "%~d", "%=Y", "%~:V", "%:B", "%+", "%s", "%-Z",
        "%::::z", "%-z", "%:Z",
    ];
    for code in invalid {
        let error = Err(BadiDateError::FormatCodeInvalid(code.to_string()));
        let format = format!("x {code}");
        assert_eq!(DateFormat::parse(&format), error, "{code}");
        assert_eq!(
            NaiveDateTimeFormat::parse(&format).map(|_| ()),
            error.clone().map(|_: DateFormat| ()),
            "{code}"
        );
        assert_eq!(
            DateTimeFormat::parse(&format).map(|_| ()),
            error.map(|_: DateFormat| ()),
            "{code}"
        );
    }
    // The first bad code is reported.
    assert_eq!(
        DateFormat::parse("%d %b %y"),
        Err(BadiDateError::FormatCodeInvalid("%b".to_string()))
    );
    // Parsing also works through `str::parse`.
    assert_eq!(
        "%y".parse::<DateFormat>(),
        Err(BadiDateError::FormatCodeInvalid("%y".to_string()))
    );
}

// A time code can't go into a date's format; both date-time formats take it.
#[test]
fn time_code_in_a_date_format() {
    for code in [
        "%H", "%k", "%I", "%l", "%P", "%p", "%M", "%S", "%f", "%.f", "%.3f", "%R", "%T", "%-H",
    ] {
        assert_eq!(
            DateFormat::parse(&format!("%d {code}")),
            Err(BadiDateError::FormatTimeCodeInDate(code.to_string())),
            "{code}"
        );
        assert!(NaiveDateTimeFormat::parse(code).is_ok(), "{code}");
        assert!(DateTimeFormat::parse(code).is_ok(), "{code}");
    }
}

// A zone code can't go into a date's or a naive date-time's format, which
// have no time zone; a BadiDateTime's format takes it.
#[test]
fn zone_code_without_a_zone() {
    for code in ["%Z", "%z", "%:z", "%::z", "%:::z"] {
        let error = BadiDateError::FormatZoneCodeWithoutZone(code.to_string());
        assert_eq!(
            DateFormat::parse(&format!("%d {code}")),
            Err(error.clone()),
            "{code}"
        );
        assert_eq!(
            NaiveDateTimeFormat::parse(&format!("%H {code}")),
            Err(error),
            "{code}"
        );
        assert!(DateTimeFormat::parse(code).is_ok(), "{code}");
    }
}

#[test]
fn date_time_codes() {
    let time = NaiveTime::from_hms_nano_opt(14, 5, 9, 26_490_000).unwrap();
    let date_time = qawl_5().and_time(time);
    let cases = [
        ("%H", "14"),
        ("%k", "14"),
        ("%I", "02"),
        ("%l", " 2"),
        ("%-I", "2"),
        ("%P", "pm"),
        ("%p", "PM"),
        ("%M", "05"),
        ("%S", "09"),
        ("%f", "026490000"),
        ("%.f", ".026490"),
        ("%.3f", ".026"),
        ("%.6f", ".026490"),
        ("%.9f", ".026490000"),
        ("%R", "14:05"),
        ("%T", "14:05:09"),
        ("%-d %B %Y, %l:%M %p", "5 Qawl 183,  2:05 PM"),
    ];
    for (code, expected) in cases {
        let format = NaiveDateTimeFormat::parse(code).unwrap();
        assert_eq!(date_time.format(&format).to_string(), expected, "{code}");
        // The time codes print as chrono prints them.
        if !code.contains('B') {
            assert_eq!(time.format(code).to_string(), expected, "{code}");
        }
    }
    let morning = qawl_5().and_time(NaiveTime::from_hms_opt(0, 7, 0).unwrap());
    let format = NaiveDateTimeFormat::parse("%k|%I|%P").unwrap();
    assert_eq!(morning.format(&format).to_string(), " 0|12|am");
}

// A date's format works as a date-time's, and a naive date-time's as a
// BadiDateTime's.
#[test]
fn smaller_formats_in_larger_ones() {
    let date_time = qawl_5().and_time(NaiveTime::from_hms_opt(14, 5, 0).unwrap());
    let format = NaiveDateTimeFormat::from(DateFormat::DAY_MONTH_YEAR);
    assert_eq!(date_time.format(&format).to_string(), "5 Qawl 183");
    assert_eq!(
        date_time
            .format(NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME)
            .to_string(),
        "5 Qawl 183 14:05"
    );
    let badi = littleton_qawl_5();
    let format = DateTimeFormat::from(DateFormat::DAY_MONTH_YEAR);
    assert_eq!(badi.format(&format).to_string(), "5 Qawl 183");
    let format = DateTimeFormat::from(NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME);
    assert_eq!(badi.format(&format).to_string(), "5 Qawl 183 09:05");
}

/// 9:05 on Friday 27 November 2026 in Littleton, Colorado: 5 Qawl 183, on
/// Mountain Standard Time, 7 hours behind UTC.
fn littleton_qawl_5() -> BadiDateTime {
    let denver: Tz = "America/Denver".parse().unwrap();
    let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), denver);
    let moment = denver.with_ymd_and_hms(2026, 11, 27, 9, 5, 0).unwrap();
    BadiDateTime::at(moment, littleton).unwrap()
}

// A BadiDateTime prints its date, the clock time at its location and its
// time zone.
#[test]
fn badi_date_time() {
    let badi = littleton_qawl_5();
    let format = DateTimeFormat::parse("%A %-d %B %Y %H:%M %Z").unwrap();
    assert_eq!(
        badi.format(&format).to_string(),
        "Istiqlál 5 Qawl 183 09:05 MST"
    );
    assert_eq!(
        badi.format_localized(&format, &langid!("ar")).to_string(),
        "استقلال 5 قول 183 09:05 MST"
    );
    assert_eq!(
        badi.format(DateTimeFormat::DAY_MONTH_YEAR_TIME_ZONE)
            .to_string(),
        "5 Qawl 183 09:05 MST"
    );
}

// The zone codes print as chrono prints them for the same moment.
#[test]
fn zone_codes() {
    let badi = littleton_qawl_5();
    let cases = [
        ("%Z", "MST"),
        ("%z", "-0700"),
        ("%:z", "-07:00"),
        ("%::z", "-07:00:00"),
        ("%:::z", "-07"),
        ("%H:%M%:z", "09:05-07:00"),
    ];
    for (code, expected) in cases {
        let format = DateTimeFormat::parse(code).unwrap();
        assert_eq!(badi.format(&format).to_string(), expected, "{code}");
        assert_eq!(badi.datetime().format(code).to_string(), expected, "{code}");
    }
}
