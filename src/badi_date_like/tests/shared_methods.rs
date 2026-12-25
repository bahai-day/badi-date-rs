use crate::test_support::{TimeTestExt as _, cities, location};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
};
// Rules: "Types", "A clock time on a Badí‘ date, at a location" and
// "Arithmetic" in docs/design.md.

use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates,
    DayChangeAction, Location,
};

use crate::test_support::assert_moved;

fn littleton() -> Location {
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        jiff::tz::get!("America/Denver"),
    )
}

fn tehran() -> Location {
    Location::new(
        Coordinates::new(35.6892, 51.389).unwrap(),
        jiff::tz::get!("Asia/Tehran"),
    )
}

fn month(year: u16, month: u8, day: u16) -> BadiDate {
    BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
}

fn noon() -> Time {
    Time::from_hms_opt(12, 0, 0).unwrap()
}

/// Dates to start from: Naw-Rúz, a plain day, Ayyám-i-Há, the last day of
/// a year, a Holy Day.
fn dates() -> Vec<BadiDate> {
    vec![
        month(181, 1, 1),
        month(181, 5, 2),
        BadiDate::new(181, BadiMonth::AyyamIHa, 2).unwrap(),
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
            "with_year_month_day",
            Box::new(|d: &T| d.with_year_month_day(182, BadiMonth::AyyamIHa, 1)),
        ),
        (
            "with_day_of_year",
            Box::new(|d: &T| d.with_day_of_year(182, 100)),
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
            Box::new(|d: &T| d.add_months(3, DayChangeAction::LastInMonth)),
        ),
        ("add_years", Box::new(|d: &T| d.add_years(2))),
        ("next_month", Box::new(|d: &T| d.next_month())),
        ("previous_month", Box::new(|d: &T| d.previous_month())),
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
fn same_parts<T: BadiDateLike>(value: &T, date: &BadiDate) {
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

// Each method on a `BadiDateTime` gives the same date as on its
// `.date()`, and keeps the clock time.
#[test]
fn wall_clock_date_time_matches_its_date() {
    for date in dates() {
        let value = date.and_time(noon());
        same_parts(&value, &date);
        for ((name, on_value), (_, on_date)) in
            moves::<BadiDateTime>().into_iter().zip(moves::<BadiDate>())
        {
            let moved = on_value(&value);
            assert_eq!(
                moved.as_ref().ok().map(BadiDateTime::date),
                on_date(&date).ok(),
                "{name} on {date}"
            );
            if let Ok(moved) = moved {
                assert_eq!(moved.time(), noon(), "{name} on {date}");
            }
        }
    }
}

// Each method on a `BadiMoment` gives the same date as on its `.date()`,
// and keeps the share of the day and the `Location`.
#[test]
fn badi_moment_matches_its_date() {
    for ((city, place), date) in cities()
        .into_iter()
        .flat_map(|city| dates().into_iter().map(move |date| (city.clone(), date)))
    {
        let value = date
            .and_time(noon())
            .and_location(place)
            .unwrap()
            .one()
            .unwrap();
        same_parts(&value, &date);
        for ((name, on_value), (_, on_date)) in
            moves::<BadiMoment>().into_iter().zip(moves::<BadiDate>())
        {
            let moved = on_value(&value);
            assert_eq!(
                moved.as_ref().ok().map(BadiMoment::date),
                on_date(&date).ok(),
                "{name} on {date} in {city}"
            );
            if let Ok(target) = on_date(&date) {
                let context = format!("{name} on {date} in {city}");
                assert_moved(&context, &value, moved, &target);
            }
        }
    }
}

// Five seconds after the sunset that begins 2 Jamál or 2 Mas͟híyyat 183
// (April and September 2026), a day back lands just after the sunset a day
// earlier, on the 1st, though that clock time can come twice on the 1st
// (sunsets getting later) or never (getting earlier). April is one in the
// north and the other in the south; September the reverse.
#[test]
fn a_day_back_just_after_sunset() {
    for (city, place) in cities() {
        for number in [3, 11] {
            let first = month(183, number, 1);
            let from = month(183, number, 2)
                .start(place.clone())
                .unwrap()
                .checked_add(SignedDuration::from_secs(5))
                .unwrap();
            assert_eq!(from.date(), month(183, number, 2), "{city}");
            for moved in [
                from.previous_day(),
                from.with_day(1),
                from.add_days(-1),
                from.previous_feast(),
            ] {
                assert_moved(&format!("{first} in {city}"), &from, moved, &first);
            }
        }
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
            BadiDate::new(181, BadiMonth::AyyamIHa, 4).unwrap(),
            littleton(),
            "2025-02-28T00:00:00-07:00",
        ),
        (month(182, 1, 1), tehran(), "2025-03-20T00:00:00+03:30"),
        // Not from 0.2.7: the clock's own midnight on the same days.
        (
            month(182, 1, 1),
            location(27.7172, 85.324, jiff::tz::get!("Asia/Kathmandu")),
            "2025-03-20T00:00:00+05:45",
        ),
        (
            month(183, 4, 1),
            location(-36.8485, 174.7633, jiff::tz::get!("Pacific/Auckland")),
            "2026-05-17T00:00:00+12:00",
        ),
        (
            month(183, 11, 1),
            location(-23.5505, -46.6333, jiff::tz::get!("America/Sao_Paulo")),
            "2026-09-27T00:00:00-03:00",
        ),
    ];
    for (date, location, expected) in cases {
        let midnight = date.midnight(location.clone()).unwrap();
        assert_eq!(
            midnight.zoned().timestamp(),
            expected.parse::<Timestamp>().unwrap(),
            "{date}"
        );
        assert_eq!(midnight.location(), location);
    }
}

// `start()`, `end()` and `midnight()` on a `BadiMoment` are those of its
// date at its location.
#[test]
fn start_end_and_midnight_of_a_badi_moment() {
    for (city, place) in cities() {
        for date in dates() {
            let value = date
                .and_time(noon())
                .and_location(place.clone())
                .unwrap()
                .one()
                .unwrap();
            let place = || place.clone();
            assert_eq!(value.start(), date.start(place()).unwrap(), "{city}");
            assert_eq!(
                value.sunrise().unwrap(),
                date.sunrise(place()).unwrap(),
                "{city}"
            );
            assert_eq!(value.end().unwrap(), date.end(place()).unwrap(), "{city}");
            assert_eq!(
                value.midnight().unwrap(),
                date.midnight(place()).unwrap(),
                "{city}"
            );
        }
    }
}

// Work is suspended on the nine Holy Days, not on the two Significant
// Dates, a Feast or a day of the Fast. Dates for 183 B.E. from
// https://www.bahai.org/action/devotional-life/calendar.
#[test]
fn is_work_suspended() {
    let day = |text: &str| BadiDate::try_from(text.parse::<Date>().unwrap()).unwrap();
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
    assert!(naw_ruz.and_time(Time::MIN).is_work_suspended());
    assert!(naw_ruz.midnight(littleton()).unwrap().is_work_suspended());
}
