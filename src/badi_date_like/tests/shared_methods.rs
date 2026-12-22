// Rules: "Types", "A clock time on a Badí‘ date, at a location" and
// "Arithmetic" in docs/design.md.

use crate::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, DayChangeAction, Location,
    NaiveBadiDate, NaiveBadiDateTime,
};
use chrono::{DateTime, NaiveTime, TimeZone};
use chrono_tz::{America::Denver, Asia::Tehran, Tz};

use crate::test_support::assert_moved;

fn littleton() -> Location {
    Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver)
}

fn tehran() -> Location {
    Location::new(Coordinates::new(35.6892, 51.389).unwrap(), Tehran)
}

fn month(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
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
            Box::new(|d: &T| d.with_month(BadiMonth::Kalimat)),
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
// and keeps the share of the day and the `Location`.
#[test]
fn badi_date_time_matches_its_date() {
    for date in dates() {
        let value = date
            .and_time(noon())
            .and_location(littleton())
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
            if let Ok(target) = on_date(&date) {
                assert_moved(&format!("{name} on {date}"), &value, moved, &target);
            }
        }
    }
}

fn denver(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Tz> {
    Denver.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

// Just after sunset on 29 April 2026 in Littleton (2 Jamál 183 has begun)
// a day back lands just after the sunset a day earlier, on 1 Jamál, though
// 19:51 happens twice that date (sunsets getting later).
#[test]
fn a_day_back_just_after_sunset_as_days_lengthen() {
    let from = BadiDateTime::at(denver(2026, 4, 29, 19, 51), littleton()).unwrap();
    assert_eq!(from.date(), month(183, 3, 2));
    for moved in [from.previous_day(), from.with_day(1), from.add_days(-1)] {
        assert_moved("1 Jamál", &from, moved, &month(183, 3, 1));
    }
}

// Just after sunset on 27 September 2026 (2 Mas͟híyyat 183 has begun), a
// day back lands just after the earlier sunset, on 1 Mas͟híyyat, though
// 18:50 never happens that date (sunsets getting earlier).
#[test]
fn a_day_back_just_after_sunset_as_days_shorten() {
    let from = BadiDateTime::at(denver(2026, 9, 27, 18, 50), littleton()).unwrap();
    assert_eq!(from.date(), month(183, 11, 2));
    for moved in [from.previous_day(), from.with_day(1), from.previous_feast()] {
        assert_moved("1 Mas͟híyyat", &from, moved, &month(183, 11, 1));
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
        let midnight = date.midnight(location).unwrap();
        assert_eq!(
            midnight.datetime(),
            DateTime::parse_from_rfc3339(expected).unwrap(),
            "{date}"
        );
        assert_eq!(midnight.location(), location);
    }
}

// `start()`, `end()` and `midnight()` on a `BadiDateTime` are those of its
// date at its location.
#[test]
fn start_end_and_midnight_of_a_badi_date_time() {
    for date in dates() {
        let value = date
            .and_time(noon())
            .and_location(littleton())
            .unwrap()
            .single()
            .unwrap();
        let start: BadiDateTime = value.start();
        let sunrise = value.sunrise().unwrap();
        let midnight = value.midnight().unwrap();
        assert_eq!(start, date.start(littleton()).unwrap());
        assert_eq!(sunrise, date.sunrise(littleton()).unwrap());
        assert_eq!(value.end().unwrap(), date.end(littleton()).unwrap());
        assert_eq!(midnight, date.midnight(littleton()).unwrap());

        let mapped: chrono::MappedLocalTime<BadiDateTime> =
            date.and_time(noon()).and_location(littleton()).unwrap();
        assert_eq!(mapped.single().unwrap().start(), start);
    }
}

// Work is suspended on the nine Holy Days, not on the two Significant
// Dates, a Feast or a day of the Fast. Dates for 183 B.E. from
// https://www.bahai.org/action/devotional-life/calendar.
#[test]
fn is_work_suspended() {
    let day =
        |text: &str| NaiveBadiDate::try_from(text.parse::<chrono::NaiveDate>().unwrap()).unwrap();
    for suspended in [
        "2026-03-21", // Naw-Rúz
        "2026-04-21", // First Day of Riḍván
        "2026-05-24", // Declaration of the Báb
        "2026-11-10", // Birth of the Báb
        "2026-11-11", // Birth of Bahá’u’lláh
    ] {
        assert!(day(suspended).is_work_suspended(), "{suspended}");
    }
    for not_suspended in [
        "2026-11-26", // Day of the Covenant
        "2026-11-28", // Ascension of ‘Abdu’l-Bahá
        "2026-04-09", // Feast of Jalál
        "2027-03-05", // the Fast
        "2026-03-22", // no event
    ] {
        assert!(!day(not_suspended).is_work_suspended(), "{not_suspended}");
    }
    // The same on the other date types.
    let naw_ruz = day("2026-03-21");
    assert!(naw_ruz.and_time(NaiveTime::MIN).is_work_suspended());
    assert!(naw_ruz.midnight(littleton()).unwrap().is_work_suspended());
}
