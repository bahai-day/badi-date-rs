//! The Gregorian date of a Holy Day in a Badí‘ year: the day it ends on, as
//! printed calendars show it.

use badi_date::{BadiDateError, BahaiHolyDay};
use chrono::NaiveDate;

mod common;
use common::official_years;

fn gregorian(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

// All eleven in 183 B.E., from
// https://www.bahai.org/action/devotional-life/calendar.
#[test]
fn all_holy_days_183() {
    let cases = [
        (BahaiHolyDay::NawRuz, "2026-03-21"),
        (BahaiHolyDay::Ridvan1st, "2026-04-21"),
        (BahaiHolyDay::Ridvan9th, "2026-04-29"),
        (BahaiHolyDay::Ridvan12th, "2026-05-02"),
        (BahaiHolyDay::DeclarationOfTheBab, "2026-05-24"),
        (BahaiHolyDay::AscensionOfBahaullah, "2026-05-29"),
        (BahaiHolyDay::MartyrdomOfTheBab, "2026-07-10"),
        (BahaiHolyDay::BirthOfTheBab, "2026-11-10"),
        (BahaiHolyDay::BirthOfBahaullah, "2026-11-11"),
        (BahaiHolyDay::DayOfTheCovenant, "2026-11-26"),
        (BahaiHolyDay::AscensionOfAbdulBaha, "2026-11-28"),
    ];
    for (holy_day, day) in cases {
        assert_eq!(
            holy_day.gregorian_date(183),
            Ok(gregorian(day)),
            "{holy_day:?}"
        );
    }
}

// Naw-Rúz and the Twin Holy Birthdays in the World Centre table, 172–221 BE.
#[test]
fn world_centre_table() {
    for year in official_years() {
        let y = year.year;
        assert_eq!(
            BahaiHolyDay::NawRuz.gregorian_date(y),
            Ok(year.naw_ruz),
            "{y}"
        );
        assert_eq!(
            BahaiHolyDay::BirthOfTheBab.gregorian_date(y),
            Ok(year.birth_bab),
            "{y}"
        );
        assert_eq!(
            BahaiHolyDay::BirthOfBahaullah.gregorian_date(y),
            Ok(year.birth_bahaullah),
            "{y}"
        );
    }
}

// Before 172 BE the Twin Holy Birthdays kept their Gregorian anniversaries,
// 20 October and 12 November.
#[test]
fn twin_birthdays_before_172() {
    assert_eq!(
        BahaiHolyDay::BirthOfTheBab.gregorian_date(171),
        Ok(gregorian("2014-10-20"))
    );
    assert_eq!(
        BahaiHolyDay::BirthOfBahaullah.gregorian_date(171),
        Ok(gregorian("2014-11-12"))
    );
}

// Outside 1–1155 BE, `DateNotSupported`.
#[test]
fn outside_the_range_is_err() {
    for year in [0, 1156] {
        assert_eq!(
            BahaiHolyDay::NawRuz.gregorian_date(year),
            Err(BadiDateError::DateNotSupported),
            "{year}"
        );
    }
}
