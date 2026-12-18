//! `NaiveBadiDate` to and from a Gregorian `NaiveDate` ("Conversions" in
//! docs/design.md): a Badí‘ date maps to the Gregorian day it ends on.

use badi_date::{BadiDateError, BadiDateLike, BadiMonth, NaiveBadiDate};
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
    check(date(183, BadiMonth::Baha, 1), gregorian("2026-03-21"));
    check(date(1, BadiMonth::Baha, 1), gregorian("1844-03-21"));
    check(date(171, BadiMonth::Baha, 1), gregorian("2014-03-21"));
}

// Naw-Rúz and the first and last days of Ayyám-i-Há in the World Centre
// table, 172–221 BE.
#[test]
fn matches_the_world_centre_table() {
    for line in OFFICIAL.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let year: u16 = cols[0].parse().unwrap();
        let ayyamiha_days = BadiMonth::AyyamIHa.number_of_days(year).unwrap();
        check(date(year, BadiMonth::Baha, 1), gregorian(cols[1]));
        check(date(year, BadiMonth::AyyamIHa, 1), gregorian(cols[4]));
        check(
            date(year, BadiMonth::AyyamIHa, ayyamiha_days),
            gregorian(cols[5]),
        );
    }
}

// Naw-Rúz of a year as a Gregorian date: the World Centre table for
// 172–221 BE, 21 March before 172 BE, and 20 March 2999 for 1156 BE, which
// ends the last supported year ("Supported range").
#[test]
fn naw_ruz_of_a_year() {
    for line in OFFICIAL.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let year: u16 = cols[0].parse().unwrap();
        assert_eq!(
            badi_date::naw_ruz(year).unwrap(),
            gregorian(cols[1]),
            "{year}"
        );
    }
    assert_eq!(badi_date::naw_ruz(1).unwrap(), gregorian("1844-03-21"));
    assert_eq!(badi_date::naw_ruz(171).unwrap(), gregorian("2014-03-21"));
    assert_eq!(badi_date::naw_ruz(1156).unwrap(), gregorian("2999-03-20"));
    assert!(matches!(
        badi_date::naw_ruz(0),
        Err(BadiDateError::DateNotSupported)
    ));
    assert!(matches!(
        badi_date::naw_ruz(1157),
        Err(BadiDateError::DateNotSupported)
    ));
}

fn ayyamiha(year: u16, day: u16) -> NaiveBadiDate {
    date(year, BadiMonth::AyyamIHa, day)
}

fn month(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    date(year, BadiMonth::try_from(month).unwrap(), day)
}

// Edge cases, each answer written out. World Centre table for 172–221 BE;
// before 172 BE, Naw-Rúz on 21 March and 5 days of Ayyám-i-Há when that
// February has 29 days ("Supported range").

// A Gregorian leap day in a 4-day Ayyám-i-Há: Ayyám-i-Há ends on 29 February.
#[test]
fn leap_day_ends_a_four_day_ayyamiha() {
    check(ayyamiha(172, 1), gregorian("2016-02-26"));
    check(ayyamiha(172, 4), gregorian("2016-02-29"));
    check(month(172, 19, 1), gregorian("2016-03-01"));
    check(ayyamiha(180, 4), gregorian("2024-02-29"));
    check(month(180, 19, 1), gregorian("2024-03-01"));
    check(month(180, 19, 19), gregorian("2024-03-19"));
    check(month(181, 1, 1), gregorian("2024-03-20"));
}

// A 5-day Ayyám-i-Há with no Gregorian leap day: it runs into March.
#[test]
fn five_day_ayyamiha_in_a_common_year() {
    check(month(174, 18, 19), gregorian("2018-02-24"));
    check(ayyamiha(174, 1), gregorian("2018-02-25"));
    check(ayyamiha(174, 4), gregorian("2018-02-28"));
    check(ayyamiha(174, 5), gregorian("2018-03-01"));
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
    check(ayyamiha(171, 1), gregorian("2015-02-26"));
    check(ayyamiha(171, 4), gregorian("2015-03-01"));
    check(month(171, 19, 19), gregorian("2015-03-20"));
    check(month(172, 1, 1), gregorian("2015-03-21"));
}

// Before 172 BE: 1900 is not a Gregorian leap year (4 days), 2000 and 1848
// are (5 days).
#[test]
fn century_years_before_172() {
    check(ayyamiha(56, 1), gregorian("1900-02-26"));
    check(ayyamiha(56, 4), gregorian("1900-03-01"));
    check(month(56, 19, 1), gregorian("1900-03-02"));
    check(ayyamiha(156, 4), gregorian("2000-02-29"));
    check(ayyamiha(156, 5), gregorian("2000-03-01"));
    check(month(156, 19, 1), gregorian("2000-03-02"));
    check(ayyamiha(4, 5), gregorian("1848-03-01"));
    check(month(4, 19, 19), gregorian("1848-03-20"));
}

// Month boundaries inside a year, and the day before Ayyám-i-Há.
#[test]
fn month_boundaries() {
    check(month(183, 1, 19), gregorian("2026-04-08"));
    check(month(183, 2, 1), gregorian("2026-04-09"));
    check(month(183, 18, 19), gregorian("2027-02-25"));
    check(ayyamiha(183, 1), gregorian("2027-02-26"));
}

// The first and last supported days ("Supported range"): Naw-Rúz 1156 is
// 20 March 2999 in the year table.
#[test]
fn first_and_last_supported_days() {
    check(month(1, 1, 1), gregorian("1844-03-21"));
    check(month(1155, 1, 1), gregorian("2998-03-20"));
    check(month(1155, 19, 19), gregorian("2999-03-19"));
    assert!(NaiveBadiDate::try_from(gregorian("2999-03-20")).is_err());
}

// Converting, then adding days, is the same as adding days, then converting.
#[test]
fn conversion_agrees_with_adding_days() {
    for start in [month(171, 18, 10), ayyamiha(174, 5), month(500, 1, 1)] {
        let day = NaiveDate::from(start.clone());
        for days in [-800, -366, -365, -5, -1, 1, 4, 5, 365, 366, 800] {
            let expected = day
                .checked_add_signed(chrono::TimeDelta::days(days))
                .unwrap();
            assert_eq!(
                NaiveDate::from(start.add_days(days as i32).unwrap()),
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
                let Ok(badi) = NaiveBadiDate::new(year, month, day) else {
                    continue;
                };
                assert_eq!(NaiveDate::from(badi), expected, "{year} {month:?} {day}");
                expected = expected + Days::new(1);
                count += 1;
            }
        }
    }
    assert_eq!(expected, gregorian("2999-03-20"));
    assert_eq!(
        count,
        (gregorian("2999-03-20") - gregorian("1844-03-21")).num_days()
    );
}

// Every day of the supported range, one Gregorian day after another, is one
// Badí‘ day after another.
#[test]
fn every_day_both_ways() {
    let mut badi = date(1, BadiMonth::Baha, 1);
    let mut day = gregorian("1844-03-21");
    loop {
        check(badi.clone(), day);
        let Ok(next) = badi.add_days(1) else { break };
        badi = next;
        day = day + Days::new(1);
    }
    assert_eq!(badi, date(1155, BadiMonth::Ala, 19));
}

// "Supported range": outside 1–1155 BE, `DateNotSupported`.
#[test]
fn outside_the_range_is_err() {
    let last = NaiveDate::from(date(1155, BadiMonth::Ala, 19));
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
