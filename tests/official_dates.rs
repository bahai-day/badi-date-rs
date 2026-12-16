//! Checks the crate against the official dates for 172–221 BE: Naw-Rúz, the
//! Twin Holy Birthdays, and Ayyám-i-Há. Source and method: `docs/README.md`.

use badi_date::{BadiDateLike, BadiMonth, BahaiHolyDay, LocalBadiDate, ToDateTime};
use chrono::{Days, NaiveDate};
use chrono_tz::UTC;

const OFFICIAL: &str = include_str!("../docs/bahai-org-dates-172-221.tsv");

/// The Gregorian date on which a Badí' day ends (it begins the sunset before).
fn gregorian(date: &LocalBadiDate) -> NaiveDate {
    date.midnight().unwrap().date_naive()
}

#[test]
fn matches_official_dates_172_to_221() {
    let mut lines = OFFICIAL.lines();
    assert_eq!(
        lines.next(),
        Some("year\tnaw_ruz\tbirth_bab\tbirth_bahaullah\tayyamiha_start\tayyamiha_end")
    );
    let mut years = Vec::new();
    let mut mismatches = Vec::new();
    for line in lines {
        let cols: Vec<&str> = line.split('\t').collect();
        let year: u16 = cols[0].parse().unwrap();
        years.push(year);
        let new = |month, day| LocalBadiDate::new(year, month, day, UTC, None).unwrap();
        let naw_ruz = new(BadiMonth::Month(1), 1);
        let holy_day = |hd: BahaiHolyDay| {
            gregorian(
                &naw_ruz
                    .with_year_and_doy(year, hd.day_of_year(year).unwrap())
                    .unwrap(),
            )
        };
        let got = [
            ("naw_ruz", gregorian(&naw_ruz)),
            ("birth_bab", holy_day(BahaiHolyDay::BirthOfTheBab)),
            ("birth_bahaullah", holy_day(BahaiHolyDay::BirthOfBahaullah)),
            ("ayyamiha_start", gregorian(&new(BadiMonth::AyyamIHa, 1))),
            (
                "ayyamiha_end",
                gregorian(&new(BadiMonth::Month(19), 1)) - Days::new(1),
            ),
        ];
        for ((name, got), want) in got.iter().zip(&cols[1..]) {
            if got.to_string() != *want {
                mismatches.push(format!("{year} {name}: official {want}, crate {got}"));
            }
        }
    }
    assert_eq!(years, (172..=221).collect::<Vec<u16>>());
    assert!(mismatches.is_empty(), "\n{}", mismatches.join("\n"));
}
