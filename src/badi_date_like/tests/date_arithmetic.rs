use std::assert_matches;

use jiff::{ToSpan, civil::Date};
// Adding days and months: exact cases around Ayyám-i-Há in 4-day and 5-day
// years, before 172 BE and in the World Centre years, long jumps checked
// against the World Centre table, and every day of several years checked
// against a simple reference.

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMonth};

use crate::test_support::{date_numbered as date, official_years};

/// Years with their days of Ayyám-i-Há. 168 and 171 BE: 5 when that February
/// has 29 days (2012), else 4 (2015). 182 and 183 BE: World Centre table
/// (25 February–1 March 2026; 26 February–1 March 2027).
const YEARS: [(u16, u16); 4] = [(168, 5), (171, 4), (182, 5), (183, 4)];

fn gregorian(text: &str) -> Date {
    text.parse().unwrap()
}

/// `start + days == end`, and back again: `end - days == start`.
fn check_days(start: BadiDate, days: i32, end: BadiDate) {
    assert_eq!(
        start.checked_add(days.days()).unwrap(),
        end,
        "{start:?} + {days}"
    );
    assert_eq!(
        end.checked_sub(days.days()).unwrap(),
        start,
        "{end:?} - {days}"
    );
}

// Days: the same cases in every year of `YEARS`, within the months, up to
// Ayyám-i-Há, into it, within it, through it, out of it and across Naw-Rúz.

#[test]
fn add_days_around_ayyamiha_and_naw_ruz() {
    for (y, a) in YEARS {
        assert_eq!(BadiMonth::AyyamIHa.number_of_days(y).unwrap(), a, "{y}");
        let ai = i32::from(a);

        check_days(date(y, 1, 1), 1, date(y, 1, 2));
        check_days(date(y, 1, 1), 40, date(y, 3, 3));
        check_days(date(y, 5, 18), 3, date(y, 6, 2));
        check_days(date(y, 1, 1), 341, date(y, 18, 19));

        check_days(date(y, 18, 1), 18, date(y, 18, 19));
        check_days(date(y, 17, 10), 28, date(y, 18, 19));

        check_days(date(y, 18, 19), 1, BadiDate::ayyamiha(y, 1).unwrap());
        check_days(date(y, 18, 10), 10, BadiDate::ayyamiha(y, 1).unwrap());
        check_days(date(y, 18, 19), 3, BadiDate::ayyamiha(y, 3).unwrap());
        check_days(date(y, 18, 19), ai, BadiDate::ayyamiha(y, a).unwrap());
        check_days(date(y, 1, 1), 342, BadiDate::ayyamiha(y, 1).unwrap());

        check_days(
            BadiDate::ayyamiha(y, 2).unwrap(),
            1,
            BadiDate::ayyamiha(y, 3).unwrap(),
        );
        check_days(
            BadiDate::ayyamiha(y, 1).unwrap(),
            ai - 1,
            BadiDate::ayyamiha(y, a).unwrap(),
        );

        check_days(date(y, 18, 19), ai + 1, date(y, 19, 1));
        check_days(date(y, 18, 15), ai + 7, date(y, 19, 3));
        check_days(date(y, 17, 1), 37 + ai + 19, date(y, 19, 19));

        check_days(BadiDate::ayyamiha(y, a).unwrap(), 1, date(y, 19, 1));
        check_days(BadiDate::ayyamiha(y, 1).unwrap(), ai, date(y, 19, 1));
        check_days(
            BadiDate::ayyamiha(y, 1).unwrap(),
            ai + 19,
            date(y + 1, 1, 1),
        );
        check_days(BadiDate::ayyamiha(y, 3).unwrap(), -3, date(y, 18, 19));
        check_days(BadiDate::ayyamiha(y, 3).unwrap(), -22, date(y, 17, 19));
        check_days(date(y, 19, 1), -1, BadiDate::ayyamiha(y, a).unwrap());
        check_days(date(y, 19, 5), -(4 + ai), BadiDate::ayyamiha(y, 1).unwrap());
        check_days(date(y, 19, 5), -(5 + ai), date(y, 18, 19));

        check_days(date(y, 19, 19), 1, date(y + 1, 1, 1));
        check_days(date(y, 19, 10), 15, date(y + 1, 1, 6));
        check_days(date(y, 1, 1), 361 + ai, date(y + 1, 1, 1));
        check_days(date(y, 18, 19), ai + 20, date(y + 1, 1, 1));
    }
}

// Days: long jumps.

// 21 March 2026 + 700 days is 19 February 2028, day 336 of 184 BE (Naw-Rúz
// 184 is 21 March 2027): 13 Mulk.
#[test]
fn add_700_days() {
    check_days(date(183, 1, 1), 700, date(184, 18, 13));
}

// Before 172 BE Naw-Rúz is 21 March, so whole years are Gregorian years.
#[test]
fn add_days_across_the_years_before_172() {
    let days = |from: &str, to: &str| (gregorian(to) - gregorian(from)).get_days();
    check_days(
        date(1, 1, 1),
        days("1844-03-21", "2014-03-21"),
        date(171, 1, 1),
    );
    check_days(
        date(1, 1, 1),
        days("1844-03-21", "1944-03-21"),
        date(101, 1, 1),
    );
    check_days(date(171, 1, 1), 365, date(172, 1, 1));
}

// From Naw-Rúz 172 to each Naw-Rúz, first and last day of Ayyám-i-Há in the
// World Centre table, as many days as between their Gregorian dates.
#[test]
fn add_days_matches_the_world_centre_table() {
    let official = official_years();
    let start = official[0].naw_ruz;
    let days = |day: Date| (day - start).get_days();
    for year in &official {
        let a = BadiMonth::AyyamIHa.number_of_days(year.year).unwrap();
        check_days(date(172, 1, 1), days(year.naw_ruz), date(year.year, 1, 1));
        check_days(
            date(172, 1, 1),
            days(year.ayyamiha_start),
            BadiDate::ayyamiha(year.year, 1).unwrap(),
        );
        check_days(
            date(172, 1, 1),
            days(year.ayyamiha_end),
            BadiDate::ayyamiha(year.year, a).unwrap(),
        );
    }
}

#[test]
fn add_days_far_ahead_and_back() {
    for (start, days) in [
        (date(183, 1, 1), 182_621),
        (date(1, 1, 1), 400_000),
        (date(1000, 7, 7), -300_000),
    ] {
        let end = start.checked_add(days.days()).unwrap();
        assert_eq!(end, reference_add_days(&start, days), "{start:?} + {days}");
        assert_eq!(end.checked_sub(days.days()).unwrap(), start);
    }
}

#[test]
fn add_days_to_the_last_supported_day() {
    let length = 361 + BadiMonth::AyyamIHa.number_of_days(1155).unwrap();
    check_days(date(1155, 1, 1), i32::from(length) - 1, date(1155, 19, 19));
    assert_matches!(
        date(1155, 1, 1).checked_add((i32::from(length)).days()),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        date(1, 1, 1).checked_sub(1.day()),
        Err(BadiDateError::DateNotSupported)
    );
}

// Days: every day of several years against a reference.

/// Moves the day of the year a whole year at a time, by each year's real
/// length (361 + Ayyám-i-Há).
fn reference_add_days(start: &BadiDate, days: i32) -> BadiDate {
    let length = |year: u16| 361 + i64::from(BadiMonth::AyyamIHa.number_of_days(year).unwrap());
    let mut year = start.year();
    let mut day = i64::from(start.day_of_year()) + i64::from(days);
    while day < 1 {
        year -= 1;
        day += length(year);
    }
    while day > length(year) {
        day -= length(year);
        year += 1;
    }
    start.with_day_of_year(year, day as u16).unwrap()
}

#[test]
fn add_days_matches_the_reference_on_every_day() {
    let jumps = [
        -800, -366, -365, -364, -30, -20, -19, -6, -5, -4, -1, 1, 4, 5, 6, 19, 20, 30, 364, 365,
        366, 800,
    ];
    for year in [168, 171, 172, 174, 176, 182, 183, 500] {
        let length = 361 + BadiMonth::AyyamIHa.number_of_days(year).unwrap();
        for day_of_year in 1..=length {
            let start = date(year, 1, 1)
                .with_day_of_year(year, day_of_year)
                .unwrap();
            for days in jumps {
                assert_eq!(
                    start.checked_add(days.days()).unwrap(),
                    reference_add_days(&start, days),
                    "{start:?} + {days}"
                );
            }
        }
    }
}

// Months. With `Keep`, the day is lowered only in the month landed in.

fn check_months(start: BadiDate, months: i32, end: BadiDate) {
    assert_eq!(
        start.checked_add(months.months()).unwrap(),
        end,
        "{start:?} + {months} months"
    );
}

#[test]
fn add_months_within_the_year() {
    for (y, _) in YEARS {
        check_months(date(y, 1, 10), 1, date(y, 2, 10));
        check_months(date(y, 1, 10), 17, date(y, 18, 10));
        check_months(date(y, 18, 10), -17, date(y, 1, 10));
    }
}

#[test]
fn add_months_passes_over_ayyamiha() {
    for (y, _) in YEARS {
        check_months(date(y, 18, 17), 1, date(y, 19, 17));
        check_months(date(y, 19, 17), -1, date(y, 18, 17));
        check_months(date(y, 5, 9), 14, date(y, 19, 9));
        check_months(date(y, 1, 1), 18, date(y, 19, 1));
    }
}

#[test]
fn add_months_from_ayyamiha() {
    for (y, _) in YEARS {
        check_months(BadiDate::ayyamiha(y, 3).unwrap(), 1, date(y, 19, 3));
        check_months(BadiDate::ayyamiha(y, 3).unwrap(), -1, date(y, 18, 3));
        check_months(BadiDate::ayyamiha(y, 3).unwrap(), 2, date(y + 1, 1, 3));
    }
}

#[test]
fn add_months_through_ayyamiha() {
    for (y, _) in YEARS {
        // Passing Ayyám-i-Há does not lower the day.
        check_months(date(y, 18, 17), 2, date(y + 1, 1, 17));
        check_months(date(y + 1, 1, 10), -1, date(y, 19, 10));
        check_months(date(y + 1, 1, 10), -2, date(y, 18, 10));
    }
}

#[test]
fn add_months_across_years() {
    for (y, _) in YEARS {
        check_months(date(y, 1, 10), 19, date(y + 1, 1, 10));
        check_months(date(y, 1, 10), 20, date(y + 1, 2, 10));
        check_months(date(y, 1, 10), 190, date(y + 10, 1, 10));
        check_months(date(y, 1, 10), -19, date(y - 1, 1, 10));
        check_months(date(y, 1, 10), -1, date(y - 1, 19, 10));
    }
}

/// Steps one month at a time, passing over Ayyám-i-Há, then sets the day in
/// the month landed in.
fn reference_add_months(start: &BadiDate, months: i32) -> BadiDate {
    let (mut year, mut month, mut day) = (start.year(), start.month(), start.day());
    for _ in 0..months.unsigned_abs() {
        let step = if months > 0 {
            month.next()
        } else {
            month.previous()
        };
        month = match step {
            Some(BadiMonth::AyyamIHa) => {
                if months > 0 {
                    BadiMonth::Ala
                } else {
                    BadiMonth::Mulk
                }
            }
            Some(next) => next,
            None if months > 0 => {
                year += 1;
                BadiMonth::Baha
            }
            None => {
                year -= 1;
                BadiMonth::Ala
            }
        };
    }
    let length = month.number_of_days(year).unwrap();
    day = day.min(length);
    BadiDate::new(year, month, day).unwrap()
}

#[test]
fn add_months_matches_the_reference() {
    let months = [
        -41, -40, -21, -20, -19, -2, -1, 1, 2, 19, 20, 21, 40, 41, 400,
    ];
    for (y, a) in YEARS {
        let mut starts: Vec<BadiDate> = (1..=19)
            .flat_map(|m| [date(y, m, 1), date(y, m, 5), date(y, m, 19)])
            .collect();
        starts.extend((1..=a).map(|d| BadiDate::ayyamiha(y, d).unwrap()));
        for start in starts {
            for n in months {
                assert_eq!(
                    start.checked_add(n.months()).unwrap(),
                    reference_add_months(&start, n),
                    "{start:?} + {n} months"
                );
            }
        }
    }
}

// Speed: a jump across the whole range costs no more than a short one, as
// in chrono.

#[test]
fn long_jumps_are_fast() {
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        date(1, 1, 1).checked_add(400_000.days()).unwrap();
        date(1155, 19, 19).checked_sub(400_000.days()).unwrap();
        date(1, 1, 1).checked_add(20_000.months()).unwrap();
        date(1155, 19, 19).checked_sub(20_000.months()).unwrap();
    }
    // Counting coverage slows the code.
    let most = if cfg!(coverage) { 1000 } else { 100 };
    assert!(start.elapsed().as_millis() < most, "{:?}", start.elapsed());
}

// Years: the same month and day.

#[test]
fn add_years_keeps_month_and_day() {
    check_years(date(183, 5, 10), 10, date(193, 5, 10));
    check_years(date(183, 19, 19), -100, date(83, 19, 19));
    check_years(
        BadiDate::ayyamiha(183, 4).unwrap(),
        1,
        BadiDate::ayyamiha(184, 4).unwrap(),
    );
    check_years(date(1, 1, 1), 1154, date(1155, 1, 1));
}

/// `start + years == end`, and back again.
fn check_years(start: BadiDate, years: i32, end: BadiDate) {
    assert_eq!(
        start.checked_add(years.years()).unwrap(),
        end,
        "{start:?} + {years}"
    );
    assert_eq!(
        end.checked_sub(years.years()).unwrap(),
        start,
        "{end:?} - {years}"
    );
}

// 5 Ayyám-i-Há becomes 4 Ayyám-i-Há in a year that has 4, as in Noda Time
// and Time4J.
#[test]
fn add_years_from_the_fifth_day_of_ayyamiha() {
    assert_eq!(
        BadiDate::ayyamiha(182, 5)
            .unwrap()
            .checked_add(1.year())
            .unwrap(),
        BadiDate::ayyamiha(183, 4).unwrap()
    );
    assert_eq!(
        BadiDate::ayyamiha(182, 5)
            .unwrap()
            .checked_sub(11.years())
            .unwrap(),
        BadiDate::ayyamiha(171, 4).unwrap()
    );
    assert_eq!(
        BadiDate::ayyamiha(182, 5)
            .unwrap()
            .checked_sub(14.years())
            .unwrap(),
        BadiDate::ayyamiha(168, 5).unwrap()
    );
}

#[test]
fn add_years_outside_the_range_is_err() {
    assert_matches!(
        date(1155, 1, 1).checked_add(1.year()),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        date(1, 1, 1).checked_sub(1.year()),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        date(1, 1, 1).checked_add(19_998.years()),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        date(1155, 1, 1).checked_add((-19_998).years()),
        Err(BadiDateError::DateNotSupported)
    );
}

// Edge cases, each answer written out. Days of Ayyám-i-Há: 56 BE 4 (1900 is
// not a Gregorian leap year), 156 BE 5 (2000 is), 172 BE 4 (ends 29 February
// 2016), 173 BE 4, 174 BE 5 (ends 1 March 2018), 176 BE 4, 182 BE 5,
// 183 BE 4.

#[test]
fn add_days_across_a_leap_day() {
    check_days(BadiDate::ayyamiha(172, 3).unwrap(), 2, date(172, 19, 1));
    check_days(date(172, 18, 19), 5, date(172, 19, 1));
}

#[test]
fn add_days_across_century_years() {
    check_days(date(56, 18, 19), 5, date(56, 19, 1));
    check_days(date(156, 18, 19), 6, date(156, 19, 1));
    check_days(date(56, 1, 1), 365, date(57, 1, 1));
    check_days(date(156, 1, 1), 366, date(157, 1, 1));
}

// Naw-Rúz moves between 20 and 21 March, so years from 172 BE have 365 or
// 366 days in no fixed pattern.
#[test]
fn add_days_by_years_of_different_lengths() {
    check_days(date(171, 1, 1), 365, date(172, 1, 1));
    check_days(date(172, 1, 1), 365, date(173, 1, 1));
    check_days(date(173, 1, 1), 365, date(174, 1, 1));
    check_days(date(174, 1, 1), 366, date(175, 1, 1));
    check_days(date(171, 19, 19), 1, date(172, 1, 1));
    check_days(date(172, 19, 19), 1, date(173, 1, 1));
}

#[test]
fn adding_nothing_changes_nothing() {
    for start in [
        date(1, 1, 1),
        BadiDate::ayyamiha(174, 5).unwrap(),
        date(1155, 19, 19),
    ] {
        assert_eq!(start.checked_add(0.days()).unwrap(), start);
        assert_eq!(start.checked_add(0.years()).unwrap(), start);
        assert_eq!(start.checked_add(0.months()).unwrap(), start);
    }
}

#[test]
fn add_months_from_the_fifth_day_of_ayyamiha() {
    check_months(BadiDate::ayyamiha(182, 5).unwrap(), 1, date(182, 19, 5));
    check_months(BadiDate::ayyamiha(182, 5).unwrap(), -1, date(182, 18, 5));
    check_months(BadiDate::ayyamiha(182, 5).unwrap(), 19, date(183, 18, 5));
    check_months(BadiDate::ayyamiha(182, 5).unwrap(), 20, date(183, 19, 5));
}

#[test]
fn add_months_at_the_ends_of_the_range() {
    check_months(date(1155, 18, 1), 1, date(1155, 19, 1));
    assert_matches!(
        date(1155, 19, 1).checked_add(1.month()),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        date(1, 1, 1).checked_sub(1.month()),
        Err(BadiDateError::DateNotSupported)
    );
}

#[test]
fn add_years_across_leap_days_and_172() {
    check_years(
        BadiDate::ayyamiha(172, 4).unwrap(),
        4,
        BadiDate::ayyamiha(176, 4).unwrap(),
    );
    check_years(date(171, 19, 19), 1, date(172, 19, 19));
    check_years(
        BadiDate::ayyamiha(156, 4).unwrap(),
        100,
        BadiDate::ayyamiha(256, 4).unwrap(),
    );
    assert_eq!(
        BadiDate::ayyamiha(156, 5)
            .unwrap()
            .checked_sub(100.years())
            .unwrap(),
        BadiDate::ayyamiha(56, 4).unwrap()
    );
}
