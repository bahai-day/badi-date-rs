//! The official events in a date range, a Badí‘ month and a Gregorian month.
//! Answers are written out from the Holy Day dates and the World Centre
//! table (`docs/README.md`).

use std::collections::BTreeSet;

use badi_date::{BadiDateError, BadiMonth, BahaiEvent, BahaiHolyDay, NaiveBadiDate};
use chrono::NaiveDate;

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

fn set<const N: usize>(events: [BahaiEvent; N]) -> BTreeSet<BahaiEvent> {
    BTreeSet::from(events)
}

fn gregorian(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

// Jalál 183: its Feast and the First Day of Riḍván on 13 Jalál.
#[test]
fn badi_month_jalal() {
    assert_eq!(
        BahaiEvent::in_month(183, BadiMonth::Month(2)).unwrap(),
        [
            (date(183, BadiMonth::Month(2), 1), set([BahaiEvent::Feast])),
            (
                date(183, BadiMonth::Month(2), 13),
                set([BahaiEvent::HolyDay(BahaiHolyDay::Ridvan1st)])
            ),
        ]
    );
}

// Ayyám-i-Há 183 has 4 days, 26 February to 1 March 2027 in the World
// Centre table.
#[test]
fn badi_month_ayyamiha() {
    let days = BahaiEvent::in_month(183, BadiMonth::AyyamIHa).unwrap();
    assert_eq!(days.len(), 4);
    assert_eq!(NaiveDate::from(days[0].0.clone()), gregorian("2027-02-26"));
    assert_eq!(NaiveDate::from(days[3].0.clone()), gregorian("2027-03-01"));
    assert!(days.iter().all(|(_, e)| *e == set([BahaiEvent::AyyamIHa])));
}

// ‘Alá’ 183: all 19 days are the Fast; the first is also its Feast.
#[test]
fn badi_month_ala() {
    let days = BahaiEvent::in_month(183, BadiMonth::Month(19)).unwrap();
    assert_eq!(days.len(), 19);
    assert_eq!(days[0].1, set([BahaiEvent::Feast, BahaiEvent::Fast]));
    assert!(days[1..].iter().all(|(_, e)| *e == set([BahaiEvent::Fast])));
}

// November 2026: the Feasts of Qudrat and Qawl, the Twin Holy Birthdays
// (World Centre table, 183 BE), the Day of the Covenant (26 November) and
// the Ascension of ‘Abdu’l-Bahá (28 November).
#[test]
fn gregorian_month_november_2026() {
    let days: Vec<(NaiveDate, BTreeSet<BahaiEvent>)> =
        BahaiEvent::in_gregorian_month(2026, 11)
            .unwrap()
            .into_iter()
            .map(|(d, e)| (NaiveDate::from(d), e))
            .collect();
    assert_eq!(
        days,
        [
            (gregorian("2026-11-04"), set([BahaiEvent::Feast])),
            (
                gregorian("2026-11-10"),
                set([BahaiEvent::HolyDay(BahaiHolyDay::BirthOfTheBab)])
            ),
            (
                gregorian("2026-11-11"),
                set([BahaiEvent::HolyDay(BahaiHolyDay::BirthOfBahaullah)])
            ),
            (gregorian("2026-11-23"), set([BahaiEvent::Feast])),
            (
                gregorian("2026-11-26"),
                set([BahaiEvent::HolyDay(BahaiHolyDay::DayOfTheCovenant)])
            ),
            (
                gregorian("2026-11-28"),
                set([BahaiEvent::HolyDay(BahaiHolyDay::AscensionOfAbdulBaha)])
            ),
        ]
    );
}

// February 2027 ends inside Ayyám-i-Há 183, which starts on 26 February
// (World Centre table): its last three days are Ayyám-i-Há.
#[test]
fn gregorian_month_ends_in_ayyamiha() {
    let days = BahaiEvent::in_gregorian_month(2027, 2).unwrap();
    let ayyamiha: Vec<NaiveDate> = days
        .into_iter()
        .filter(|(_, e)| e.contains(&BahaiEvent::AyyamIHa))
        .map(|(d, _)| NaiveDate::from(d))
        .collect();
    assert_eq!(
        ayyamiha,
        [
            gregorian("2027-02-26"),
            gregorian("2027-02-27"),
            gregorian("2027-02-28")
        ]
    );
}

// A whole year: 19 Feasts, 11 Holy Days, 19 days of the Fast and, in
// 183 BE, 4 days of Ayyám-i-Há.
#[test]
fn range_over_a_year() {
    let days = BahaiEvent::between(
        &date(183, BadiMonth::Month(1), 1),
        &date(183, BadiMonth::Month(19), 19),
    );
    let count = |event: fn(&BahaiEvent) -> bool| {
        days.iter()
            .flat_map(|(_, e)| e.iter())
            .filter(|e| event(e))
            .count()
    };
    assert_eq!(count(|e| *e == BahaiEvent::Feast), 19);
    assert_eq!(count(|e| matches!(e, BahaiEvent::HolyDay(_))), 11);
    assert_eq!(count(|e| *e == BahaiEvent::Fast), 19);
    assert_eq!(count(|e| *e == BahaiEvent::AyyamIHa), 4);
}

// Across Naw-Rúz: the last day of the Fast, then Naw-Rúz. A range that
// ends before it starts is empty.
#[test]
fn range_across_naw_ruz() {
    let from = date(182, BadiMonth::Month(19), 19);
    let to = date(183, BadiMonth::Month(1), 2);
    assert_eq!(
        BahaiEvent::between(&from, &to),
        [
            (from.clone(), set([BahaiEvent::Fast])),
            (
                date(183, BadiMonth::Month(1), 1),
                set([
                    BahaiEvent::Feast,
                    BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)
                ])
            ),
        ]
    );
    assert!(BahaiEvent::between(&to, &from).is_empty());
}

// Bad input: a Badí‘ month past 19, a Gregorian month past 12, and a
// Gregorian month partly before 1 BE.
#[test]
fn bad_input_is_err() {
    assert_eq!(
        BahaiEvent::in_month(183, BadiMonth::Month(20)),
        Err(BadiDateError::MonthInvalid(20))
    );
    assert_eq!(
        BahaiEvent::in_gregorian_month(2026, 13),
        Err(BadiDateError::GregorianMonthInvalid(13))
    );
    assert_eq!(
        BahaiEvent::in_gregorian_month(1844, 3),
        Err(BadiDateError::DateNotSupported)
    );
}
