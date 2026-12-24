//! One moment at a location and the Badí‘ date in progress there ("Types",
//! "When a day begins", "Conversions" and "Arithmetic" in `docs/design.md`).

use std::cmp::Ordering;

use chrono::{DateTime, MappedLocalTime, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{America::Denver, Asia::Tehran, Pacific::Apia, Tz};

use crate::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, Coordinates, Location, NaiveBadiDate,
    test_support::location,
};

mod any_clock;
mod clock_far_from_sun;
mod determinism;
mod moments;
mod naw_ruz_around_the_world;
mod rollover;
mod sweep;
mod sweep_moves;
mod whole_day_clock_changes;

fn littleton() -> Location {
    Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), Denver)
}

// Gregorian moments past the end of 1155 BE (Naw-Rúz 1156, March 2999) are
// an error, never a panic.
#[test]
fn after_the_last_supported_year_is_err() {
    let last_evening = Tehran.with_ymd_and_hms(2999, 3, 1, 12, 0, 0).unwrap();
    assert!(BadiDateTime::at(last_evening, Location::TEHRAN).is_ok());
    for (year, month) in [(2999, 6), (3001, 6)] {
        let date = Tehran.with_ymd_and_hms(year, month, 1, 12, 0, 0).unwrap();
        assert!(matches!(
            BadiDateTime::at(date, Location::TEHRAN),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}

// The day after a clock change in Denver: 02:30 on 10 March 2024 never
// happened and 01:30 on 3 November 2024 happened twice; the next day's
// clock times have their dates.
#[test]
fn the_day_after_a_clock_change() {
    let moment = Denver.with_ymd_and_hms(2024, 3, 11, 2, 30, 0).unwrap();
    assert_eq!(
        BadiDateTime::at(moment, littleton()).unwrap().date(),
        NaiveBadiDate::new(180, BadiMonth::Ala, 11).unwrap(),
    );
    let moment = Denver.with_ymd_and_hms(2024, 11, 4, 1, 30, 0).unwrap();
    assert_eq!(
        BadiDateTime::at(moment, littleton()).unwrap().date(),
        NaiveBadiDate::new(181, BadiMonth::Qudrat, 2).unwrap(),
    );
}

// The same moment in Denver and Edmonton, which share a UTC offset: equal,
// and ordered as equal.
#[test]
fn equality_agrees_with_ordering() {
    let moment = Denver.with_ymd_and_hms(2024, 3, 20, 12, 0, 0).unwrap();
    let edmonton = location(53.5461, -113.4938, chrono_tz::America::Edmonton);
    let here = BadiDateTime::at(moment, littleton()).unwrap();
    let there = BadiDateTime::at(moment, edmonton).unwrap();
    assert_eq!(here, there);
    assert_eq!(here.cmp(&there), Ordering::Equal);
}

// chrono can hold a leap second, 23:59:60, as a clock time. Placing it and
// moving it return a value or an error, never a panic.
#[test]
fn leap_second_clock_time() {
    let leap = NaiveTime::from_hms_nano_opt(23, 59, 59, 1_500_000_000).unwrap();
    let date = NaiveBadiDate::new(183, BadiMonth::Baha, 1).unwrap();
    let naive = date.and_time(leap);
    assert_eq!(naive.next_day().unwrap().time(), leap);
    if let MappedLocalTime::Single(moment) = naive.and_location(littleton()).unwrap() {
        let _ = moment.next_day();
        let _ = moment.next_feast();
    }
}

// On a `BadiDateTime`, the sunrise of its date at its location, on the same
// date; the next date's sunrise comes from its end. Ṭihrán, 20 and 21 March
// 2026: 02:38 and 02:37 UT (US Naval Observatory, rounded to the minute).
#[test]
fn sunrise_of_a_badi_date_time() {
    let near = |moment: BadiDateTime, h, m| {
        let usno = Utc.with_ymd_and_hms(2026, 3, 20, h, m, 0).unwrap();
        let off = (moment.datetime().with_timezone(&Utc) - usno).abs();
        assert!(off <= TimeDelta::minutes(1), "{}", moment.datetime());
    };
    let noon = Utc.with_ymd_and_hms(2026, 3, 20, 12, 0, 0).unwrap();
    let moment = BadiDateTime::at(noon, Location::TEHRAN).unwrap();
    let today = moment.sunrise().unwrap();
    near(today.clone(), 2, 38);
    assert_eq!(today.date(), moment.date());
    assert_eq!(today.location(), moment.location());
    let tomorrow = moment.end().unwrap().sunrise().unwrap();
    let usno = Utc.with_ymd_and_hms(2026, 3, 21, 2, 37, 0).unwrap();
    assert!((tomorrow.datetime().with_timezone(&Utc) - usno).abs() <= TimeDelta::minutes(1));
}

// The real solar noon against the US Naval Observatory's upper transit
// (rounded to the minute, standard time, retrieved 23 December 2026 from
// https://aa.usno.navy.mil/api/rstt/oneday?date=DATE&coords=LAT,LON&tz=OFFSET&dst=false):
// Ṭihrán 20 March 2026 12:12 (+03:30), Littleton 27 April 2026 11:58
// (−07:00), Sydney 21 June 2026 11:57 (+10:00). Where the Sun does not
// rise, noon still comes: Tromsø, 21 December 2026, civil twilight 09:31
// to 13:53 (+01:00), noon midway, 11:42, while the kept noon is 12:00 on
// the clock.
#[test]
fn real_solar_noon() {
    let near = |moment: DateTime<Tz>, usno: DateTime<Tz>| {
        assert!((moment - usno).abs() <= TimeDelta::minutes(1), "{moment}");
    };
    let at = |tz: Tz, y, m, d, h, min| tz.with_ymd_and_hms(y, m, d, h, min, 0).unwrap();
    let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();

    let moment = BadiDateTime::at(at(Tz::UTC, 2026, 3, 20, 12, 0), Location::TEHRAN).unwrap();
    let noon = moment.solar_noon().unwrap();
    near(noon.datetime(), at(Tz::Asia__Tehran, 2026, 3, 20, 12, 12));
    assert_eq!(noon.date(), moment.date());
    let real = moment.real_solar_noon().unwrap();
    assert_eq!(real.datetime(), noon.datetime());
    assert_eq!(real.date(), moment.date());

    let littleton = littleton().real_solar_noon(day(2026, 4, 27)).unwrap();
    near(
        littleton,
        at(Tz::Etc__GMTPlus7, 2026, 4, 27, 11, 58).with_timezone(&Denver),
    );
    let sydney = location(-33.8688, 151.2093, Tz::Australia__Sydney);
    near(
        sydney.real_solar_noon(day(2026, 6, 21)).unwrap(),
        at(Tz::Australia__Sydney, 2026, 6, 21, 11, 57),
    );

    let tromso = location(69.6492, 18.9553, Tz::Europe__Oslo);
    let moment = BadiDateTime::at(at(Tz::UTC, 2026, 12, 21, 12, 0), tromso).unwrap();
    near(
        moment.real_solar_noon().unwrap().datetime(),
        at(Tz::Europe__Oslo, 2026, 12, 21, 11, 42),
    );
    assert_eq!(
        moment.solar_noon().unwrap().datetime(),
        at(Tz::Europe__Oslo, 2026, 12, 21, 12, 0)
    );
}

// Tromsø, beyond 60°, on the Badí‘ date that ends on 20 March 2026: the kept
// sunrise is 06:00 on the clock, but the real sunrise and sunset are 04:44
// and 17:02 UT (US Naval Observatory, rounded to the minute). The real
// sunset, 18:02 on the clock, comes after the date's kept end at 18:00, so
// it falls on the next date.
#[test]
fn real_sunrise_and_sunset_beyond_60() {
    let near = |moment: &BadiDateTime, h, m| {
        let usno = Utc.with_ymd_and_hms(2026, 3, 20, h, m, 0).unwrap();
        let off = (moment.datetime().with_timezone(&Utc) - usno).abs();
        assert!(off <= TimeDelta::minutes(1), "{}", moment.datetime());
    };
    let tromso = location(69.6492, 18.9553, chrono_tz::Europe::Oslo);
    let noon = Utc.with_ymd_and_hms(2026, 3, 20, 12, 0, 0).unwrap();
    let moment = BadiDateTime::at(noon, tromso).unwrap();
    assert_eq!(
        moment.sunrise().unwrap().datetime().time(),
        NaiveTime::from_hms_opt(6, 0, 0).unwrap()
    );
    let sunrise = moment.real_sunrise().unwrap().unwrap();
    near(&sunrise, 4, 44);
    assert_eq!(sunrise.date(), moment.date());
    let sunset = moment.real_sunset().unwrap().unwrap();
    near(&sunset, 17, 2);
    assert_ne!(sunset.date(), moment.date());
}

// Longyearbyen, 78° N: no real sunrise or sunset in the midnight sun of
// 21 June 2026 or the polar night of 21 December 2026.
#[test]
fn no_real_sunrise_or_sunset_in_the_polar_day_and_night() {
    let longyearbyen = location(78.2232, 15.6267, chrono_tz::Arctic::Longyearbyen);
    for month in [6, 12] {
        let noon = Utc.with_ymd_and_hms(2026, month, 21, 12, 0, 0).unwrap();
        let moment = BadiDateTime::at(noon, longyearbyen).unwrap();
        assert_eq!(moment.real_sunrise().unwrap(), None, "{month}");
        assert_eq!(moment.real_sunset().unwrap(), None, "{month}");
    }
}

// Samoa's clocks skipped Friday 30 December 2011, so 19 Masá’il 168, which
// would end on it, never happens there ("whole_day_clock_changes.rs"), and
// neither does its midnight: an error, not the next day's midnight. The
// next date, 1 S͟haraf, has its midnight on Saturday.
#[test]
fn midnight_of_a_date_the_clock_skipped_never_happens() {
    let apia = location(-13.8333, -171.7667, Apia);
    let masail_19 = NaiveBadiDate::new(168, BadiMonth::Masail, 19).unwrap();
    assert_eq!(
        masail_19.midnight(apia),
        Err(BadiDateError::DateNeverHappens(masail_19.clone()))
    );
    let sharaf_1 = masail_19.next_day().unwrap();
    let midnight = sharaf_1.midnight(apia).unwrap();
    assert_eq!(midnight.date(), sharaf_1);
    assert_eq!(
        midnight.datetime(),
        Apia.with_ymd_and_hms(2011, 12, 31, 0, 0, 0).unwrap()
    );
    // From a moment on Thursday, moved onto the skipped date: the move
    // itself is the error.
    let thursday =
        BadiDateTime::at(Apia.with_ymd_and_hms(2011, 12, 29, 12, 0, 0).unwrap(), apia).unwrap();
    assert_eq!(
        thursday.next_day(),
        Err(BadiDateError::DateNeverHappens(masail_19))
    );
}

// 100° W kept on UTC: the clock is about 6 h 40 min ahead of the sun, so the
// sunset that begins 1 Bahá 1 BE comes after midnight on 21 March 1844
// (the US Naval Observatory gives 00:52 UT at 40° N, 100° W). At that
// midnight the date in progress is the one before 1 BE: an error, not a
// panic.
#[test]
fn midnight_before_the_first_date_is_an_error() {
    let far = location(40.0, -100.0, chrono_tz::UTC);
    let first = NaiveBadiDate::new(1, BadiMonth::Baha, 1).unwrap();
    let start = first.start(far).unwrap();
    assert_eq!(start.date(), first);
    assert!(matches!(
        start.midnight(),
        Err(BadiDateError::DateNotSupported)
    ));
}
