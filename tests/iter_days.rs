//! Walking through days, like chrono's `NaiveDate::iter_days`: each step is
//! the next Gregorian day, checked against chrono's own walk.

use badi_date::{BadiMonth, NaiveBadiDate};
use chrono::NaiveDate;

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

// Across a month end, Ayyám-i-Há, the start of ‘Alá’, Naw-Rúz and a leap
// day: the Badí‘ walk and chrono's walk land on the same days.
#[test]
fn follows_the_gregorian_days() {
    for start in [
        date(183, BadiMonth::Month(18), 17),
        date(180, BadiMonth::AyyamIHa, 3),
        date(182, BadiMonth::Month(19), 15),
        date(1, BadiMonth::Month(1), 1),
    ] {
        let gregorian = NaiveDate::from(start.clone()).iter_days().take(40);
        let badi = start.iter_days().take(40).map(NaiveDate::from);
        assert!(badi.eq(gregorian), "{start:?}");
    }
}

// Known dates: the last days of Mulk 183, then Ayyám-i-Há.
#[test]
fn known_dates() {
    let days: Vec<NaiveBadiDate> = date(183, BadiMonth::Month(18), 18)
        .iter_days()
        .take(3)
        .collect();
    assert_eq!(
        days,
        [
            date(183, BadiMonth::Month(18), 18),
            date(183, BadiMonth::Month(18), 19),
            date(183, BadiMonth::AyyamIHa, 1),
        ]
    );
}

// Backward, like chrono's `rev()`: from 2 Bahá 1 BE, two days, then the
// start of the supported range.
#[test]
fn backward_to_the_first_day() {
    let days: Vec<NaiveBadiDate> = date(1, BadiMonth::Month(1), 2).iter_days().rev().collect();
    assert_eq!(
        days,
        [
            date(1, BadiMonth::Month(1), 2),
            date(1, BadiMonth::Month(1), 1)
        ]
    );
}

// Forward, the walk ends with the last supported day, 19 ‘Alá’ 1155 BE, and
// knows how many days are left.
#[test]
fn forward_to_the_last_day() {
    let walk = date(1155, BadiMonth::Month(19), 1).iter_days();
    assert_eq!(walk.len(), 19);
    let days: Vec<NaiveBadiDate> = walk.collect();
    assert_eq!(days.len(), 19);
    assert_eq!(days.last(), Some(&date(1155, BadiMonth::Month(19), 19)));
}
