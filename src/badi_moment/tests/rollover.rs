//! One nanosecond across the start of a Badí‘ date: at its starting sunset
//! the date is the new one; a nanosecond before, the one before. Checked at
//! Naw-Rúz (into the year before), at 1 ‘Alá’ (back into Ayyám-i-Há, 4 or 5
//! days by the World Centre table), at 1 Ayyám-i-Há (back into Mulk), at
//! each month, and at the ends of the supported range. Midnight and sunrise
//! never change the date.

use std::assert_matches;

use jiff::{SignedDuration, ToSpan, civil::Date};

use crate::{
    BadiDate, BadiDateLike, BadiMoment, BadiMonth, BadiWeekday, Error, Location,
    test_support::{date, gregorian, location, official_years},
};

fn ns(n: i64) -> SignedDuration {
    SignedDuration::from_nanos(n)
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

/// At the moment `first` begins at `place`, the date is `first`; one
/// nanosecond (and one second) earlier it is `before`, whose end is that
/// same moment; one nanosecond later it is `first` again.
fn assert_rolls(name: &str, place: &Location, first: &BadiDate, before: &BadiDate) {
    let start = first.start(place);
    assert_eq!(start.badi_date(), *first, "{name} {first}");
    assert_eq!(start.after_sunset(), SignedDuration::ZERO, "{name} {first}");

    let just_before = start.checked_sub(ns(1)).unwrap();
    assert_eq!(just_before.badi_date(), *before, "{name} {first} − 1 ns");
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
        just_before.day_duration() - ns(1),
        "{name} {first}"
    );
    let same = BadiMoment::at(start.zoned_date_time().timestamp() - ns(1), place).unwrap();
    assert_eq!(same.badi_date(), *before, "{name} {first} − 1 ns");

    let second_before = start.checked_sub(SignedDuration::from_secs(1)).unwrap();
    assert_eq!(second_before.badi_date(), *before, "{name} {first} − 1 s");

    assert_eq!(
        just_before.checked_add(ns(1)).unwrap().badi_date(),
        *first,
        "{name} {first}"
    );
    assert_eq!(
        start.checked_add(ns(1)).unwrap().badi_date(),
        *first,
        "{name} {first} + 1 ns"
    );
}

// Naw-Rúz, every year of the World Centre table, at every place: a
// nanosecond before it begins is 19 ‘Alá’ of the year before. Naw-Rúz
// begins the evening before the Gregorian day in the table, on Saturday
// as Jalál, on Friday as Istiqlál.
#[test]
fn a_nanosecond_before_naw_ruz_is_the_year_before() {
    for official in official_years() {
        let naw_ruz = date(official.year, BadiMonth::Baha, 1);
        let last = date(official.year - 1, BadiMonth::Ala, 19);
        let evening = official.naw_ruz.yesterday().unwrap();
        assert_eq!(naw_ruz.weekday(), official.naw_ruz.weekday().into());
        assert_eq!(last.weekday(), evening.weekday().into());
        for (name, place) in places() {
            assert_rolls(name, &place, &naw_ruz, &last);
            let start = naw_ruz.start(&place);
            assert_eq!(
                start.zoned_date_time().date(),
                evening,
                "{name} {}: Naw-Rúz begins the evening before",
                official.year
            );
        }
    }
}

// 1 ‘Alá’, every year of the table: a nanosecond before is the last day of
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
        assert_matches!(
            BadiDate::new(year, BadiMonth::AyyamIHa, days + 1),
            Err(Error::DayInvalid { .. })
        );
        let first = date(year, BadiMonth::AyyamIHa, 1);
        let mulk = date(year, BadiMonth::Mulk, 19);
        assert_eq!(Date::from(first), official.ayyamiha_start);
        assert_eq!(Date::from(last), official.ayyamiha_end);
        for (name, place) in places() {
            assert_rolls(name, &place, &ala, &last);
            assert_rolls(name, &place, &first, &mulk);
        }
    }
}

// Every month of a year, and each day of Ayyám-i-Há: a nanosecond before
// day 1 is the last day of the one before.
#[test]
fn a_nanosecond_before_each_month() {
    for year in [174, 183, 221, 222, 300] {
        let months = BadiMonth::ALL;
        for &[previous, month] in months.array_windows() {
            let last = date(year, previous, previous.number_of_days(year).unwrap());
            for (name, place) in places() {
                assert_rolls(name, &place, &date(year, month, 1), &last);
            }
        }
        for day in 2..=BadiMonth::AyyamIHa.number_of_days(year).unwrap() {
            for (name, place) in places() {
                assert_rolls(
                    name,
                    &place,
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
    for (year, day) in [
        (2, "1845-03-21"),
        (57, "1900-03-21"),
        (100, "1943-03-21"),
        (157, "2000-03-21"),
        (171, "2014-03-21"),
        (172, "2015-03-21"),
    ] {
        let naw_ruz = date(year, BadiMonth::Baha, 1);
        assert_eq!(Date::from(naw_ruz), gregorian(day));
        let last = date(year - 1, BadiMonth::Ala, 19);
        for (name, place) in places() {
            assert_rolls(name, &place, &naw_ruz, &last);
        }
    }
}

// The first supported moment is the sunset that begins 1 Bahá 1 BE; a
// nanosecond before it is not supported. The last is a nanosecond before
// the sunset that ends 19 ‘Alá’ 1155 BE.
#[test]
fn the_ends_of_the_range() {
    let first = date(1, BadiMonth::Baha, 1);
    let last = date(1155, BadiMonth::Ala, 19);
    for (name, place) in places() {
        let start = first.start(&place);
        assert_eq!(start.badi_date(), first, "{name}");
        assert_matches!(
            start.checked_sub(ns(1)),
            Err(Error::DateNotSupported),
            "{name}"
        );
        assert_matches!(first.previous_day(), Err(Error::DateNotSupported));

        let end = Date::from(last);
        let at_end = BadiMoment::at(place.sunset(end).unwrap() - ns(1), &place).unwrap();
        assert_eq!(at_end.badi_date(), last, "{name}");
        assert_matches!(
            at_end.checked_add(ns(1)),
            Err(Error::DateNotSupported),
            "{name}"
        );
        assert_matches!(last.next_day(), Err(Error::DateNotSupported));
    }
}

// Nothing comes before 1 BE: the first evening with a sunset is the one
// that begins 1 Bahá 1 BE, 20 March 1844; every evening before it is not
// supported, in every kind of place.
#[test]
fn no_evening_before_the_first_year() {
    let first_evening = gregorian("1844-03-20");
    let first = date(1, BadiMonth::Baha, 1);
    for (name, place) in places() {
        assert_eq!(
            place.sunset(first_evening).unwrap().timestamp(),
            first.start(&place).zoned_date_time().timestamp(),
            "{name}"
        );
        for evening in ["1844-03-19", "1843-03-21", "1800-06-21", "0001-01-01"] {
            assert_matches!(
                place.sunset(gregorian(evening)),
                Err(Error::DateNotSupported),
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
    let first_day = gregorian("1844-03-21");
    let first = date(1, BadiMonth::Baha, 1);
    for (name, place) in places() {
        let start = first.start(&place).zoned_date_time().timestamp();
        let end = first.end(&place).unwrap().zoned_date_time().timestamp();
        for moment in [place.sunrise(first_day), place.solar_noon(first_day)] {
            let moment = moment.unwrap().timestamp();
            assert!(start < moment && moment < end, "{name} {moment}");
        }
        for day in ["1844-03-20", "1843-03-21", "1800-06-21", "0001-01-01"] {
            let date = gregorian(day);
            for result in [place.sunrise(date), place.solar_noon(date)] {
                assert_matches!(
                    result,
                    Err(Error::DateNotSupported),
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
                for moment in [day.standard_midnight(&place), day.sunrise(&place)] {
                    for delta in [ns(-1), ns(0), ns(1), SignedDuration::from_secs(1)] {
                        let near = moment.checked_add(delta).unwrap();
                        assert_eq!(near.badi_date(), day, "{name} {day} {delta}");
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
        let start = naw_ruz.start(&place);
        assert_eq!(start.weekday(), BadiWeekday::Jalal, "{name}");
        assert_eq!(
            start.checked_sub(ns(1)).unwrap().weekday(),
            BadiWeekday::Istiqlal,
            "{name}"
        );
        // Seven days later, Jalál again; one later, Jamál.
        let week = start.checked_add(7.days()).unwrap();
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
    let place = location(1.3521, 103.8198, jiff::tz::get!("Asia/Singapore"));
    let naw_ruz = date(183, BadiMonth::Baha, 1);
    let sunset = naw_ruz.start(&place).zoned_date_time().timestamp();
    let mut changes = 0;
    let mut previous = BadiMoment::at(sunset - ns(1_000), &place)
        .unwrap()
        .badi_date();
    for step in -999..1_000 {
        let now = BadiMoment::at(sunset + ns(step), &place)
            .unwrap()
            .badi_date();
        if now != previous {
            changes += 1;
            assert_eq!(step, 0);
            assert_eq!(now, naw_ruz);
        }
        previous = now;
    }
    assert_eq!(changes, 1);
}

// Moving a moment back a day from just after a Naw-Rúz sunset lands in
// ‘Alá’ of the year before; forward a day from just before it lands on
// Naw-Rúz.
#[test]
fn day_moves_across_naw_ruz_near_sunset() {
    for year in [173, 174, 183, 200, 221] {
        let naw_ruz = date(year, BadiMonth::Baha, 1);
        let last = date(year - 1, BadiMonth::Ala, 19);
        for (name, place) in places() {
            let start = naw_ruz.start(&place);
            let after = start.checked_add(ns(1)).unwrap();
            let back = after.previous_day().unwrap();
            assert_eq!(back.badi_date(), last, "{name} {year}");
            assert!(back >= last.start(&place), "{name} {year}");

            let before = start.checked_sub(ns(1)).unwrap();
            let forward = before.next_day().unwrap();
            assert_eq!(forward.badi_date(), naw_ruz, "{name} {year}");
            assert!(forward < naw_ruz.end(&place).unwrap(), "{name} {year}");
        }
    }
}
