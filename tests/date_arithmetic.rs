//! Adding days and months: exact cases around Ayyám-i-Há in 4-day and 5-day
//! years, before 172 BE and in the World Centre years, long jumps checked
//! against the World Centre table, and every day of several years checked
//! against a simple reference.

use badi_date::{BadiDateLike, BadiDateOps, BadiMonth, DayChangeAction, NaiveBadiDate};
use chrono::NaiveDate;

const OFFICIAL: &str = include_str!("../docs/bahai-org-dates-172-221.tsv");

/// Years with their days of Ayyám-i-Há. 168 and 171 BE: 5 when that February
/// has 29 days (2012), else 4 (2015). 182 and 183 BE: World Centre table
/// (25 February–1 March 2026; 26 February–1 March 2027).
const YEARS: [(u16, u16); 4] = [(168, 5), (171, 4), (182, 5), (183, 4)];

fn date(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::Month(month), day).unwrap()
}

fn ayyamiha(year: u16, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::AyyamIHa, day).unwrap()
}

fn gregorian(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

/// `start + days == end`, and back again: `end - days == start`.
fn check_days(start: NaiveBadiDate, days: i32, end: NaiveBadiDate) {
    assert_eq!(start.add_days(days).unwrap(), end, "{start:?} + {days}");
    assert_eq!(end.add_days(-days).unwrap(), start, "{end:?} - {days}");
}

// Days: the same cases in every year of `YEARS`.

#[test]
fn years_have_the_expected_ayyamiha() {
    for (year, a) in YEARS {
        assert_eq!(
            BadiMonth::AyyamIHa.number_of_days(year).unwrap(),
            a,
            "{year}"
        );
    }
}

#[test]
fn add_days_within_the_months() {
    for (y, _) in YEARS {
        check_days(date(y, 1, 1), 1, date(y, 1, 2));
        check_days(date(y, 1, 1), 40, date(y, 3, 3));
        check_days(date(y, 5, 18), 3, date(y, 6, 2));
        check_days(date(y, 1, 1), 341, date(y, 18, 19));
    }
}

#[test]
fn add_days_ending_just_before_ayyamiha() {
    for (y, _) in YEARS {
        check_days(date(y, 18, 1), 18, date(y, 18, 19));
        check_days(date(y, 17, 10), 28, date(y, 18, 19));
    }
}

#[test]
fn add_days_into_ayyamiha() {
    for (y, a) in YEARS {
        check_days(date(y, 18, 19), 1, ayyamiha(y, 1));
        check_days(date(y, 18, 10), 10, ayyamiha(y, 1));
        check_days(date(y, 18, 19), 3, ayyamiha(y, 3));
        check_days(date(y, 18, 19), i32::from(a), ayyamiha(y, a));
        check_days(date(y, 1, 1), 342, ayyamiha(y, 1));
    }
}

#[test]
fn add_days_within_ayyamiha() {
    for (y, a) in YEARS {
        check_days(ayyamiha(y, 2), 1, ayyamiha(y, 3));
        check_days(ayyamiha(y, 1), i32::from(a) - 1, ayyamiha(y, a));
    }
}

#[test]
fn add_days_through_ayyamiha() {
    for (y, a) in YEARS {
        let a = i32::from(a);
        check_days(date(y, 18, 19), a + 1, date(y, 19, 1));
        check_days(date(y, 18, 15), a + 7, date(y, 19, 3));
        check_days(date(y, 17, 1), 37 + a + 19, date(y, 19, 19));
    }
}

#[test]
fn add_days_out_of_ayyamiha() {
    for (y, a) in YEARS {
        let ai = i32::from(a);
        check_days(ayyamiha(y, a), 1, date(y, 19, 1));
        check_days(ayyamiha(y, 1), ai, date(y, 19, 1));
        check_days(ayyamiha(y, 1), ai + 19, date(y + 1, 1, 1));
        check_days(ayyamiha(y, 3), -3, date(y, 18, 19));
        check_days(ayyamiha(y, 3), -22, date(y, 17, 19));
        check_days(date(y, 19, 1), -1, ayyamiha(y, a));
        check_days(date(y, 19, 5), -(4 + ai), ayyamiha(y, 1));
        check_days(date(y, 19, 5), -(5 + ai), date(y, 18, 19));
    }
}

#[test]
fn add_days_across_naw_ruz() {
    for (y, a) in YEARS {
        let a = i32::from(a);
        check_days(date(y, 19, 19), 1, date(y + 1, 1, 1));
        check_days(date(y, 19, 10), 15, date(y + 1, 1, 6));
        check_days(date(y, 1, 1), 361 + a, date(y + 1, 1, 1));
        check_days(date(y, 18, 19), a + 20, date(y + 1, 1, 1));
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
    let days = |from: &str, to: &str| (gregorian(to) - gregorian(from)).num_days() as i32;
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
    let mut lines = OFFICIAL.lines().skip(1);
    let first: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let start = gregorian(first[1]);
    let days = |text: &str| (gregorian(text) - start).num_days() as i32;
    for line in OFFICIAL.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        let year: u16 = cols[0].parse().unwrap();
        let a = BadiMonth::AyyamIHa.number_of_days(year).unwrap();
        check_days(date(172, 1, 1), days(cols[1]), date(year, 1, 1));
        check_days(date(172, 1, 1), days(cols[4]), ayyamiha(year, 1));
        check_days(date(172, 1, 1), days(cols[5]), ayyamiha(year, a));
    }
}

#[test]
fn add_days_far_ahead_and_back() {
    for (start, days) in [
        (date(183, 1, 1), 182_621),
        (date(1, 1, 1), 400_000),
        (date(1000, 7, 7), -300_000),
    ] {
        let end = start.add_days(days).unwrap();
        assert_eq!(end, reference_add_days(&start, days), "{start:?} + {days}");
        assert_eq!(end.add_days(-days).unwrap(), start);
    }
}

#[test]
fn add_days_to_the_last_supported_day() {
    let length = 361 + BadiMonth::AyyamIHa.number_of_days(1155).unwrap();
    check_days(date(1155, 1, 1), i32::from(length) - 1, date(1155, 19, 19));
    assert!(date(1155, 1, 1).add_days(i32::from(length)).is_err());
    assert!(date(1, 1, 1).add_days(-1).is_err());
}

// Days: every day of several years against a reference.

/// Moves the day of the year a whole year at a time, by each year's real
/// length (361 + Ayyám-i-Há).
fn reference_add_days(start: &NaiveBadiDate, days: i32) -> NaiveBadiDate {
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
    start.with_year_and_doy(year, day as u16).unwrap()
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
                .with_year_and_doy(year, day_of_year)
                .unwrap();
            for days in jumps {
                assert_eq!(
                    start.add_days(days).unwrap(),
                    reference_add_days(&start, days),
                    "{start:?} + {days}"
                );
            }
        }
    }
}

// Months. With `Keep`, the day is lowered only in the month landed in
// ("Arithmetic" in docs/design.md).

fn check_months(
    start: NaiveBadiDate,
    months: i32,
    action: DayChangeAction,
    skip_ayyamiha: bool,
    end: NaiveBadiDate,
) {
    assert_eq!(
        start.add_months(months, action, skip_ayyamiha).unwrap(),
        end,
        "{start:?} + {months} months, {action:?}, skip {skip_ayyamiha}"
    );
}

use DayChangeAction::{FirstInMonth, Keep, LastInMonth};

#[test]
fn add_months_within_the_year() {
    for (y, _) in YEARS {
        for skip in [false, true] {
            check_months(date(y, 1, 10), 1, Keep, skip, date(y, 2, 10));
            check_months(date(y, 1, 10), 17, Keep, skip, date(y, 18, 10));
            check_months(date(y, 18, 10), -17, Keep, skip, date(y, 1, 10));
        }
    }
}

#[test]
fn add_months_into_ayyamiha() {
    for (y, a) in YEARS {
        check_months(date(y, 18, 17), 1, Keep, false, ayyamiha(y, a));
        check_months(date(y, 18, 3), 1, Keep, false, ayyamiha(y, 3));
        check_months(date(y, 19, 17), -1, Keep, false, ayyamiha(y, a));
        check_months(date(y, 1, 1), 18, LastInMonth, false, ayyamiha(y, a));
        check_months(date(y, 5, 9), 14, FirstInMonth, false, ayyamiha(y, 1));
    }
}

#[test]
fn add_months_skipping_ayyamiha() {
    for (y, _) in YEARS {
        check_months(date(y, 18, 17), 1, Keep, true, date(y, 19, 17));
        check_months(date(y, 19, 17), -1, Keep, true, date(y, 18, 17));
        check_months(date(y, 5, 9), 14, FirstInMonth, true, date(y, 19, 1));
        check_months(date(y, 1, 1), 18, LastInMonth, true, date(y, 19, 19));
    }
}

#[test]
fn add_months_from_ayyamiha() {
    for (y, _) in YEARS {
        for skip in [false, true] {
            check_months(ayyamiha(y, 3), 1, Keep, skip, date(y, 19, 3));
            check_months(ayyamiha(y, 3), -1, Keep, skip, date(y, 18, 3));
            check_months(ayyamiha(y, 3), 2, Keep, skip, date(y + 1, 1, 3));
        }
    }
}

#[test]
fn add_months_through_ayyamiha() {
    for (y, a) in YEARS {
        // Passing Ayyám-i-Há does not lower the day.
        check_months(date(y, 18, 17), 2, Keep, false, date(y, 19, 17));
        check_months(date(y, 18, 17), 2, Keep, true, date(y + 1, 1, 17));
        check_months(date(y, 18, 17), 2, FirstInMonth, false, date(y, 19, 1));
        check_months(date(y, 18, 17), 2, LastInMonth, false, date(y, 19, 19));
        check_months(date(y + 1, 1, 10), -1, Keep, false, date(y, 19, 10));
        check_months(date(y + 1, 1, 10), -2, Keep, false, ayyamiha(y, a));
        check_months(date(y + 1, 1, 10), -3, Keep, false, date(y, 18, 10));
    }
}

#[test]
fn add_months_across_years() {
    for (y, _) in YEARS {
        check_months(date(y, 1, 10), 20, Keep, false, date(y + 1, 1, 10));
        check_months(date(y, 1, 10), 19, Keep, true, date(y + 1, 1, 10));
        check_months(date(y, 1, 10), 20, Keep, true, date(y + 1, 2, 10));
        check_months(date(y, 1, 10), 200, FirstInMonth, false, date(y + 10, 1, 1));
        check_months(date(y, 1, 10), 190, Keep, true, date(y + 10, 1, 10));
        check_months(date(y, 1, 10), -19, Keep, true, date(y - 1, 1, 10));
        check_months(date(y, 1, 10), -1, Keep, false, date(y - 1, 19, 10));
    }
}

/// Steps one month at a time, then sets the day in the month landed in.
fn reference_add_months(
    start: &NaiveBadiDate,
    months: i32,
    action: DayChangeAction,
    skip_ayyamiha: bool,
) -> NaiveBadiDate {
    let (mut year, mut month, mut day) = (start.year(), start.month(), start.day());
    for _ in 0..months.unsigned_abs() {
        let step = if months > 0 {
            month.next()
        } else {
            month.previous()
        };
        month = match step {
            Some(BadiMonth::AyyamIHa) if skip_ayyamiha => {
                if months > 0 {
                    BadiMonth::Month(19)
                } else {
                    BadiMonth::Month(18)
                }
            }
            Some(next) => next,
            None if months > 0 => {
                year += 1;
                BadiMonth::Month(1)
            }
            None => {
                year -= 1;
                BadiMonth::Month(19)
            }
        };
    }
    let length = month.number_of_days(year).unwrap();
    day = match action {
        Keep => day.min(length),
        FirstInMonth => 1,
        LastInMonth => length,
    };
    NaiveBadiDate::new(year, month, day).unwrap()
}

#[test]
fn add_months_matches_the_reference() {
    let months = [
        -41, -40, -21, -20, -19, -2, -1, 1, 2, 19, 20, 21, 40, 41, 400,
    ];
    for (y, a) in YEARS {
        let mut starts: Vec<NaiveBadiDate> = (1..=19)
            .flat_map(|m| [date(y, m, 1), date(y, m, 5), date(y, m, 19)])
            .collect();
        starts.extend((1..=a).map(|d| ayyamiha(y, d)));
        for start in starts {
            for n in months {
                for action in [Keep, FirstInMonth, LastInMonth] {
                    for skip in [false, true] {
                        assert_eq!(
                            start.add_months(n, action, skip).unwrap(),
                            reference_add_months(&start, n, action, skip),
                            "{start:?} + {n} months, {action:?}, skip {skip}"
                        );
                    }
                }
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
        date(1, 1, 1).add_days(400_000).unwrap();
        date(1155, 19, 19).add_days(-400_000).unwrap();
        date(1, 1, 1).add_months(20_000, Keep, false).unwrap();
        date(1155, 19, 19).add_months(-20_000, Keep, true).unwrap();
    }
    assert!(start.elapsed().as_millis() < 100, "{:?}", start.elapsed());
}

// Years: the same month and day ("Arithmetic" in docs/design.md).

#[test]
fn add_years_keeps_month_and_day() {
    check_years(date(183, 5, 10), 10, date(193, 5, 10));
    check_years(date(183, 19, 19), -100, date(83, 19, 19));
    check_years(ayyamiha(183, 4), 1, ayyamiha(184, 4));
    check_years(date(1, 1, 1), 1154, date(1155, 1, 1));
}

/// `start + years == end`, and back again.
fn check_years(start: NaiveBadiDate, years: i32, end: NaiveBadiDate) {
    assert_eq!(start.add_years(years).unwrap(), end, "{start:?} + {years}");
    assert_eq!(end.add_years(-years).unwrap(), start, "{end:?} - {years}");
}

// 5 Ayyám-i-Há becomes 4 Ayyám-i-Há in a year that has 4, as in Noda Time
// and Time4J.
#[test]
fn add_years_from_the_fifth_day_of_ayyamiha() {
    assert_eq!(ayyamiha(182, 5).add_years(1).unwrap(), ayyamiha(183, 4));
    assert_eq!(ayyamiha(182, 5).add_years(-11).unwrap(), ayyamiha(171, 4));
    assert_eq!(ayyamiha(182, 5).add_years(-14).unwrap(), ayyamiha(168, 5));
}

#[test]
fn add_years_outside_the_range_is_err() {
    assert!(date(1155, 1, 1).add_years(1).is_err());
    assert!(date(1, 1, 1).add_years(-1).is_err());
    assert!(date(1, 1, 1).add_years(i32::MAX).is_err());
    assert!(date(1155, 1, 1).add_years(i32::MIN).is_err());
}

// Edge cases, each answer written out. Days of Ayyám-i-Há: 56 BE 4 (1900 is
// not a Gregorian leap year), 156 BE 5 (2000 is), 172 BE 4 (ends 29 February
// 2016), 173 BE 4, 174 BE 5 (ends 1 March 2018), 176 BE 4, 182 BE 5,
// 183 BE 4.

#[test]
fn add_days_across_a_leap_day() {
    check_days(ayyamiha(172, 3), 2, date(172, 19, 1));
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
    for start in [date(1, 1, 1), ayyamiha(174, 5), date(1155, 19, 19)] {
        assert_eq!(start.add_days(0).unwrap(), start);
        assert_eq!(start.add_years(0).unwrap(), start);
        for action in [Keep, FirstInMonth, LastInMonth] {
            for skip in [false, true] {
                assert_eq!(start.add_months(0, action, skip).unwrap(), start);
            }
        }
    }
}

#[test]
fn add_months_from_the_fifth_day_of_ayyamiha() {
    check_months(ayyamiha(182, 5), 1, Keep, false, date(182, 19, 5));
    check_months(ayyamiha(182, 5), -1, Keep, false, date(182, 18, 5));
    check_months(ayyamiha(182, 5), 20, Keep, false, ayyamiha(183, 4));
    check_months(ayyamiha(182, 5), 19, Keep, true, date(183, 18, 5));
    check_months(ayyamiha(182, 5), 20, Keep, true, date(183, 19, 5));
}

#[test]
fn add_months_to_the_last_day_of_ayyamiha() {
    check_months(date(182, 18, 1), 1, LastInMonth, false, ayyamiha(182, 5));
    check_months(date(183, 18, 1), 1, LastInMonth, false, ayyamiha(183, 4));
    check_months(date(182, 19, 10), -1, LastInMonth, false, ayyamiha(182, 5));
    check_months(date(183, 19, 10), -1, LastInMonth, false, ayyamiha(183, 4));
}

#[test]
fn add_months_at_the_ends_of_the_range() {
    check_months(date(1155, 18, 1), 1, Keep, false, ayyamiha(1155, 1));
    check_months(date(1155, 18, 1), 1, Keep, true, date(1155, 19, 1));
    assert!(date(1155, 19, 1).add_months(1, Keep, false).is_err());
    assert!(date(1, 1, 1).add_months(-1, Keep, true).is_err());
}

#[test]
fn add_years_across_leap_days_and_172() {
    check_years(ayyamiha(172, 4), 4, ayyamiha(176, 4));
    check_years(date(171, 19, 19), 1, date(172, 19, 19));
    check_years(ayyamiha(156, 4), 100, ayyamiha(256, 4));
    assert_eq!(ayyamiha(156, 5).add_years(-100).unwrap(), ayyamiha(56, 4));
}
