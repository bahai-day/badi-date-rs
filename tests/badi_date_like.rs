// Rules: "Types", "A clock time on a Badí‘ date, at a place" and
// "Arithmetic" in docs/design.md.

use badi_date::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, DayChangeAction, Location,
    NaiveBadiDate, NaiveBadiDateTime,
};
use chrono::{DateTime, NaiveTime, TimeZone};
use chrono_tz::{America::Denver, Asia::Tehran, Tz};

fn littleton() -> Location {
    Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver)
}

fn tehran() -> Location {
    Location::new(Coordinates::new(35.6892, 51.389).unwrap(), Tehran)
}

fn month(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::Month(month), day).unwrap()
}

fn noon() -> NaiveTime {
    NaiveTime::from_hms_opt(12, 0, 0).unwrap()
}

/// Dates to start from: Naw-Rúz, a plain day, Ayyám-i-Há, the last day of
/// a year, a Holy Day.
fn dates() -> Vec<NaiveBadiDate> {
    vec![
        month(181, 1, 1),
        month(181, 5, 2),
        NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 2).unwrap(),
        month(180, 19, 19),
        month(183, 10, 10),
        month(181, 6, 17),
    ]
}

type Move<T> = (&'static str, Box<dyn Fn(&T) -> Result<T, BadiDateError>>);

/// Every method that returns a moved copy.
fn moves<T: BadiDateLike + 'static>() -> Vec<Move<T>> {
    vec![
        ("with_year", Box::new(|d: &T| d.with_year(182))),
        (
            "with_month",
            Box::new(|d: &T| d.with_month(BadiMonth::Month(7))),
        ),
        ("with_day", Box::new(|d: &T| d.with_day(3))),
        (
            "with_ymd",
            Box::new(|d: &T| d.with_ymd(182, BadiMonth::AyyamIHa, 1)),
        ),
        (
            "with_year_and_doy",
            Box::new(|d: &T| d.with_year_and_doy(182, 100)),
        ),
        ("next_feast", Box::new(|d: &T| d.next_feast())),
        ("previous_feast", Box::new(|d: &T| d.previous_feast())),
        (
            "previous_or_current_feast",
            Box::new(|d: &T| d.previous_or_current_feast()),
        ),
        ("next_naw_ruz", Box::new(|d: &T| d.next_naw_ruz())),
        ("previous_naw_ruz", Box::new(|d: &T| d.previous_naw_ruz())),
        ("add_days", Box::new(|d: &T| d.add_days(-40))),
        (
            "add_months",
            Box::new(|d: &T| d.add_months(3, DayChangeAction::LastInMonth, false)),
        ),
        ("add_years", Box::new(|d: &T| d.add_years(2))),
        ("next_month", Box::new(|d: &T| d.next_month(true))),
        ("previous_month", Box::new(|d: &T| d.previous_month(false))),
        ("next_day", Box::new(|d: &T| d.next_day())),
        ("previous_day", Box::new(|d: &T| d.previous_day())),
        ("next_holy_day", Box::new(|d: &T| d.next_holy_day())),
        ("previous_holy_day", Box::new(|d: &T| d.previous_holy_day())),
        (
            "next_day_with_events",
            Box::new(|d: &T| Ok(d.next_day_with_events()?.0)),
        ),
        (
            "previous_day_with_events",
            Box::new(|d: &T| Ok(d.previous_day_with_events()?.0)),
        ),
    ]
}

/// The parts and events of `value` match those of `date`.
fn same_parts<T: BadiDateLike>(value: &T, date: &NaiveBadiDate) {
    assert_eq!(value.year(), date.year());
    assert_eq!(value.month(), date.month());
    assert_eq!(value.day(), date.day());
    assert_eq!(value.day_of_year(), date.day_of_year());
    assert_eq!(value.is_confirmed(), date.is_confirmed());
    assert_eq!(value.is_feast(), date.is_feast());
    assert_eq!(value.holy_day(), date.holy_day());
    assert_eq!(value.events(), date.events());
    assert_eq!(
        value.next_day_with_events().unwrap().1,
        date.next_day_with_events().unwrap().1
    );
    assert_eq!(
        value.previous_day_with_events().unwrap().1,
        date.previous_day_with_events().unwrap().1
    );
}

// Each method on a `NaiveBadiDateTime` gives the same date as on its
// `.date()`, and keeps the clock time.
#[test]
fn naive_badi_date_time_matches_its_date() {
    for date in dates() {
        let value = date.and_time(noon());
        same_parts(&value, &date);
        for ((name, on_value), (_, on_date)) in moves::<NaiveBadiDateTime>()
            .into_iter()
            .zip(moves::<NaiveBadiDate>())
        {
            let moved = on_value(&value);
            assert_eq!(
                moved.as_ref().ok().map(NaiveBadiDateTime::date),
                on_date(&date).ok(),
                "{name} on {date}"
            );
            if let Ok(moved) = moved {
                assert_eq!(moved.time(), noon(), "{name} on {date}");
            }
        }
    }
}

// Each method on a `BadiDateTime` gives the same date as on its `.date()`,
// and keeps the clock time and the `Location`. Noon is always one moment.
#[test]
fn badi_date_time_matches_its_date() {
    for date in dates() {
        let value = date
            .and_time(noon())
            .and_location(&littleton())
            .unwrap()
            .single()
            .unwrap();
        same_parts(&value, &date);
        for ((name, on_value), (_, on_date)) in moves::<BadiDateTime>()
            .into_iter()
            .zip(moves::<NaiveBadiDate>())
        {
            let moved = on_value(&value);
            assert_eq!(
                moved.as_ref().ok().map(BadiDateTime::date),
                on_date(&date).ok(),
                "{name} on {date}"
            );
            if let Ok(moved) = moved {
                assert_eq!(moved.time(), noon(), "{name} on {date}");
                assert_eq!(moved.location(), &littleton(), "{name} on {date}");
            }
        }
    }
}

fn denver(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Tz> {
    Denver.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

// 19:51 on 1 Jamál 183 in Littleton is two moments: a move there is an
// error, never one of the two.
#[test]
fn move_to_a_clock_time_that_happens_twice() {
    let start = BadiDateTime::from_datetime(&denver(2026, 4, 29, 19, 51), &littleton()).unwrap();
    assert_eq!(start.date(), month(183, 3, 2));
    for moved in [start.previous_day(), start.with_day(1), start.add_days(-1)] {
        assert!(
            matches!(moved, Err(BadiDateError::ClockTimeNotSingle { .. })),
            "{moved:?}"
        );
    }
}

// 18:50 on 1 Mas͟híyyat 183 in Littleton never happens.
#[test]
fn move_to_a_clock_time_that_never_happens() {
    let start = BadiDateTime::from_datetime(&denver(2026, 9, 27, 18, 50), &littleton()).unwrap();
    assert_eq!(start.date(), month(183, 11, 2));
    for moved in [
        start.previous_day(),
        start.with_day(1),
        start.previous_feast(),
    ] {
        assert!(
            matches!(moved, Err(BadiDateError::ClockTimeNotSingle { .. })),
            "{moved:?}"
        );
    }
}

// Midnight that begins the Gregorian day the date ends on, as 0.2.7's
// `ToDateTime::midnight` gave it.
#[test]
fn midnight_matches_0_2_7() {
    let cases = [
        (month(181, 1, 1), littleton(), "2024-03-20T00:00:00-06:00"),
        (month(183, 4, 1), littleton(), "2026-05-17T00:00:00-06:00"),
        (month(183, 11, 1), littleton(), "2026-09-27T00:00:00-06:00"),
        (
            NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 4).unwrap(),
            littleton(),
            "2025-02-28T00:00:00-07:00",
        ),
        (month(182, 1, 1), tehran(), "2025-03-20T00:00:00+03:30"),
    ];
    for (date, location, expected) in cases {
        let midnight = date.midnight(&location).unwrap();
        assert_eq!(
            midnight.datetime(),
            DateTime::parse_from_rfc3339(expected).unwrap(),
            "{date}"
        );
        assert_eq!(midnight.location(), &location);
    }
}

// `start()`, `end()` and `midnight()` on a `BadiDateTime` are those of its
// date at its place.
#[test]
fn start_end_and_midnight_of_a_badi_date_time() {
    for date in dates() {
        let value = date
            .and_time(noon())
            .and_location(&littleton())
            .unwrap()
            .single()
            .unwrap();
        assert_eq!(value.start().unwrap(), date.start(&littleton()).unwrap());
        assert_eq!(value.end().unwrap(), date.end(&littleton()).unwrap());
        assert_eq!(
            value.midnight().unwrap(),
            date.midnight(&littleton()).unwrap()
        );
    }
}
