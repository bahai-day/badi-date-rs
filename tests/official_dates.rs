//! Checks the crate against the official dates for 172–221 BE: Naw-Rúz, the
//! Twin Holy Birthdays, and Ayyám-i-Há. Source and method: `docs/README.md`.

use badi_date::{BadiDateLike, BadiMonth, BahaiHolyDay, NaiveBadiDate};
use chrono::{Days, NaiveDate};

mod common;
use common::official_years;

/// The Gregorian date on which a Badí‘ day ends (it begins the sunset before).
fn gregorian(date: &NaiveBadiDate) -> NaiveDate {
    NaiveDate::from(date.clone())
}

#[test]
fn matches_official_dates_172_to_221() {
    let mut years = Vec::new();
    let mut mismatches = Vec::new();
    for official in official_years() {
        let year = official.year;
        years.push(year);
        let new = |month, day| NaiveBadiDate::new(year, month, day).unwrap();
        let naw_ruz = new(BadiMonth::Month(1), 1);
        let holy_day = |hd: BahaiHolyDay| {
            gregorian(
                &naw_ruz
                    .with_year_and_doy(year, hd.day_of_year(year).unwrap())
                    .unwrap(),
            )
        };
        let got = [
            ("naw_ruz", gregorian(&naw_ruz), official.naw_ruz),
            (
                "birth_bab",
                holy_day(BahaiHolyDay::BirthOfTheBab),
                official.birth_bab,
            ),
            (
                "birth_bahaullah",
                holy_day(BahaiHolyDay::BirthOfBahaullah),
                official.birth_bahaullah,
            ),
            (
                "ayyamiha_start",
                gregorian(&new(BadiMonth::AyyamIHa, 1)),
                official.ayyamiha_start,
            ),
            (
                "ayyamiha_end",
                gregorian(&new(BadiMonth::Month(19), 1)) - Days::new(1),
                official.ayyamiha_end,
            ),
        ];
        for (name, got, want) in got {
            if got != want {
                mismatches.push(format!("{year} {name}: official {want}, crate {got}"));
            }
        }
    }
    assert_eq!(years, (172..=221).collect::<Vec<u16>>());
    assert!(mismatches.is_empty(), "\n{}", mismatches.join("\n"));
}
