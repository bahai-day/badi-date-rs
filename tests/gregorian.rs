//! `NaiveBadiDate` to and from a Gregorian `NaiveDate` ("Conversions" in
//! docs/design.md): a Badí' date maps to the Gregorian day it ends on.

use badi_date::{BadiDateError, BadiDateOps, BadiMonth, NaiveBadiDate};
use chrono::{Days, NaiveDate};

const OFFICIAL: &str = include_str!("../docs/bahai-org-dates-172-221.tsv");

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

fn gregorian(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

/// `badi` ends on `day`, both ways.
fn check(badi: NaiveBadiDate, day: NaiveDate) {
    assert_eq!(NaiveDate::from(badi.clone()), day, "{badi:?}");
    assert_eq!(NaiveBadiDate::try_from(day).unwrap(), badi, "{day}");
}

// "The rule": Naw-Rúz 183 is 21 March 2026. Before 172 BE, 21 March.
#[test]
fn naw_ruz() {
    check(date(183, BadiMonth::Month(1), 1), gregorian("2026-03-21"));
    check(date(1, BadiMonth::Month(1), 1), gregorian("1844-03-21"));
    check(date(171, BadiMonth::Month(1), 1), gregorian("2014-03-21"));
}

// Naw-Rúz and the first and last days of Ayyám-i-Há in the World Centre
// table, 172–221 BE.
#[test]
fn matches_the_world_centre_table() {
    for line in OFFICIAL.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let year: u16 = cols[0].parse().unwrap();
        let ayyamiha_days = BadiMonth::AyyamIHa.number_of_days(year).unwrap();
        check(date(year, BadiMonth::Month(1), 1), gregorian(cols[1]));
        check(date(year, BadiMonth::AyyamIHa, 1), gregorian(cols[4]));
        check(
            date(year, BadiMonth::AyyamIHa, ayyamiha_days),
            gregorian(cols[5]),
        );
    }
}

// Every day of the supported range, one Gregorian day after another, is one
// Badí' day after another.
#[test]
fn every_day_both_ways() {
    let mut badi = date(1, BadiMonth::Month(1), 1);
    let mut day = gregorian("1844-03-21");
    loop {
        check(badi.clone(), day);
        let Ok(next) = badi.add_days(1) else { break };
        badi = next;
        day = day + Days::new(1);
    }
    assert_eq!(badi, date(1155, BadiMonth::Month(19), 19));
}

// "Supported range": outside 1–1155 BE, `DateNotSupported`.
#[test]
fn outside_the_range_is_err() {
    let last = NaiveDate::from(date(1155, BadiMonth::Month(19), 19));
    for day in [
        gregorian("1844-03-20"),
        last + Days::new(1),
        NaiveDate::MIN,
        NaiveDate::MAX,
    ] {
        assert!(
            matches!(
                NaiveBadiDate::try_from(day),
                Err(BadiDateError::DateNotSupported)
            ),
            "{day}"
        );
    }
}
