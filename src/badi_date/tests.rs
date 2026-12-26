use std::assert_matches;

use crate::test_support::DateTestExt as _;
use jiff::{SignedDuration, ToSpan, civil::Date};

use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiMonth, BadiWeekday,
    test_support::{date, date_numbered as month, official_years},
};

// No last supported year, so years go
// past 255.
#[test]
fn year_is_u16() {
    let year: u16 = date(183, BadiMonth::Baha, 1).year();
    assert_eq!(year, 183);
}

// Confirmed by the World Centre table up to 221 BE;
// later years are calculated and unconfirmed.
#[test]
fn confirmed_up_to_221() {
    assert!(date(1, BadiMonth::Baha, 1).is_confirmed());
    assert!(date(221, BadiMonth::Ala, 19).is_confirmed());
    assert!(!date(222, BadiMonth::Baha, 1).is_confirmed());
    assert!(!date(1155, BadiMonth::Ala, 19).is_confirmed());
}

// 1155 BE is the last year; nothing after it.
#[test]
fn last_supported_year_is_1155() {
    assert_matches!(BadiDate::new(1155, BadiMonth::AyyamIHa, 1), Ok(_));
    assert_matches!(
        BadiDate::new(1156, BadiMonth::Baha, 1),
        Err(crate::BadiDateError::DateNotSupported)
    );
}

// `naw_ruz` and `ayyamiha` against every year of the World Centre table.
#[test]
fn naw_ruz_and_ayyamiha_of_a_year() {
    for official in official_years() {
        let year = official.year;
        let naw_ruz = BadiDate::naw_ruz(year).unwrap();
        assert_eq!(Date::from(naw_ruz), official.naw_ruz, "{year}");
        let length = (official.ayyamiha_end - official.ayyamiha_start).get_days() + 1;
        for (day, gregorian) in (1..=length as u16).zip(official.ayyamiha_start.iter_days()) {
            let date = BadiDate::ayyamiha(year, day).unwrap();
            assert_eq!(Date::from(date), gregorian, "{year} {day}");
        }
        assert_matches!(
            BadiDate::ayyamiha(year, length as u16 + 1),
            Err(BadiDateError::DayInvalid { .. })
        );
    }
    for year in [0, 1156] {
        assert_matches!(
            BadiDate::naw_ruz(year),
            Err(BadiDateError::DateNotSupported)
        );
        assert_matches!(
            BadiDate::ayyamiha(year, 1),
            Err(BadiDateError::DateNotSupported)
        );
    }
}

#[test]
fn equal_when_same_date() {
    assert_eq!(
        date(183, BadiMonth::Azamat, 8),
        date(183, BadiMonth::Azamat, 8)
    );
    assert_ne!(
        date(183, BadiMonth::Azamat, 8),
        date(183, BadiMonth::Azamat, 9)
    );
}

#[test]
fn ordered_by_year_then_month_then_day() {
    assert!(date(182, BadiMonth::Ala, 19) < date(183, BadiMonth::Baha, 1));
    assert!(date(183, BadiMonth::Jalal, 19) < date(183, BadiMonth::Jamal, 1));
    assert!(date(183, BadiMonth::Jamal, 1) < date(183, BadiMonth::Jamal, 2));
}

#[test]
fn ayyam_i_ha_between_mulk_and_ala() {
    let mulk = date(183, BadiMonth::Mulk, 19);
    let ayyam_i_ha = date(183, BadiMonth::AyyamIHa, 1);
    let ala = date(183, BadiMonth::Ala, 1);
    assert!(mulk < ayyam_i_ha);
    assert!(ayyam_i_ha < ala);
}

// The builders at their edges, as chrono's `test_date_with_fields`. Ayyám-i-Há
// has 5 days in 182 and 187 BE and 4 in 183 BE (World Centre table), so 182
// and 187 have 366 days and 183 has 365.
#[test]
fn with_fields_at_their_edges() {
    let ayyamiha = BadiMonth::AyyamIHa;
    let d = date(182, ayyamiha, 5);
    assert_matches!(d.with_year(183), Err(BadiDateError::DayInvalid { .. }));
    assert_eq!(d.with_year(187).unwrap(), date(187, ayyamiha, 5));
    assert_eq!(d.with_year(182).unwrap(), d);
    assert_matches!(d.with_year(0), Err(BadiDateError::DateNotSupported));
    assert_matches!(d.with_year(1156), Err(BadiDateError::DateNotSupported));
    assert_matches!(d.with_year(u16::MAX), Err(BadiDateError::DateNotSupported));

    assert_matches!(d.with_day(0), Err(BadiDateError::DayInvalid { .. }));
    assert_eq!(d.with_day(1).unwrap(), date(182, ayyamiha, 1));
    assert_matches!(d.with_day(6), Err(BadiDateError::DayInvalid { .. }));
    assert_matches!(d.with_day(u16::MAX), Err(BadiDateError::DayInvalid { .. }));
    assert_matches!(
        date(183, ayyamiha, 1).with_day(5),
        Err(BadiDateError::DayInvalid { .. })
    );

    assert_eq!(
        d.with_month(BadiMonth::Baha).unwrap(),
        date(182, BadiMonth::Baha, 5)
    );
    let mulk_19 = date(183, BadiMonth::Mulk, 19);
    assert_matches!(
        mulk_19.with_month(ayyamiha),
        Err(BadiDateError::DayInvalid { .. })
    );
    assert_eq!(
        mulk_19.with_month(BadiMonth::Ala).unwrap(),
        date(183, BadiMonth::Ala, 19)
    );

    assert_eq!(
        d.with_day_of_year(182, 1).unwrap(),
        date(182, BadiMonth::Baha, 1)
    );
    assert_eq!(
        d.with_day_of_year(182, 342).unwrap(),
        date(182, BadiMonth::Mulk, 19)
    );
    assert_eq!(
        d.with_day_of_year(182, 343).unwrap(),
        date(182, ayyamiha, 1)
    );
    assert_eq!(
        d.with_day_of_year(182, 366).unwrap(),
        date(182, BadiMonth::Ala, 19)
    );
    assert_eq!(
        d.with_day_of_year(183, 365).unwrap(),
        date(183, BadiMonth::Ala, 19)
    );
    assert_matches!(
        d.with_day_of_year(183, 366),
        Err(BadiDateError::DayOfYearInvalid { .. })
    );
    assert_matches!(
        d.with_day_of_year(182, 367),
        Err(BadiDateError::DayOfYearInvalid { .. })
    );
    assert_matches!(
        d.with_day_of_year(182, 0),
        Err(BadiDateError::DayOfYearInvalid { .. })
    );
    assert_matches!(
        d.with_day_of_year(182, u16::MAX),
        Err(BadiDateError::DayOfYearInvalid { .. })
    );
}

// `BadiDate` to and from a Gregorian `Date`:
// a Badí‘ date maps to the Gregorian day it ends on.

fn gregorian(text: &str) -> Date {
    text.parse().unwrap()
}

/// `badi` ends on `day`, both ways.
fn check(badi: BadiDate, day: Date) {
    assert_eq!(Date::from(badi), day, "{badi:?}");
    assert_eq!(BadiDate::try_from(day).unwrap(), badi, "{day}");
}

// Naw-Rúz 183 is 21 March 2026. Before 172 BE, 21 March.
#[test]
fn naw_ruz() {
    check(date(183, BadiMonth::Baha, 1), gregorian("2026-03-21"));
    check(date(1, BadiMonth::Baha, 1), gregorian("1844-03-21"));
    check(date(171, BadiMonth::Baha, 1), gregorian("2014-03-21"));
}

// Naw-Rúz and the first and last days of Ayyám-i-Há in the World Centre
// table, 172–221 BE.
#[test]
fn matches_the_world_centre_table() {
    for official in official_years() {
        let year = official.year;
        let ayyamiha_days = BadiMonth::AyyamIHa.number_of_days(year).unwrap();
        check(date(year, BadiMonth::Baha, 1), official.naw_ruz);
        check(date(year, BadiMonth::AyyamIHa, 1), official.ayyamiha_start);
        check(
            date(year, BadiMonth::AyyamIHa, ayyamiha_days),
            official.ayyamiha_end,
        );
    }
}

// Naw-Rúz of a year as a Gregorian date: the World Centre table for
// 172–221 BE, 21 March before 172 BE, and 20 March 2999 for 1156 BE, which
// ends the last supported year.
#[test]
fn naw_ruz_of_a_year() {
    use crate::badi_year::naw_ruz;
    for official in official_years() {
        assert_eq!(
            naw_ruz(official.year).unwrap(),
            official.naw_ruz,
            "{}",
            official.year
        );
    }
    assert_eq!(naw_ruz(1).unwrap(), gregorian("1844-03-21"));
    assert_eq!(naw_ruz(171).unwrap(), gregorian("2014-03-21"));
    assert_eq!(naw_ruz(1156).unwrap(), gregorian("2999-03-20"));
    assert_matches!(naw_ruz(0), Err(BadiDateError::DateNotSupported));
    assert_matches!(naw_ruz(1157), Err(BadiDateError::DateNotSupported));
}

// Edge cases, each answer written out. World Centre table for 172–221 BE;
// before 172 BE, Naw-Rúz on 21 March and 5 days of Ayyám-i-Há when that
// February has 29 days.

// A Gregorian leap day in a 4-day Ayyám-i-Há: Ayyám-i-Há ends on 29 February.
#[test]
fn leap_day_ends_a_four_day_ayyamiha() {
    check(BadiDate::ayyamiha(172, 1).unwrap(), gregorian("2016-02-26"));
    check(BadiDate::ayyamiha(172, 4).unwrap(), gregorian("2016-02-29"));
    check(month(172, 19, 1), gregorian("2016-03-01"));
    check(BadiDate::ayyamiha(180, 4).unwrap(), gregorian("2024-02-29"));
    check(month(180, 19, 1), gregorian("2024-03-01"));
    check(month(180, 19, 19), gregorian("2024-03-19"));
    check(month(181, 1, 1), gregorian("2024-03-20"));
}

// A 5-day Ayyám-i-Há with no Gregorian leap day: it runs into March.
#[test]
fn five_day_ayyamiha_in_a_common_year() {
    check(month(174, 18, 19), gregorian("2018-02-24"));
    check(BadiDate::ayyamiha(174, 1).unwrap(), gregorian("2018-02-25"));
    check(BadiDate::ayyamiha(174, 4).unwrap(), gregorian("2018-02-28"));
    check(BadiDate::ayyamiha(174, 5).unwrap(), gregorian("2018-03-01"));
    check(month(174, 19, 1), gregorian("2018-03-02"));
}

// Naw-Rúz on 20 March: the year before ends on 19 March.
#[test]
fn naw_ruz_on_20_march() {
    check(month(172, 19, 19), gregorian("2016-03-19"));
    check(month(173, 1, 1), gregorian("2016-03-20"));
    check(month(173, 1, 2), gregorian("2016-03-21"));
}

// Where the fixed dates end and the World Centre table begins.
#[test]
fn from_171_to_172() {
    check(BadiDate::ayyamiha(171, 1).unwrap(), gregorian("2015-02-26"));
    check(BadiDate::ayyamiha(171, 4).unwrap(), gregorian("2015-03-01"));
    check(month(171, 19, 19), gregorian("2015-03-20"));
    check(month(172, 1, 1), gregorian("2015-03-21"));
}

// Before 172 BE: 1900 is not a Gregorian leap year (4 days), 2000 and 1848
// are (5 days).
#[test]
fn century_years_before_172() {
    check(BadiDate::ayyamiha(56, 1).unwrap(), gregorian("1900-02-26"));
    check(BadiDate::ayyamiha(56, 4).unwrap(), gregorian("1900-03-01"));
    check(month(56, 19, 1), gregorian("1900-03-02"));
    check(BadiDate::ayyamiha(156, 4).unwrap(), gregorian("2000-02-29"));
    check(BadiDate::ayyamiha(156, 5).unwrap(), gregorian("2000-03-01"));
    check(month(156, 19, 1), gregorian("2000-03-02"));
    check(BadiDate::ayyamiha(4, 5).unwrap(), gregorian("1848-03-01"));
    check(month(4, 19, 19), gregorian("1848-03-20"));
}

// Month boundaries inside a year, and the day before Ayyám-i-Há.
#[test]
fn month_boundaries() {
    check(month(183, 1, 19), gregorian("2026-04-08"));
    check(month(183, 2, 1), gregorian("2026-04-09"));
    check(month(183, 18, 19), gregorian("2027-02-25"));
    check(BadiDate::ayyamiha(183, 1).unwrap(), gregorian("2027-02-26"));
}

// The first and last supported days: Naw-Rúz 1156 is
// 20 March 2999 in the year table.
#[test]
fn first_and_last_supported_days() {
    check(month(1, 1, 1), gregorian("1844-03-21"));
    check(month(1155, 1, 1), gregorian("2998-03-20"));
    check(month(1155, 19, 19), gregorian("2999-03-19"));
    assert_matches!(
        BadiDate::try_from(gregorian("2999-03-20")),
        Err(BadiDateError::DateNotSupported)
    );
}

// Converting, then adding days, is the same as adding days, then converting.
#[test]
fn conversion_agrees_with_adding_days() {
    for start in [
        month(171, 18, 10),
        BadiDate::ayyamiha(174, 5).unwrap(),
        month(500, 1, 1),
    ] {
        let day = Date::from(start);
        for days in [-800, -366, -365, -5, -1, 1, 4, 5, 365, 366, 800] {
            let expected = day
                .checked_add(SignedDuration::from_hours(24 * days))
                .unwrap();
            assert_eq!(
                Date::from(start.checked_add((days as i32).days()).unwrap()),
                expected,
                "{start:?} + {days}"
            );
        }
    }
}

// Every valid Badí‘ date, built with `new` and listed in Badí‘ order,
// converts to the next Gregorian day: there are no gaps, no repeats, and no
// date that fails to convert.
#[test]
fn every_valid_date_converts() {
    let months = (1..=18)
        .map(|number| BadiMonth::try_from(number).unwrap())
        .chain([BadiMonth::AyyamIHa, BadiMonth::Ala]);
    let months: Vec<BadiMonth> = months.collect();
    let mut expected = gregorian("1844-03-21");
    let mut count = 0;
    for year in 1..=1155 {
        for &month in &months {
            for day in 1..=19 {
                let Ok(badi) = BadiDate::new(year, month, day) else {
                    continue;
                };
                assert_eq!(Date::from(badi), expected, "{year} {month:?} {day}");
                expected += crate::test_support::days(1);
                count += 1;
            }
        }
    }
    assert_eq!(expected, gregorian("2999-03-20"));
    assert_eq!(
        count,
        (gregorian("2999-03-20") - gregorian("1844-03-21")).get_days()
    );
}

// Every day of the supported range, one Gregorian day after another, is one
// Badí‘ day after another.
#[test]
fn every_day_both_ways() {
    let mut badi = date(1, BadiMonth::Baha, 1);
    let mut day = gregorian("1844-03-21");
    loop {
        check(badi, day);
        let Ok(next) = badi.checked_add(1.day()) else {
            break;
        };
        badi = next;
        day += crate::test_support::days(1);
    }
    assert_eq!(badi, date(1155, BadiMonth::Ala, 19));
}

// Outside 1–1155 BE, `DateNotSupported`.
#[test]
fn outside_the_range_is_err() {
    let last = Date::from(date(1155, BadiMonth::Ala, 19));
    for day in [
        gregorian("1844-03-20"),
        last + crate::test_support::days(1),
        Date::MIN,
        Date::MAX,
    ] {
        assert_matches!(
            BadiDate::try_from(day),
            Err(BadiDateError::DateNotSupported),
            "{day}"
        );
    }
}

// Chrono's years are wider than Jiff's i16 years. In particular, these years
// would wrap to 2063 and 1983 if cast to i16, landing inside the supported
// Gregorian range instead of returning an error.
#[cfg(feature = "chrono-compat")]
#[test]
fn chrono_years_outside_jiff_are_not_wrapped() {
    for day in [
        chrono::NaiveDate::from_ymd_opt(67_599, 3, 21).unwrap(),
        chrono::NaiveDate::from_ymd_opt(-63_553, 3, 21).unwrap(),
        // These fit in an i16, but Jiff's years end at 9999.
        chrono::NaiveDate::from_ymd_opt(20_000, 3, 21).unwrap(),
        chrono::NaiveDate::from_ymd_opt(-20_000, 3, 21).unwrap(),
        chrono::NaiveDate::MIN,
        chrono::NaiveDate::MAX,
    ] {
        assert_matches!(
            BadiDate::try_from(day),
            Err(BadiDateError::DateNotSupported),
            "{day}"
        );
    }
}

// Walking through days, like chrono's `Date::iter_days`: each step is
// the next Gregorian day, checked against chrono's own walk.

// Across a month end, Ayyám-i-Há, the start of ‘Alá’, Naw-Rúz and a leap
// day: the Badí‘ walk and chrono's walk land on the same days.
#[test]
fn follows_the_gregorian_days() {
    for start in [
        date(183, BadiMonth::Mulk, 17),
        date(180, BadiMonth::AyyamIHa, 3),
        date(182, BadiMonth::Ala, 15),
        date(1, BadiMonth::Baha, 1),
    ] {
        let gregorian = Date::from(start).iter_days().take(40);
        let badi = start.iter_days().take(40).map(Date::from);
        assert!(badi.eq(gregorian), "{start:?}");
    }
}

// Known dates: the last days of Mulk 183, then Ayyám-i-Há.
#[test]
fn known_dates() {
    let days: Vec<BadiDate> = date(183, BadiMonth::Mulk, 18).iter_days().take(3).collect();
    assert_eq!(
        days,
        [
            date(183, BadiMonth::Mulk, 18),
            date(183, BadiMonth::Mulk, 19),
            date(183, BadiMonth::AyyamIHa, 1),
        ]
    );
}

// Backward, like chrono's `rev()`: from 2 Bahá 1 BE, two days, then the
// start of the supported range.
#[test]
fn backward_to_the_first_day() {
    let days: Vec<BadiDate> = date(1, BadiMonth::Baha, 2).iter_days().rev().collect();
    assert_eq!(
        days,
        [date(1, BadiMonth::Baha, 2), date(1, BadiMonth::Baha, 1)]
    );
}

// The walk does not know which way it will go, so it never promises more
// days than either way has.
#[test]
fn a_walk_promises_no_more_days_than_it_has() {
    for start in [date(1, BadiMonth::Baha, 2), date(1155, BadiMonth::Ala, 18)] {
        let walk = start.iter_days();
        let (least, _) = walk.size_hint();
        assert!(least <= walk.clone().count(), "{start} forward");
        assert!(least <= walk.rev().count(), "{start} backward");
    }
}

// Forward, the walk ends with the last supported day, 19 ‘Alá’ 1155 BE.
#[test]
fn forward_to_the_last_day() {
    let days: Vec<BadiDate> = date(1155, BadiMonth::Ala, 1).iter_days().collect();
    assert_eq!(days.len(), 19);
    assert_eq!(days.last(), Some(&date(1155, BadiMonth::Ala, 19)));
}

// The plain text form, as Display writes it.
// Numbers are read padded or not, from 1 digit up to
// their width. 5 Qawl is month 14, day 5; Ayyám-i-Há is month 0.
#[test]
fn plain_text_form() {
    assert_eq!(
        "183-14-05".parse::<BadiDate>().unwrap(),
        date(183, BadiMonth::Qawl, 5)
    );
    assert_eq!(
        "183-00-01".parse::<BadiDate>().unwrap(),
        date(183, BadiMonth::AyyamIHa, 1)
    );
    assert_eq!(
        "019-01-01".parse::<BadiDate>().unwrap(),
        date(19, BadiMonth::Baha, 1)
    );
    assert_eq!(
        "183-14-5".parse::<BadiDate>().unwrap(),
        date(183, BadiMonth::Qawl, 5)
    );
}

// Text not in the form YYY-MM-DD, and dates that are not in the calendar.
#[test]
fn plain_text_form_errors() {
    for text in [
        "183/14/05",
        "5 Qawl 183",
        "",
        "183-14",
        "183-14-05-01",
        "183-14-",
        "-14-05",
        "183-+1-05",
        "183-14-005",
        "01830-14-05",
    ] {
        let error = text.parse::<BadiDate>().unwrap_err();
        assert_matches!(error, BadiDateError::DateTextInvalid(actual) if actual == text,
            "{text:?}");
    }
    assert_matches!(
        "183-25-05".parse::<BadiDate>(),
        Err(BadiDateError::MonthInvalid(25))
    );
    assert_matches!(
        "183-14-20".parse::<BadiDate>(),
        Err(BadiDateError::DayInvalid {
            month: BadiMonth::Qawl,
            day: 20,
            days_in_month: 19,
        })
    );
    assert_matches!(
        "1200-01-01".parse::<BadiDate>(),
        Err(BadiDateError::DateNotSupported)
    );
    assert_eq!(
        "183/14/05".parse::<BadiDate>().unwrap_err().to_string(),
        r#""183/14/05" is not a date in the form YYY-MM-DD"#
    );
}

// Dates worked out as the crate compiles, from fixed years and from the year
// table. They end on Thursday 21 March 1844, Friday 20 March 2015, Saturday
// 21 March 2015 and Wednesday 20 March 2024.
#[test]
fn constant_works_in_a_const() {
    const FIRST: BadiDate = BadiDate::constant(1, BadiMonth::Baha, 1);
    const LAST_FIXED: BadiDate = BadiDate::constant(171, BadiMonth::Ala, 19);
    const FIRST_IN_TABLE: BadiDate = BadiDate::constant(172, BadiMonth::Baha, 1);
    const NAW_RUZ_181: BadiDate = BadiDate::constant(181, BadiMonth::Baha, 1);
    for (date, year, month, day, day_of_year, weekday) in [
        (FIRST, 1, BadiMonth::Baha, 1, 1, BadiWeekday::Istijlal),
        (
            LAST_FIXED,
            171,
            BadiMonth::Ala,
            19,
            365,
            BadiWeekday::Istiqlal,
        ),
        (
            FIRST_IN_TABLE,
            172,
            BadiMonth::Baha,
            1,
            1,
            BadiWeekday::Jalal,
        ),
        (NAW_RUZ_181, 181, BadiMonth::Baha, 1, 1, BadiWeekday::Idal),
    ] {
        assert_eq!(date.year(), year);
        assert_eq!(date.month(), month, "{date}");
        assert_eq!(date.day(), day, "{date}");
        assert_eq!(date.day_of_year(), day_of_year, "{date}");
        assert_eq!(date.weekday(), weekday, "{date}");
    }
}

// Every date from 21 March 1844, a Thursday, one Gregorian day at a time by
// Jiff: the Gregorian day, the weekday and the day of the year.
#[test]
fn every_date_follows_the_gregorian_calendar() {
    let mut gregorian = jiff::civil::date(1844, 3, 21);
    for year in 1..=1155 {
        let mut day_of_year = 0;
        for &month in BadiMonth::ALL {
            for day in 1..=month.number_of_days(year).unwrap() {
                let date = BadiDate::constant(year, month, day);
                day_of_year += 1;
                assert_eq!(jiff::civil::Date::from(date), gregorian, "{date}");
                assert_eq!(date.weekday(), gregorian.weekday().into(), "{date}");
                assert_eq!(date.day_of_year(), day_of_year, "{date}");
                gregorian = gregorian.tomorrow().unwrap();
            }
        }
    }
}

#[test]
#[should_panic(expected = "invalid date")]
fn constant_panics_on_invalid_day() {
    BadiDate::constant(181, BadiMonth::Baha, 20);
}
