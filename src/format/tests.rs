use crate::test_support::{TimeTestExt as _, TimeZoneTestExt as _};
use jiff::civil::Time;
// Formatting dates and date-times as text (`docs/format.md`; "Formatting"
// in `docs/design.md`).
//
// The examples are for 5 Qawl 183: bahai.org gives the Day of the Covenant
// (4 Qawl) in 183 B.E. as 26 November 2026, so 5 Qawl ends on Friday
// 27 November 2026 (Istiqlál), day 252 of the year (13 months of 19 days,
// then 5). 183 BE is year 12 (Javáb) of Váḥid 10 of Kull-i-S͟hay’ 1
// (A. Bolhuis, "The First Kull-i-S͟hay’ of the Bahá’í Era",
// <https://bahai-library.com/bolhuis_kull_shay>). The time codes and their
// outputs are chrono's (`chrono::format::strftime`).

use std::borrow::Cow;

use crate::format::{
    DateFormat, DateItem, DateName, DateNumber, DateTimeFormat, MomentFormat, NameForm, Pad,
};
use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates,
    Location, langid,
};

fn qawl_5() -> BadiDate {
    BadiDate::new(183, BadiMonth::Qawl, 5).unwrap()
}

/// The date formatted with a format string, in English.
fn text(date: &BadiDate, format: &str) -> String {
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
    let year_19 = BadiDate::new(19, BadiMonth::Baha, 1).unwrap();
    assert_eq!(text(&year_19, "%0Y"), "019");
    assert_eq!(text(&year_19, "%_Y"), " 19");
    assert_eq!(text(&year_19, "%Y"), "19");
}

// Ayyám-i-Há is month 00.
#[test]
fn ayyam_i_ha() {
    let date = BadiDate::new(183, BadiMonth::AyyamIHa, 1).unwrap();
    assert_eq!(text(&date, "%m"), "00");
    assert_eq!(text(&date, "%-m"), "0");
    assert_eq!(text(&date, "%B"), "Ayyám-i-Há");
}

// The first year of Kull-i-S͟hay’ 2 (362 BE) is Alif, year 1 of Váḥid 1.
#[test]
fn cycles() {
    let date = BadiDate::new(362, BadiMonth::Baha, 1).unwrap();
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
    let date_time = qawl_5().and_time(Time::from_hms_opt(14, 5, 0).unwrap());
    let formatted = date_time.format(DateTimeFormat::DAY_MONTH_YEAR_TIME);
    assert_eq!(format!("[{formatted:>18}]"), "[  5 Qawl 183 14:05]");
    let formatted = littleton_qawl_5().format(MomentFormat::DAY_MONTH_YEAR_TIME_ZONE);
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
        let format = format!("x {code}");
        for parsed in [
            DateFormat::parse(&format).map(|_| ()),
            DateTimeFormat::parse(&format).map(|_| ()),
            MomentFormat::parse(&format).map(|_| ()),
        ] {
            assert!(
                matches!(parsed, Err(BadiDateError::FormatCodeInvalid(actual)) if actual == code),
                "{code}"
            );
        }
    }
    // The first bad code is reported.
    assert!(matches!(
        DateFormat::parse("%d %b %y"),
        Err(BadiDateError::FormatCodeInvalid(code)) if code == "%b"
    ));
    // Parsing also works through `str::parse`.
    assert!(matches!(
        "%y".parse::<DateFormat>(),
        Err(BadiDateError::FormatCodeInvalid(code)) if code == "%y"
    ));
}

// A time code can't go into a date's format; both date-time formats take it.
#[test]
fn time_code_in_a_date_format() {
    for code in [
        "%H", "%k", "%I", "%l", "%P", "%p", "%M", "%S", "%f", "%.f", "%.3f", "%R", "%T", "%-H",
    ] {
        assert!(
            matches!(
                DateFormat::parse(&format!("%d {code}")),
                Err(BadiDateError::FormatTimeCodeInDate(actual)) if actual == code
            ),
            "{code}"
        );
        assert!(DateTimeFormat::parse(code).is_ok(), "{code}");
        assert!(MomentFormat::parse(code).is_ok(), "{code}");
    }
}

// A zone code can't go into a date's or a wall-clock date-time's format, which
// have no time zone; a BadiMoment's format takes it.
#[test]
fn zone_code_without_a_zone() {
    for code in ["%Z", "%z", "%:z", "%::z", "%:::z"] {
        for parsed in [
            DateFormat::parse(&format!("%d {code}")).map(|_| ()),
            DateTimeFormat::parse(&format!("%H {code}")).map(|_| ()),
        ] {
            assert!(
                matches!(parsed, Err(BadiDateError::FormatZoneCodeWithoutZone(actual)) if actual == code),
                "{code}"
            );
        }
        assert!(MomentFormat::parse(code).is_ok(), "{code}");
    }
}

#[test]
fn date_time_codes() {
    let time = Time::from_hms_nano_opt(14, 5, 9, 26_490_000).unwrap();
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
        let format = DateTimeFormat::parse(code).unwrap();
        assert_eq!(date_time.format(&format).to_string(), expected, "{code}");
    }
    let morning = qawl_5().and_time(Time::from_hms_opt(0, 7, 0).unwrap());
    let format = DateTimeFormat::parse("%k|%I|%P").unwrap();
    assert_eq!(morning.format(&format).to_string(), " 0|12|am");
}

// Parsing for a smaller format keeps exactly the pieces it can hold: no
// date or time piece is dropped or changed when that format is widened.
#[test]
fn parsing_a_smaller_format_keeps_every_piece() {
    for format in [
        "%Y %m %d %e %j %u %:K %:V %:y",
        "%A %B %:Y %~A %~B %~:Y %=A %=B %=:Y",
        "%F 100%% a%nb%tc",
    ] {
        let smaller = DateFormat::parse(format).unwrap();
        let larger = MomentFormat::parse(format).unwrap();
        assert_eq!(MomentFormat::from(smaller).items(), larger.items());
    }
    for format in [
        "%F %H %k %I %l %M %S %f %P %p",
        "%A %-d %B %Y, %l:%M:%S %p %.f %.3f %.6f %.9f %R %T",
    ] {
        let smaller = DateTimeFormat::parse(format).unwrap();
        let larger = MomentFormat::parse(format).unwrap();
        assert_eq!(MomentFormat::from(smaller).items(), larger.items());
    }
}

// A date's format works as a date-time's, and a wall-clock date-time's as a
// BadiMoment's.
#[test]
fn smaller_formats_in_larger_ones() {
    let date_time = qawl_5().and_time(Time::from_hms_opt(14, 5, 0).unwrap());
    let format = DateTimeFormat::from(DateFormat::DAY_MONTH_YEAR);
    assert_eq!(date_time.format(&format).to_string(), "5 Qawl 183");
    assert_eq!(
        date_time
            .format(DateTimeFormat::DAY_MONTH_YEAR_TIME)
            .to_string(),
        "5 Qawl 183 14:05"
    );
    let badi = littleton_qawl_5();
    let format = MomentFormat::from(DateFormat::DAY_MONTH_YEAR);
    assert_eq!(badi.format(&format).to_string(), "5 Qawl 183");
    let format = MomentFormat::from(DateTimeFormat::DAY_MONTH_YEAR_TIME);
    assert_eq!(badi.format(&format).to_string(), "5 Qawl 183 09:05");
}

/// 9:05 on Friday 27 November 2026 in Littleton, Colorado: 5 Qawl 183, on
/// Mountain Standard Time, 7 hours behind UTC.
fn littleton_qawl_5() -> BadiMoment {
    let denver = jiff::tz::get!("America/Denver");
    let littleton = Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        denver.clone(),
    );
    let moment = denver.at_ymd_hms(2026, 11, 27, 9, 5, 0).unwrap();
    BadiMoment::at(moment, &littleton).unwrap()
}

// A BadiMoment prints its date, the clock time at its location and its
// time zone.
#[test]
fn badi_date_time() {
    let badi = littleton_qawl_5();
    let format = MomentFormat::parse("%A %-d %B %Y %H:%M %Z").unwrap();
    assert_eq!(
        badi.format(&format).to_string(),
        "Istiqlál 5 Qawl 183 09:05 MST"
    );
    assert_eq!(
        badi.format_localized(&format, &langid!("ar")).to_string(),
        "استقلال 5 قول 183 09:05 MST"
    );
    assert_eq!(
        badi.format(MomentFormat::DAY_MONTH_YEAR_TIME_ZONE)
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
        let format = MomentFormat::parse(code).unwrap();
        assert_eq!(badi.format(&format).to_string(), expected, "{code}");
        assert_eq!(
            badi.zoned().clone().strftime(code).to_string(),
            expected,
            "{code}"
        );
    }
}

// Offsets that are not whole hours, as chrono 0.4.46 prints them: minutes
// rounded to the nearest, `%:::z` the hours alone. Ṭihrán was at
// UTC+3:25:44 in 1900 and Denver at UTC−6:59:56 in 1850 (IANA, `asia` and
// `northamerica`); Kolkata is at UTC+5:30.
#[test]
fn zone_codes_of_offsets_with_minutes_and_seconds() {
    for (name, moment, expected) in [
        (
            "Asia/Tehran",
            "1900-01-01T12:00:00Z",
            ["+0326", "+03:26", "+03:25:44", "+03"],
        ),
        (
            "America/Denver",
            "1850-01-01T12:00:00Z",
            ["-0700", "-07:00", "-06:59:56", "-06"],
        ),
        (
            "Asia/Kolkata",
            "2026-01-01T12:00:00Z",
            ["+0530", "+05:30", "+05:30:00", "+05"],
        ),
        (
            "Africa/Nairobi",
            "2026-01-01T12:00:00Z",
            ["+0300", "+03:00", "+03:00:00", "+03"],
        ),
        (
            "America/St_Johns",
            "2026-01-01T12:00:00Z",
            ["-0330", "-03:30", "-03:30:00", "-03"],
        ),
    ] {
        let zone = jiff::tz::TimeZone::get(name).unwrap();
        let location = Location::approximate_from_time_zone(zone).unwrap();
        let moment: jiff::Timestamp = moment.parse().unwrap();
        let badi = BadiMoment::at(moment, &location).unwrap();
        for (code, expected) in ["%z", "%:z", "%::z", "%:::z"].into_iter().zip(expected) {
            let format = MomentFormat::parse(code).unwrap();
            assert_eq!(badi.format(&format).to_string(), expected, "{name} {code}");
        }
    }
}

// Formatting at the edges ("Formatting" and "Reading dates from text" in
// `docs/design.md`, codes in `docs/format.md`): every day of the World
// Centre table and the year after printed and read back, the first and
// last supported years, a leap second, and text around the codes.
//
// Cycles: 1155 BE is 1154 years after 1 BE, 3 × 361 + 71, so Kull-i-S͟hay’
// 4; 71 = 3 × 19 + 14, so Váḥid 4, year 15, Vidád (A. Bolhuis, "The First
// Kull-i-S͟hay’ of the Bahá’í Era",
// <https://bahai-library.com/bolhuis_kull_shay>).

fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
    BadiDate::new(year, month, day).unwrap()
}

fn show(day: &BadiDate, format: &str) -> String {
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
        assert_eq!(plain.parse::<BadiDate>().unwrap(), day, "{plain}");
        for format in &formats {
            let text = day.format(format).to_string();
            assert_eq!(
                BadiDate::parse_from_str(&text, format).unwrap(),
                day,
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
    assert_eq!("1155-19-19".parse::<BadiDate>().unwrap(), last);
    assert!(matches!(
        "1156-01-01".parse::<BadiDate>(),
        Err(BadiDateError::DateNotSupported)
    ));
    assert!(matches!(
        "000-19-19".parse::<BadiDate>(),
        Err(BadiDateError::DateNotSupported)
    ));
}

// The fifth day of Ayyám-i-Há, which only some years have.
#[test]
fn the_fifth_day_of_ayyamiha() {
    let fifth = date(174, BadiMonth::AyyamIHa, 5);
    assert_eq!(show(&fifth, "%F %B"), "174-00-05 Ayyám-i-Há");
    assert_eq!("174-00-05".parse::<BadiDate>().unwrap(), fifth);
    assert!(matches!(
        "173-00-05".parse::<BadiDate>(),
        Err(BadiDateError::DayInvalid {
            month: BadiMonth::AyyamIHa,
            day: 5,
            days_in_month: 4
        })
    ));
}

// Second 60 is read as 59, as Jiff reads it; 61 is not a second.
#[test]
fn a_leap_second() {
    let format = DateTimeFormat::parse("%F %H:%M:%S%.3f").unwrap();
    let read = |text| BadiDateTime::parse_from_str(text, &format);
    assert_eq!(
        read("183-01-01 23:59:60.500").unwrap(),
        read("183-01-01 23:59:59.500").unwrap()
    );
    assert!(read("183-01-01 23:59:61.500").is_err());
}

// Text around the codes is kept as it is: emoji, right-to-left marks,
// Persian digits.
#[test]
fn text_around_the_codes() {
    let day = date(183, BadiMonth::Qawl, 5);
    assert_eq!(show(&day, "📅 %F \u{200f}۱۸۳"), "📅 183-14-05 \u{200f}۱۸۳");
    assert_eq!(show(&day, ""), "");
    assert!(matches!(
        BadiDate::parse_from_str("", &DateFormat::parse("").unwrap()),
        Err(BadiDateError::TextIncomplete)
    ));
}

// Formats read from text with `parse()`, as with `DateFormat`.
#[test]
fn formats_from_str() {
    let naive: DateTimeFormat = "%F %H:%M".parse().unwrap();
    assert_eq!(naive, DateTimeFormat::parse("%F %H:%M").unwrap());
    let zoned: MomentFormat = "%F %H:%M %Z".parse().unwrap();
    assert_eq!(zoned, MomentFormat::parse("%F %H:%M %Z").unwrap());
    assert!(matches!(
        "%.4f".parse::<DateTimeFormat>(),
        Err(BadiDateError::FormatCodeInvalid(code)) if code == "%.4f"
    ));
}

// The year written out, and again as its whole cycle, must agree: 1 10 11
// is 182 BE.
#[test]
fn the_year_and_its_cycle_disagree() {
    let format = DateFormat::parse("%Y %:K %:V %:y %m %d").unwrap();
    assert!(matches!(
        BadiDate::parse_from_str("183 1 10 11 14 05", &format),
        Err(BadiDateError::TextConflicting)
    ));
    assert_eq!(
        BadiDate::parse_from_str("183 1 10 12 14 05", &format).unwrap(),
        date(183, BadiMonth::Qawl, 5)
    );
}

// Text left over after a date time's format.
#[test]
fn a_date_time_with_text_left_over() {
    let format = DateTimeFormat::DAY_MONTH_YEAR_TIME;
    assert!(matches!(
        BadiDateTime::parse_from_str("5 Qawl 183 14:05 extra", &format),
        Err(BadiDateError::TextTooLong(16))
    ));
}
