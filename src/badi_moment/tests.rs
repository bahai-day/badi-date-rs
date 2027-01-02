//! One moment at a location and the Badí‘ date in progress there.

use std::{assert_matches, cmp::Ordering, collections::HashSet};

use jiff::{
    SignedDuration, Timestamp,
    civil::{date, time},
};

use crate::{
    BadiDate, BadiMoment, BadiMonth, Error, Location,
    test_support::{location, moment, near_usno, world},
};

mod moments;
mod naw_ruz_around_the_world;
mod rollover;
mod sweep;
mod sweep_moves;
#[cfg(feature = "unstable-format")]
mod text;
mod whole_day_clock_changes;

// Gregorian moments past the end of 1155 BE (Naw-Rúz 1156, March 2999) are
// an error, never a panic. The last date, 19 ‘Alá’ 1155, ends at sunset on
// 19 March 2999.
#[test]
fn after_the_last_supported_year_is_err() {
    for supported in ["2999-03-01T12:00:00+03:30", "2999-03-19T12:00:00+03:30"] {
        assert_matches!(
            BadiMoment::at(moment(supported), &Location::TEHRAN),
            Ok(_),
            "{supported}"
        );
    }
    for after in [
        "2999-03-19T23:00:00+03:30",
        "2999-03-20T12:00:00+03:30",
        "2999-03-21T12:00:00+03:30",
        "2999-06-01T12:00:00+03:30",
        "3001-06-01T12:00:00+03:30",
    ] {
        assert_matches!(
            BadiMoment::at(moment(after), &Location::TEHRAN),
            Err(Error::DateNotSupported),
            "{after}"
        );
    }
}

// The day after a clock change, clock times have their dates. New York's
// clocks skipped 02:30 on 10 March 2024 and showed 01:30 twice on 3 November;
// Berlin's went forward on 31 March, Sydney's back on 7 April, and Cairo's
// forward at midnight on 26 April. Naw-Rúz 181 ended on 20 March, so 11 March
// is 9 days before it, 1 April its 13th day, 8 April its 20th, 27 April its
// 39th and 4 November its 230th.
#[test]
fn the_day_after_a_clock_change() {
    let new_york = location(40.7128, -74.0060, jiff::tz::get!("America/New_York"));
    let berlin = location(52.52, 13.405, jiff::tz::get!("Europe/Berlin"));
    let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
    let cairo = location(30.0444, 31.2357, jiff::tz::get!("Africa/Cairo"));
    for (place, text, (year, month, day)) in [
        (
            &new_york,
            "2024-03-11T02:30:00-04:00",
            (180, BadiMonth::Ala, 11),
        ),
        (
            &new_york,
            "2024-11-04T01:30:00-05:00",
            (181, BadiMonth::Qudrat, 2),
        ),
        (
            &berlin,
            "2024-04-01T02:30:00+02:00",
            (181, BadiMonth::Baha, 13),
        ),
        (
            &sydney,
            "2024-04-08T02:30:00+10:00",
            (181, BadiMonth::Jalal, 1),
        ),
        (
            &cairo,
            "2024-04-27T00:30:00+03:00",
            (181, BadiMonth::Jamal, 1),
        ),
    ] {
        assert_eq!(
            BadiMoment::at(moment(text), place).unwrap().badi_date(),
            BadiDate::new(year, month, day).unwrap(),
            "{text}"
        );
    }
}

// The same moment everywhere, though on two dates: equal, ordered as equal,
// and with one hash. A nanosecond later is another moment, after all of them.
#[test]
fn the_same_moment_everywhere_is_equal() {
    let moment = moment("2024-03-20T12:00:00Z");
    let here = BadiMoment::at(moment, &Location::TEHRAN).unwrap();
    let later = &here + SignedDuration::from_nanos(1);
    let mut dates = HashSet::from([here.badi_date()]);
    let mut moments = HashSet::from([here.clone()]);
    for (name, place) in world() {
        let there = BadiMoment::at(moment, &place).unwrap();
        assert_eq!(here, there, "{name}");
        assert_eq!(here.cmp(&there), Ordering::Equal, "{name}");
        assert!(there < later, "{name}");
        dates.insert(there.badi_date());
        moments.insert(there);
        assert_eq!(moments.len(), 1, "{name}");
    }
    assert_eq!(dates.len(), 2);
    moments.insert(later);
    assert_eq!(moments.len(), 2);
}

// On a `BadiMoment`, the sunrise of its date at its location, on the same
// date; the next date's sunrise comes from its end. Ṭihrán, 20 and 21 March
// 2026, from the US Naval Observatory.
#[test]
fn sunrise_of_a_badi_moment() {
    let noon = BadiMoment::at(moment("2026-03-20T12:00:00Z"), &Location::TEHRAN).unwrap();
    let today = noon.sunrise();
    near_usno(today.zoned_date_time().timestamp(), "2026-03-20T02:38Z");
    assert_eq!(today.badi_date(), noon.badi_date());
    assert_eq!(today.location(), noon.location());
    let tomorrow = noon.end().unwrap().sunrise();
    near_usno(tomorrow.zoned_date_time().timestamp(), "2026-03-21T02:37Z");
}

// The solar noon against the US Naval Observatory's upper transit
// (standard time, retrieved 23 and 27 December 2026 from
// https://aa.usno.navy.mil/api/rstt/oneday?date=DATE&coords=LAT,LON&tz=OFFSET&dst=false):
// Ṭihrán, Ushuaia and Sydney, where `noon` is the same one. Where the Sun does
// not rise, noon still comes: Tromsø, 21 December 2026, civil twilight 09:31
// to 13:53 (+01:00), noon midway, 11:42, while `standard_noon` is 12:00 on the
// clock.
#[test]
fn solar_noon() {
    let tehran = BadiMoment::at(moment("2026-03-20T12:00:00Z"), &Location::TEHRAN).unwrap();
    let noon = tehran.solar_noon();
    near_usno(noon.zoned_date_time().timestamp(), "2026-03-20T12:12+03:30");
    assert_eq!(noon.badi_date(), tehran.badi_date());
    assert_eq!(tehran.noon(), noon);

    let ushuaia = location(
        -54.8019,
        -68.3030,
        jiff::tz::get!("America/Argentina/Ushuaia"),
    );
    let noon = ushuaia.solar_noon(date(2026, 3, 20)).unwrap();
    near_usno(noon.timestamp(), "2026-03-20T13:41-03:00");
    assert_eq!(ushuaia.noon(date(2026, 3, 20)).unwrap(), noon);
    let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
    let noon = sydney.solar_noon(date(2026, 6, 21)).unwrap();
    near_usno(noon.timestamp(), "2026-06-21T11:57+10:00");
    assert_eq!(sydney.noon(date(2026, 6, 21)).unwrap(), noon);

    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    let tromso = BadiMoment::at(moment("2026-12-21T12:00:00Z"), &tromso).unwrap();
    near_usno(
        tromso.solar_noon().zoned_date_time().timestamp(),
        "2026-12-21T11:42+01:00",
    );
    assert_eq!(
        tromso.standard_noon().zoned_date_time().timestamp(),
        moment("2026-12-21T12:00:00+01:00")
    );
}

// Tromsø, beyond 60°, on the Badí‘ date that ends on 20 March 2026: the kept
// sunrise is 06:00 on the clock, but the real sunrise and sunset are 04:44
// and 17:02 UT (US Naval Observatory). The real sunset, 18:02 on the clock,
// comes after the date's kept end at 18:00, so it falls on the next date.
#[test]
fn real_sunrise_and_sunset_beyond_60() {
    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    let noon = BadiMoment::at(moment("2026-03-20T12:00:00Z"), &tromso).unwrap();
    assert_eq!(noon.sunrise().zoned_date_time().time(), time(6, 0, 0, 0));
    assert_eq!(
        noon.end().unwrap().zoned_date_time().timestamp(),
        moment("2026-03-20T18:00:00+01:00")
    );
    let sunrise = BadiMoment::at(noon.real_sunrise().unwrap(), &tromso).unwrap();
    near_usno(sunrise.zoned_date_time().timestamp(), "2026-03-20T04:44Z");
    assert_eq!(sunrise.badi_date(), noon.badi_date());
    let sunset = BadiMoment::at(noon.real_sunset().unwrap(), &tromso).unwrap();
    near_usno(sunset.zoned_date_time().timestamp(), "2026-03-20T17:02Z");
    assert_ne!(sunset.badi_date(), noon.badi_date());
}

// The last supported date, 19 ‘Alá’ 1155 BE, ends at a sunset that begins
// 1156 BE, which has no date in the crate. The Sun still sets then: in Ṭihrán
// at the end of the date. In Tromsø the solar noon is within 17 minutes (the
// most the Sun runs ahead or behind) of the mean noon at 18.9553° E, 10:44 UTC.
#[test]
fn real_sun_times_on_the_last_supported_date() {
    let last = BadiDate::new(1155, BadiMonth::Ala, 19).unwrap();

    let tehran = last.start(&Location::TEHRAN);
    let sunset: Timestamp = tehran.real_sunset().unwrap().into();
    let end = tehran.zoned_date_time().timestamp() + tehran.day_duration();
    assert_eq!(sunset, end);

    let tromso = last.start(&location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo")));
    let noon = tromso.solar_noon().zoned_date_time().timestamp();
    let mean_noon = moment("2999-03-19T10:44:00Z");
    assert!(
        (noon - mean_noon).abs() <= SignedDuration::from_mins(17),
        "{noon}"
    );
    let sunset: Timestamp = tromso.real_sunset().unwrap().into();
    assert!(noon < sunset, "{sunset}");
}

// Longyearbyen, 78° N: no real sunrise or sunset in the midnight sun of
// 21 June 2026 or the polar night of 21 December 2026.
#[test]
fn no_real_sunrise_or_sunset_in_the_polar_day_and_night() {
    let longyearbyen = location(78.2232, 15.6267, jiff::tz::get!("Arctic/Longyearbyen"));
    for noon in ["2026-06-21T12:00:00Z", "2026-12-21T12:00:00Z"] {
        let moment = BadiMoment::at(moment(noon), &longyearbyen).unwrap();
        assert_eq!(moment.real_sunrise(), None, "{noon}");
        assert_eq!(moment.real_sunset(), None, "{noon}");
    }
}
