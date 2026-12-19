//! The weekday ("Weekday and Váḥid" in `docs/design.md`). Names, order and
//! Gregorian days from Wikipedia, "Bahá’í calendar", "Weekdays",
//! <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>: "The
//! Baháʼí week starts on Saturday, and ends on Friday", Jalál Saturday …
//! Istiqlál Friday. A Badí‘ date's weekday is that of the Gregorian day it
//! ends on.

use badi_date::{
    BadiDateError, BadiDateLike, BadiMonth, BadiWeekday, NaiveBadiDate, NaiveBadiDateTime,
};
use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};

// Wikipedia's table: each Badí‘ weekday and its Gregorian day.
const TABLE: [(BadiWeekday, Weekday); 7] = [
    (BadiWeekday::Jalal, Weekday::Sat),
    (BadiWeekday::Jamal, Weekday::Sun),
    (BadiWeekday::Kamal, Weekday::Mon),
    (BadiWeekday::Fidal, Weekday::Tue),
    (BadiWeekday::Idal, Weekday::Wed),
    (BadiWeekday::Istijlal, Weekday::Thu),
    (BadiWeekday::Istiqlal, Weekday::Fri),
];

fn from_table(weekday: Weekday) -> BadiWeekday {
    TABLE
        .iter()
        .find(|(_, gregorian)| *gregorian == weekday)
        .map(|(badi, _)| *badi)
        .unwrap()
}

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

#[test]
fn weekdays_in_order() {
    let table: Vec<BadiWeekday> = TABLE.iter().map(|(badi, _)| *badi).collect();
    assert_eq!(BadiWeekday::ALL, table);
}

#[test]
fn numbers() {
    assert_eq!(BadiWeekday::Jalal.number(), 1);
    assert_eq!(BadiWeekday::Idal.number(), 5);
    assert_eq!(BadiWeekday::Istiqlal.number(), 7);
    assert_eq!(BadiWeekday::try_from(1), Ok(BadiWeekday::Jalal));
    assert_eq!(
        BadiWeekday::try_from(0),
        Err(BadiDateError::WeekdayInvalid(0))
    );
    assert_eq!(
        BadiWeekday::try_from(8),
        Err(BadiDateError::WeekdayInvalid(8))
    );
    assert_eq!(
        BadiDateError::WeekdayInvalid(8).to_string(),
        "weekday 8 is not in the range 1–7",
    );
}

#[test]
fn to_and_from_chrono() {
    for (badi, gregorian) in TABLE {
        assert_eq!(Weekday::from(badi), gregorian);
        assert_eq!(BadiWeekday::from(gregorian), badi);
    }
}

// Wikipedia: "Years in the Baháʼí calendar are counted from Thursday
// 21 March 1844"; `cal 3 1844` also shows Thursday.
#[test]
fn first_day_of_the_era() {
    assert_eq!(date(1, BadiMonth::Baha, 1).weekday(), BadiWeekday::Istijlal);
}

// The World Centre table: Naw-Rúz 172 ends on 21 March 2015 and Naw-Rúz
// 183 on 21 March 2026, both Saturdays; Ayyám-i-Há 183 runs 26 February to
// 1 March 2027, so its first day ends on Friday 26 February and 1 ‘Alá’ on
// Tuesday 2 March 2027 (weekdays from `date` on macOS).
#[test]
fn official_dates() {
    assert_eq!(date(172, BadiMonth::Baha, 1).weekday(), BadiWeekday::Jalal);
    assert_eq!(date(183, BadiMonth::Baha, 1).weekday(), BadiWeekday::Jalal);
    assert_eq!(
        date(183, BadiMonth::AyyamIHa, 1).weekday(),
        BadiWeekday::Istiqlal
    );
    assert_eq!(date(183, BadiMonth::Ala, 1).weekday(), BadiWeekday::Fidal);
}

// Every day from 1 January 2014 to the end of the World Centre table: its
// last year, 221 BE, has Ayyám-i-Há end on 28 February 2065, so ‘Alá’ 19
// ends on 19 March 2065. The Badí‘ date that ends on a Gregorian day has
// that day's weekday, by Wikipedia's table.
#[test]
fn every_day_matches_its_gregorian_day() {
    let mut day = NaiveDate::from_ymd_opt(2014, 1, 1).unwrap();
    let last = NaiveDate::from_ymd_opt(2065, 3, 19).unwrap();
    assert_eq!(
        NaiveBadiDate::try_from(last).unwrap(),
        date(221, BadiMonth::Ala, 19)
    );
    while day <= last {
        let badi = NaiveBadiDate::try_from(day).unwrap();
        assert_eq!(badi.weekday(), from_table(day.weekday()), "{day}");
        day = day.succ_opt().unwrap();
    }
}

#[test]
fn a_date_time_has_its_dates_weekday() {
    let noon = NaiveTime::from_hms_opt(12, 0, 0).unwrap();
    let date_time = NaiveBadiDateTime::new(date(183, BadiMonth::Baha, 1), noon);
    assert_eq!(date_time.weekday(), BadiWeekday::Jalal);
}

// A week later is the same weekday; a day later is the next.
#[test]
fn after_a_move() {
    let naw_ruz = date(183, BadiMonth::Baha, 1);
    assert_eq!(naw_ruz.add_days(7).unwrap().weekday(), BadiWeekday::Jalal);
    assert_eq!(naw_ruz.add_days(1).unwrap().weekday(), BadiWeekday::Jamal);
    assert_eq!(
        naw_ruz.add_days(-1).unwrap().weekday(),
        BadiWeekday::Istiqlal
    );
}
