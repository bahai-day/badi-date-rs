use crate::test_support::DateTestExt as _;
use jiff::{
    SignedDuration,
    civil::{Date, Weekday},
};
// One nanosecond across the start of a Badí‘ date: at its starting sunset
// the date is the new one; a nanosecond before, the one before. Checked at
// Naw-Rúz (into the year before), at 1 ‘Alá (back into Ayyám-i-Há, 4 or 5
// days by the World Centre table), at 1 Ayyám-i-Há (back into Mulk), at
// each month, and at the ends of the supported range. Midnight and sunrise
// never change the date. Rules: "When a day begins", "Types" and
// "Supported range" in docs/design.md.

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMoment, BadiMonth, BadiWeekday, Location};

use crate::test_support::{location, official_years};

fn ns(n: i64) -> SignedDuration {
    SignedDuration::from_nanos(n)
}

fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
    BadiDate::new(year, month, day).unwrap()
}

/// The places: sunsets east and west, north and south, the first and last
/// time zones, and places where the day begins at a clock time.
fn places() -> Vec<(&'static str, Location)> {
    vec![
        ("Ṭihrán", Location::TEHRAN),
        (
            "Littleton",
            location(39.613319, -105.016647, jiff::tz::get!("America/Denver")),
        ),
        (
            "New York",
            location(40.7128, -74.0060, jiff::tz::get!("America/New_York")),
        ),
        (
            "Los Angeles",
            location(34.0522, -118.2437, jiff::tz::get!("America/Los_Angeles")),
        ),
        (
            "Honolulu",
            location(21.3069, -157.8583, jiff::tz::get!("Pacific/Honolulu")),
        ),
        (
            "Sydney",
            location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney")),
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati")),
        ),
        (
            "Fairbanks",
            location(64.8378, -147.7164, jiff::tz::get!("America/Anchorage")),
        ),
        (
            "Helsinki",
            location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki")),
        ),
        (
            "Murmansk",
            location(68.9585, 33.0827, jiff::tz::get!("Europe/Moscow")),
        ),
        (
            "Troll",
            location(-72.0117, 2.5350, jiff::tz::get!("Antarctica/Troll")),
        ),
    ]
}

/// Jalál is Saturday … Istiqlál is Friday: the weekday of the Gregorian
/// day a Badí‘ date ends on.
fn badi_weekday(day: Date) -> BadiWeekday {
    match day.weekday() {
        Weekday::Saturday => BadiWeekday::Jalal,
        Weekday::Sunday => BadiWeekday::Jamal,
        Weekday::Monday => BadiWeekday::Kamal,
        Weekday::Tuesday => BadiWeekday::Fidal,
        Weekday::Wednesday => BadiWeekday::Idal,
        Weekday::Thursday => BadiWeekday::Istijlal,
        Weekday::Friday => BadiWeekday::Istiqlal,
    }
}

/// At the moment `first` begins at `place`, the date is `first`; one
/// nanosecond (and one second) earlier it is `before`, whose end is that
/// same moment; one nanosecond later it is `first` again.
fn assert_rolls(name: &str, place: Location, first: &BadiDate, before: &BadiDate) {
    let start = first.start(place.clone()).unwrap();
    assert_eq!(start.date(), *first, "{name} {first}");
    assert_eq!(start.after_sunset(), SignedDuration::ZERO, "{name} {first}");

    let just_before = start.checked_sub(ns(1)).unwrap();
    assert_eq!(just_before.date(), *before, "{name} {first} − 1 ns");
    assert_eq!(just_before.year(), before.year(), "{name} {first} − 1 ns");
    assert_eq!(just_before.month(), before.month(), "{name} {first} − 1 ns");
    assert_eq!(just_before.day(), before.day(), "{name} {first} − 1 ns");
    assert_eq!(
        just_before.weekday(),
        before.weekday(),
        "{name} {first} − 1 ns"
    );
    assert_eq!(just_before.end().unwrap(), start, "{name} {first}");
    assert_eq!(
        just_before.after_sunset(),
        just_before.day_length() - ns(1),
        "{name} {first}"
    );
    let same = BadiMoment::at(start.zoned().timestamp() - ns(1), place.clone()).unwrap();
    assert_eq!(same.date(), *before, "{name} {first} − 1 ns");

    let second_before = start.checked_sub(SignedDuration::from_secs(1)).unwrap();
    assert_eq!(second_before.date(), *before, "{name} {first} − 1 s");

    assert_eq!(
        just_before.checked_add(ns(1)).unwrap().date(),
        *first,
        "{name} {first}"
    );
    assert_eq!(
        start.checked_add(ns(1)).unwrap().date(),
        *first,
        "{name} {first} + 1 ns"
    );
}

// Naw-Rúz, every year of the World Centre table, at every place: a
// nanosecond before it begins is 19 ‘Alá of the year before. Naw-Rúz
// begins the evening before the Gregorian day in the table, on Saturday
// as Jalál, on Friday as Istiqlál.
#[test]
fn a_nanosecond_before_naw_ruz_is_the_year_before() {
    for official in official_years() {
        let naw_ruz = date(official.year, BadiMonth::Baha, 1);
        let last = date(official.year - 1, BadiMonth::Ala, 19);
        assert_eq!(naw_ruz.weekday(), badi_weekday(official.naw_ruz));
        assert_eq!(
            last.weekday(),
            badi_weekday(official.naw_ruz.yesterday().unwrap())
        );
        for (name, place) in places() {
            assert_rolls(name, place.clone(), &naw_ruz, &last);
            let start = naw_ruz.start(place.clone()).unwrap();
            assert_eq!(
                start.zoned().date(),
                official.naw_ruz.yesterday().unwrap(),
                "{name} {}: Naw-Rúz begins the evening before",
                official.year
            );
        }
    }
}

// 1 ‘Alá, every year of the table: a nanosecond before is the last day of
// Ayyám-i-Há, the 4th or the 5th as the table gives. 1 Ayyám-i-Há: a
// nanosecond before is 19 Mulk.
#[test]
fn a_nanosecond_before_ala_is_the_last_day_of_ayyamiha() {
    for official in official_years() {
        let days = (official.ayyamiha_end - official.ayyamiha_start).get_days() as u16 + 1;
        assert!(days == 4 || days == 5, "{}: {days}", official.year);
        let year = official.year;
        let ala = date(year, BadiMonth::Ala, 1);
        let last = date(year, BadiMonth::AyyamIHa, days);
        assert!(BadiDate::new(year, BadiMonth::AyyamIHa, days + 1).is_err());
        let first = date(year, BadiMonth::AyyamIHa, 1);
        let mulk = date(year, BadiMonth::Mulk, 19);
        assert_eq!(Date::from(first), official.ayyamiha_start);
        assert_eq!(Date::from(last), official.ayyamiha_end);
        for (name, place) in places() {
            assert_rolls(name, place.clone(), &ala, &last);
            assert_rolls(name, place.clone(), &first, &mulk);
        }
    }
}

// Every month of a year, and each day of Ayyám-i-Há: a nanosecond before
// day 1 is the last day of the one before.
#[test]
fn a_nanosecond_before_each_month() {
    for year in [174, 183, 221, 222, 300] {
        let months = BadiMonth::ALL;
        for pair in months.windows(2) {
            let (previous, month) = (pair[0], pair[1]);
            let last = date(year, previous, previous.number_of_days(year).unwrap());
            for (name, place) in places() {
                assert_rolls(name, place.clone(), &date(year, month, 1), &last);
            }
        }
        for day in 2..=BadiMonth::AyyamIHa.number_of_days(year).unwrap() {
            for (name, place) in places() {
                assert_rolls(
                    name,
                    place,
                    &date(year, BadiMonth::AyyamIHa, day),
                    &date(year, BadiMonth::AyyamIHa, day - 1),
                );
            }
        }
    }
}

// Before the World Centre table: Naw-Rúz on 21 March, from 2 BE (1845,
// local mean time on the clocks) through 171 BE, and from 171 into 172.
#[test]
fn a_nanosecond_before_naw_ruz_in_early_years() {
    for year in [2, 57, 100, 157, 171, 172] {
        let naw_ruz = date(year, BadiMonth::Baha, 1);
        assert_eq!(
            Date::from(naw_ruz),
            Date::from_ymd_opt(1843 + i32::from(year), 3, 21).unwrap()
        );
        let last = date(year - 1, BadiMonth::Ala, 19);
        for (name, place) in places() {
            assert_rolls(name, place.clone(), &naw_ruz, &last);
        }
    }
}

// The first supported moment is the sunset that begins 1 Bahá 1 BE; a
// nanosecond before it is not supported. The last is a nanosecond before
// the sunset that ends 19 ‘Alá 1155 BE.
#[test]
fn the_ends_of_the_range() {
    let first = date(1, BadiMonth::Baha, 1);
    let last = date(1155, BadiMonth::Ala, 19);
    for (name, place) in places() {
        let start = first.start(place.clone()).unwrap();
        assert_eq!(start.date(), first, "{name}");
        assert!(
            matches!(
                start.checked_sub(ns(1)),
                Err(BadiDateError::DateNotSupported)
            ),
            "{name}"
        );
        assert!(matches!(
            first.previous_day(),
            Err(BadiDateError::DateNotSupported)
        ));

        let end = Date::from(last);
        let at_end = BadiMoment::at(place.sunset(end).unwrap() - ns(1), place.clone()).unwrap();
        assert_eq!(at_end.date(), last, "{name}");
        assert!(
            matches!(
                at_end.checked_add(ns(1)),
                Err(BadiDateError::DateNotSupported)
            ),
            "{name}"
        );
        assert!(matches!(
            last.next_day(),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}

// Nothing comes before 1 BE: the first evening with a sunset is the one
// that begins 1 Bahá 1 BE, 20 March 1844; every evening before it is not
// supported, in every kind of place.
#[test]
fn no_evening_before_the_first_year() {
    let first_evening = Date::from_ymd_opt(1844, 3, 20).unwrap();
    let first = date(1, BadiMonth::Baha, 1);
    for (name, place) in places() {
        assert_eq!(
            place.sunset(first_evening).unwrap().timestamp(),
            first.start(place.clone()).unwrap().zoned().timestamp(),
            "{name}"
        );
        for (y, m, d) in [(1844, 3, 19), (1843, 3, 21), (1800, 6, 21), (1, 1, 1)] {
            let evening = Date::from_ymd_opt(y, m, d).unwrap();
            assert!(
                matches!(place.sunset(evening), Err(BadiDateError::DateNotSupported)),
                "{name} {evening}"
            );
        }
    }
}

// The first sunrise and solar noon are those of 1 Bahá 1 BE, 21 March 1844,
// inside that date; every one before them is not supported, in every kind
// of place.
#[test]
fn no_sunrise_or_solar_noon_before_the_first_year() {
    let first_day = Date::from_ymd_opt(1844, 3, 21).unwrap();
    let first = date(1, BadiMonth::Baha, 1);
    for (name, place) in places() {
        let start = first.start(place.clone()).unwrap().zoned().timestamp();
        let end = first.end(place.clone()).unwrap().zoned().timestamp();
        for moment in [place.sunrise(first_day), place.solar_noon(first_day)] {
            let moment = moment.unwrap().timestamp();
            assert!(start < moment && moment < end, "{name} {moment}");
        }
        for (y, m, d) in [(1844, 3, 20), (1843, 3, 21), (1800, 6, 21), (1, 1, 1)] {
            let day = Date::from_ymd_opt(y, m, d).unwrap();
            for result in [place.sunrise(day), place.solar_noon(day)] {
                assert!(
                    matches!(result, Err(BadiDateError::DateNotSupported)),
                    "{name} {day}: {result:?}"
                );
            }
        }
    }
}

// Midnight and sunrise fall inside a Badí‘ date: a nanosecond either side
// is the same date and weekday.
#[test]
fn midnight_and_sunrise_do_not_change_the_date() {
    for year in [172, 183, 221] {
        for day in [
            date(year, BadiMonth::Baha, 1),
            date(year, BadiMonth::AyyamIHa, 1),
            date(year, BadiMonth::Ala, 2),
            date(year, BadiMonth::Ala, 19),
        ] {
            for (name, place) in places() {
                for moment in [
                    day.midnight(place.clone()).unwrap(),
                    day.sunrise(place.clone()).unwrap(),
                ] {
                    for delta in [ns(-1), ns(0), ns(1), SignedDuration::from_secs(1)] {
                        let near = moment.checked_add(delta).unwrap();
                        assert_eq!(near.date(), day, "{name} {day} {delta}");
                        assert_eq!(near.weekday(), day.weekday(), "{name} {day} {delta}");
                    }
                }
            }
        }
    }
}

// The week rolls over at sunset: the date that ends on Saturday 21 March
// 2026 (Naw-Rúz 183) is Jalál, and the one before it Istiqlál.
#[test]
fn the_week_rolls_over_at_sunset() {
    let naw_ruz = date(183, BadiMonth::Baha, 1);
    for (name, place) in places() {
        let start = naw_ruz.start(place.clone()).unwrap();
        assert_eq!(start.weekday(), BadiWeekday::Jalal, "{name}");
        assert_eq!(
            start.checked_sub(ns(1)).unwrap().weekday(),
            BadiWeekday::Istiqlal,
            "{name}"
        );
        // Seven days later, Jalál again; one later, Jamál.
        let week = start.add_days(7).unwrap();
        assert_eq!(week.weekday(), BadiWeekday::Jalal, "{name}");
        assert_eq!(
            week.next_day().unwrap().weekday(),
            BadiWeekday::Jamal,
            "{name}"
        );
    }
}

// Stepping a nanosecond at a time across a sunset, through the whole
// second around it, the date changes once, at the sunset.
#[test]
fn every_nanosecond_step_near_sunset_changes_the_date_once() {
    let place = location(39.613319, -105.016647, jiff::tz::get!("America/Denver"));
    let naw_ruz = date(183, BadiMonth::Baha, 1);
    let sunset = naw_ruz.start(place.clone()).unwrap().zoned().timestamp();
    let mut changes = 0;
    let mut previous = BadiMoment::at(sunset - ns(1_000), place.clone())
        .unwrap()
        .date();
    for step in -999..1_000 {
        let now = BadiMoment::at(sunset + ns(step), place.clone())
            .unwrap()
            .date();
        if now != previous {
            changes += 1;
            assert_eq!(step, 0);
            assert_eq!(now, naw_ruz);
        }
        previous = now;
    }
    assert_eq!(changes, 1);
}

// Moving a date time back a day from just after a Naw-Rúz sunset lands in
// ‘Alá of the year before; forward a day from just before it lands on
// Naw-Rúz.
#[test]
fn day_moves_across_naw_ruz_near_sunset() {
    for year in [173, 174, 183, 200, 221] {
        let naw_ruz = date(year, BadiMonth::Baha, 1);
        let last = date(year - 1, BadiMonth::Ala, 19);
        for (name, place) in places() {
            let start = naw_ruz.start(place.clone()).unwrap();
            let after = start.checked_add(ns(1)).unwrap();
            let back = after.previous_day().unwrap();
            assert_eq!(back.date(), last, "{name} {year}");
            assert!(back >= last.start(place.clone()).unwrap(), "{name} {year}");

            let before = start.checked_sub(ns(1)).unwrap();
            let forward = before.next_day().unwrap();
            assert_eq!(forward.date(), naw_ruz, "{name} {year}");
            assert!(
                forward < naw_ruz.end(place.clone()).unwrap(),
                "{name} {year}"
            );
        }
    }
}
