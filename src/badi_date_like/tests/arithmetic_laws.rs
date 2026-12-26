use crate::test_support::DateTestExt as _;
use jiff::{ToSpan, civil::Date};
// Rules any calendar's arithmetic must keep, on every day from 172 BE to
// 222 BE, the World Centre table and the year after it ("Arithmetic" in
// docs/design.md). A move there and back returns; two moves make one; a
// move of n days is n days on the Gregorian calendar; 19 months make a
// year. Then Feasts on Holy Days.

use crate::{BadiDate, BadiDateLike, BadiMonth, BahaiEvent, BahaiHolyDay};

fn every_day() -> impl Iterator<Item = BadiDate> {
    BadiDate::new(172, BadiMonth::Baha, 1)
        .unwrap()
        .iter_days()
        .take_while(|day| day.year() <= 222)
}

const JUMPS: [i32; 12] = [1, 4, 5, 18, 19, 20, 38, 342, 365, 366, 1_461, 7_000];

#[test]
fn days_there_and_back_and_on_the_gregorian_calendar() {
    let mut count = 0;
    for day in every_day() {
        let gregorian = Date::from(day);
        for jump in JUMPS.into_iter().flat_map(|n| [n, -n]) {
            let moved = day.checked_add(jump.days()).unwrap();
            assert_eq!(moved.checked_sub(jump.days()).unwrap(), day, "{day} {jump}");
            assert_eq!(
                (Date::from(moved) - gregorian).get_days(),
                jump,
                "{day} {jump}"
            );
            // Two moves make one.
            assert_eq!(
                moved.checked_add(3.days()).unwrap(),
                day.checked_add((jump + 3).days()).unwrap(),
                "{day} {jump}"
            );
        }
        assert_eq!(day.next_day().unwrap().previous_day().unwrap(), day);
        count += 1;
    }
    // 51 years of the table and the year after: 18,627 days.
    let first = Date::from_ymd_opt(2015, 3, 21).unwrap();
    let last = Date::from(BadiDate::new(222, BadiMonth::Ala, 19).unwrap());
    assert_eq!(count, (last - first).get_days() + 1);
}

// From each month's first day, 19 months are a year; a move never lands in
// Ayyám-i-Há; a month forward and back is where it began; two moves make
// one.
#[test]
fn months_make_a_year() {
    for year in 172..=222 {
        for &month in BadiMonth::ALL {
            let first = BadiDate::new(year, month, 1).unwrap();
            let next_year = first.checked_add(1.year()).unwrap();
            if month != BadiMonth::AyyamIHa {
                assert_eq!(
                    first.checked_add(19.months()).unwrap().first_of_month(),
                    next_year
                );
                assert_eq!(
                    first.checked_sub(19.months()).unwrap().first_of_month(),
                    first.checked_sub(1.year()).unwrap()
                );
                let mut stepped = first;
                for _ in 0..19 {
                    stepped = stepped.next_feast().unwrap();
                }
                assert_eq!(stepped, next_year, "{first}");
            }
            for n in [1, 2, 7, 19, 20, 21] {
                let there = first.checked_add(n.months()).unwrap().first_of_month();
                assert_ne!(there.month(), BadiMonth::AyyamIHa, "{first} {n}");
                let back = there.checked_sub(n.months()).unwrap().first_of_month();
                if month != BadiMonth::AyyamIHa {
                    assert_eq!(back, first, "{first} {n}");
                }
                assert_eq!(
                    there.checked_add(3.months()).unwrap().first_of_month(),
                    first
                        .checked_add((n + 3).months())
                        .unwrap()
                        .first_of_month(),
                    "{first} {n}"
                );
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
            let there = day.checked_add(n.years()).unwrap();
            assert_eq!(
                (there.month(), there.year()),
                (day.month(), day.year() + n as u16)
            );
            let back = there.checked_sub(n.years()).unwrap();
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
            let date = BadiDate::new(year, BadiMonth::Baha, 1)
                .unwrap()
                .with_day_of_year(year, day_of_year)
                .unwrap();
            assert_eq!(date.day(), 1);
            let events = date.events();
            assert!(events.contains(&BahaiEvent::Feast), "{date}");
            assert!(events.contains(&BahaiEvent::HolyDay(holy_day)), "{date}");
            let (next, next_events) = date.previous_day().unwrap().next_day_with_events().unwrap();
            assert_eq!((next, next_events), (date, events.clone()));
            let (previous, previous_events) =
                date.next_day().unwrap().previous_day_with_events().unwrap();
            assert_eq!(previous, date);
            assert!(previous_events.contains(&BahaiEvent::Feast), "{date}");
        }
    }
    assert!(found > 0);
}
