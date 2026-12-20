// Rules any calendar's arithmetic must keep, on every day from 172 BE to
// 222 BE, the World Centre table and the year after it ("Arithmetic" in
// docs/design.md). A move there and back returns; two moves make one; a
// move of n days is n days on the Gregorian calendar; 19 months (20 with
// Ayyám-i-Há) make a year. Then a leap second, and Feasts on Holy Days.

use badi_date::{
    BadiDateLike, BadiDateTime, BadiMonth, BahaiEvent, BahaiHolyDay, DayChangeAction, Location,
    NaiveBadiDate,
};
use chrono::{NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};

fn every_day() -> impl Iterator<Item = NaiveBadiDate> {
    NaiveBadiDate::new(172, BadiMonth::Baha, 1)
        .unwrap()
        .iter_days()
        .take_while(|day| day.year() <= 222)
}

const JUMPS: [i32; 12] = [1, 4, 5, 18, 19, 20, 38, 342, 365, 366, 1_461, 7_000];

#[test]
fn days_there_and_back_and_on_the_gregorian_calendar() {
    let mut count = 0;
    for day in every_day() {
        let gregorian = NaiveDate::from(day.clone());
        for jump in JUMPS.into_iter().flat_map(|n| [n, -n]) {
            let moved = day.add_days(jump).unwrap();
            assert_eq!(moved.add_days(-jump).unwrap(), day, "{day} {jump}");
            assert_eq!(
                (NaiveDate::from(moved.clone()) - gregorian).num_days(),
                i64::from(jump),
                "{day} {jump}"
            );
            // Two moves make one.
            assert_eq!(
                moved.add_days(3).unwrap(),
                day.add_days(jump + 3).unwrap(),
                "{day} {jump}"
            );
        }
        assert_eq!(day.next_day().unwrap().previous_day().unwrap(), day);
        count += 1;
    }
    // 51 years of the table and the year after: 18,627 days.
    let first = NaiveDate::from_ymd_opt(2015, 3, 21).unwrap();
    let last = NaiveDate::from(NaiveBadiDate::new(222, BadiMonth::Ala, 19).unwrap());
    assert_eq!(count, (last - first).num_days() + 1);
}

// From each month's first day, 19 months skipping Ayyám-i-Há, or 20 with
// it, are a year; a month forward and back is where it began; two moves
// make one.
#[test]
fn months_make_a_year() {
    use DayChangeAction::FirstInMonth;
    for year in 172..=222 {
        for &month in BadiMonth::ALL {
            let first = NaiveBadiDate::new(year, month, 1).unwrap();
            let next_year = first.add_years(1).unwrap();
            if month != BadiMonth::AyyamIHa {
                assert_eq!(first.add_months(19, FirstInMonth, true).unwrap(), next_year);
                assert_eq!(
                    first.add_months(-19, FirstInMonth, true).unwrap(),
                    first.add_years(-1).unwrap()
                );
                let mut stepped = first.clone();
                for _ in 0..19 {
                    stepped = stepped.next_feast().unwrap();
                }
                assert_eq!(stepped, next_year, "{first}");
            }
            assert_eq!(
                first.add_months(20, FirstInMonth, false).unwrap(),
                next_year
            );
            for skip in [false, true] {
                for n in [1, 2, 7, 19, 20, 21] {
                    let there = first.add_months(n, FirstInMonth, skip).unwrap();
                    let back = there.add_months(-n, FirstInMonth, skip).unwrap();
                    if month != BadiMonth::AyyamIHa || !skip {
                        assert_eq!(back, first, "{first} {n} skip {skip}");
                    }
                    assert_eq!(
                        there.add_months(3, FirstInMonth, skip).unwrap(),
                        first.add_months(n + 3, FirstInMonth, skip).unwrap(),
                        "{first} {n} skip {skip}"
                    );
                }
            }
        }
    }
}

// A year forward and back keeps the month and day, but 5 Ayyám-i-Há
// becomes 4 in a year of 4 days.
#[test]
fn years_there_and_back() {
    for day in every_day() {
        for n in [1, 4, 19, 33] {
            let there = day.add_years(n).unwrap();
            assert_eq!(
                (there.month(), there.year()),
                (day.month(), day.year() + n as u16)
            );
            let back = there.add_years(-n).unwrap();
            if back != day {
                assert_eq!(
                    (day.month(), day.day()),
                    (BadiMonth::AyyamIHa, 5),
                    "{day} {n}"
                );
                assert_eq!(back.day(), 4, "{day} {n}");
            }
        }
    }
}

// A leap second: chrono holds 23:59:60 as a nanosecond count past a
// billion. The moment in it, and a nanosecond either side, have the date
// that ends on 1 January 2017 in Ṭihrán: the sunset of 31 December has
// passed there.
#[test]
fn a_leap_second_has_a_date() {
    let leap = NaiveTime::from_hms_nano_opt(23, 59, 59, 1_500_000_000).unwrap();
    let day = NaiveDate::from_ymd_opt(2016, 12, 31).unwrap();
    let moment = Utc.from_utc_datetime(&day.and_time(leap));
    let expected = NaiveBadiDate::try_from(NaiveDate::from_ymd_opt(2017, 1, 1).unwrap()).unwrap();
    for delta in [-1, 0, 1] {
        let near = moment + TimeDelta::nanoseconds(delta);
        let badi = BadiDateTime::at(near, Location::TEHRAN).unwrap();
        assert_eq!(badi.date(), expected, "{near}");
        assert!(badi.start().unwrap().datetime() <= near, "{near}");
    }
}

// When a Twin Holy Birthday falls on the first day of a month, the day has
// both the Holy Day and the Feast; the search for days with events finds
// it from either side.
#[test]
fn a_feast_on_a_holy_day() {
    let mut found = 0;
    for year in 172..=221 {
        for holy_day in [BahaiHolyDay::BirthOfTheBab, BahaiHolyDay::BirthOfBahaullah] {
            let day_of_year = holy_day.day_of_year(year).unwrap();
            if day_of_year % 19 != 1 {
                continue;
            }
            found += 1;
            let date = NaiveBadiDate::new(year, BadiMonth::Baha, 1)
                .unwrap()
                .with_year_and_doy(year, day_of_year)
                .unwrap();
            assert_eq!(date.day(), 1);
            let events = date.events().unwrap();
            assert!(events.contains(&BahaiEvent::Feast), "{date}");
            assert!(events.contains(&BahaiEvent::HolyDay(holy_day)), "{date}");
            let (next, next_events) = date.previous_day().unwrap().next_day_with_events().unwrap();
            assert_eq!((next, next_events), (date.clone(), events.clone()));
            let (previous, previous_events) =
                date.next_day().unwrap().previous_day_with_events().unwrap();
            assert_eq!(previous, date);
            assert!(previous_events.contains(&BahaiEvent::Feast), "{date}");
        }
    }
    assert!(found > 0);
}
