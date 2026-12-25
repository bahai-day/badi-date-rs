use crate::test_support::{
    DateTestExt as _, TimeTestExt as _, TimeZoneTestExt as _, ZonedTestExt as _,
};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
};
// One moment at a location and the Badí‘ date in progress there ("Types",
// "When a day begins", "Conversions" and "Arithmetic" in `docs/design.md`).

use std::cmp::Ordering;

use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiMoment, BadiMonth, Coordinates, Location,
    test_support::{location, world},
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
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        jiff::tz::get!("America/Denver"),
    )
}

// Gregorian moments past the end of 1155 BE (Naw-Rúz 1156, March 2999) are
// an error, never a panic.
#[test]
fn after_the_last_supported_year_is_err() {
    let last_evening = jiff::tz::get!("Asia/Tehran")
        .at_ymd_hms(2999, 3, 1, 12, 0, 0)
        .unwrap();
    assert!(BadiMoment::at(last_evening, &Location::TEHRAN).is_ok());
    for (year, month) in [(2999, 6), (3001, 6)] {
        let date = jiff::tz::get!("Asia/Tehran")
            .at_ymd_hms(year, month, 1, 12, 0, 0)
            .unwrap();
        assert!(matches!(
            BadiMoment::at(date, &Location::TEHRAN),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}

// The day after a clock change in America/Denver: 02:30 on 10 March 2024 never
// happened and 01:30 on 3 November 2024 happened twice; the next day's
// clock times have their dates.
#[test]
fn the_day_after_a_clock_change() {
    let moment = jiff::tz::get!("America/Denver")
        .at_ymd_hms(2024, 3, 11, 2, 30, 0)
        .unwrap();
    assert_eq!(
        BadiMoment::at(moment, &littleton()).unwrap().date(),
        BadiDate::new(180, BadiMonth::Ala, 11).unwrap(),
    );
    let moment = jiff::tz::get!("America/Denver")
        .at_ymd_hms(2024, 11, 4, 1, 30, 0)
        .unwrap();
    assert_eq!(
        BadiMoment::at(moment, &littleton()).unwrap().date(),
        BadiDate::new(181, BadiMonth::Qudrat, 2).unwrap(),
    );
    // Berlin's clocks went forward on 31 March 2024, Sydney's back on
    // 7 April, and Cairo's forward at midnight on 26 April. Naw-Rúz 181
    // ended on 20 March, so 1 April is its 13th day, 8 April its 20th and
    // 27 April its 39th.
    for (place, (month, day, hour), expected) in [
        (
            location(52.52, 13.405, jiff::tz::get!("Europe/Berlin")),
            (4, 1, 2),
            (BadiMonth::Baha, 13),
        ),
        (
            location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney")),
            (4, 8, 2),
            (BadiMonth::Jalal, 1),
        ),
        (
            location(30.0444, 31.2357, jiff::tz::get!("Africa/Cairo")),
            (4, 27, 0),
            (BadiMonth::Jamal, 1),
        ),
    ] {
        let moment = place
            .time_zone()
            .at_ymd_hms(2024, month, day, hour, 30, 0)
            .unwrap();
        assert_eq!(
            BadiMoment::at(moment, &place).unwrap().date(),
            BadiDate::new(181, expected.0, expected.1).unwrap(),
        );
    }
}

// The same moment everywhere: equal, and ordered as equal.
#[test]
fn equality_agrees_with_ordering() {
    let moment = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2024, 3, 20, 12, 0, 0)
        .unwrap();
    let here = BadiMoment::at(moment, &Location::TEHRAN).unwrap();
    for (name, place) in world() {
        let there = BadiMoment::at(moment, &place).unwrap();
        assert_eq!(here, there, "{name}");
        assert_eq!(here.cmp(&there), Ordering::Equal, "{name}");
    }
}

// Chrono can hold a leap second, 23:59:60. It is rejected explicitly.
#[cfg(feature = "chrono-compat")]
#[test]
fn leap_second_clock_time() {
    let leap = chrono::NaiveTime::from_hms_nano_opt(23, 59, 59, 1_500_000_000).unwrap();
    let day = chrono::NaiveDate::from_ymd_opt(2016, 12, 31).unwrap();
    assert!(matches!(
        BadiMoment::at_chrono(day.and_time(leap).and_utc(), &littleton()),
        Err(crate::BadiDateError::LeapSecondNotSupported)
    ));
}

// On a `BadiMoment`, the sunrise of its date at its location, on the same
// date; the next date's sunrise comes from its end. Ṭihrán, 20 and 21 March
// 2026: 02:38 and 02:37 UT (US Naval Observatory, rounded to the minute).
#[test]
fn sunrise_of_a_badi_date_time() {
    let near = |moment: BadiMoment, h, m| {
        let usno = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 3, 20, h, m, 0)
            .unwrap();
        let off = (moment
            .zoned()
            .timestamp()
            .with_timezone(&jiff::tz::TimeZone::UTC)
            - usno)
            .abs();
        assert!(
            off <= SignedDuration::from_mins(1),
            "{}",
            moment.zoned().timestamp()
        );
    };
    let noon = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 20, 12, 0, 0)
        .unwrap();
    let moment = BadiMoment::at(noon, &Location::TEHRAN).unwrap();
    let today = moment.sunrise();
    near(today.clone(), 2, 38);
    assert_eq!(today.date(), moment.date());
    assert_eq!(today.location(), moment.location());
    let tomorrow = moment.end().unwrap().sunrise();
    let usno = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 21, 2, 37, 0)
        .unwrap();
    assert!(
        (tomorrow
            .zoned()
            .timestamp()
            .with_timezone(&jiff::tz::TimeZone::UTC)
            - usno)
            .abs()
            <= SignedDuration::from_mins(1)
    );
}

// The real solar noon against the US Naval Observatory's upper transit
// (rounded to the minute, standard time, retrieved 23 December 2026 from
// https://aa.usno.navy.mil/api/rstt/oneday?date=DATE&coords=LAT,LON&tz=OFFSET&dst=false):
// Ṭihrán 20 March 2026 12:12 (+03:30), Littleton 27 April 2026 11:58
// (−07:00), Australia/Sydney 21 June 2026 11:57 (+10:00). Where the Sun does not
// rise, noon still comes: Tromsø, 21 December 2026, civil twilight 09:31
// to 13:53 (+01:00), noon midway, 11:42, while the kept noon is 12:00 on
// the clock.
#[test]
fn real_solar_noon() {
    let near = |moment: Timestamp, usno: Timestamp| {
        assert!(
            (moment - usno).abs() <= SignedDuration::from_mins(1),
            "{moment}"
        );
    };
    let at = |tz: jiff::tz::TimeZone, y, m, d, h, min| tz.at_ymd_hms(y, m, d, h, min, 0).unwrap();
    let day = |y, m, d| Date::from_ymd_opt(y, m, d).unwrap();

    let moment = BadiMoment::at(
        at(jiff::tz::TimeZone::UTC, 2026, 3, 20, 12, 0),
        &Location::TEHRAN,
    )
    .unwrap();
    let noon = moment.solar_noon();
    near(
        noon.zoned().timestamp(),
        at(jiff::tz::get!("Asia/Tehran"), 2026, 3, 20, 12, 12),
    );
    assert_eq!(noon.date(), moment.date());
    let real = moment.real_solar_noon();
    assert_eq!(real.timestamp(), noon.zoned().timestamp());
    let there = BadiMoment::at(real, &Location::TEHRAN).unwrap();
    assert_eq!(there.date(), moment.date());

    let littleton = littleton().real_solar_noon(day(2026, 4, 27)).unwrap();
    near(
        littleton.timestamp(),
        at(jiff::tz::get!("Etc/GMT+7"), 2026, 4, 27, 11, 58)
            .with_timezone(&jiff::tz::get!("America/Denver")),
    );
    let sydney = location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney"));
    near(
        sydney
            .real_solar_noon(day(2026, 6, 21))
            .unwrap()
            .timestamp(),
        at(jiff::tz::get!("Australia/Sydney"), 2026, 6, 21, 11, 57),
    );

    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    let moment = BadiMoment::at(at(jiff::tz::TimeZone::UTC, 2026, 12, 21, 12, 0), &tromso).unwrap();
    near(
        moment.real_solar_noon().timestamp(),
        at(jiff::tz::get!("Europe/Oslo"), 2026, 12, 21, 11, 42),
    );
    assert_eq!(
        moment.solar_noon().zoned().timestamp(),
        at(jiff::tz::get!("Europe/Oslo"), 2026, 12, 21, 12, 0)
    );
}

// Tromsø, beyond 60°, on the Badí‘ date that ends on 20 March 2026: the kept
// sunrise is 06:00 on the clock, but the real sunrise and sunset are 04:44
// and 17:02 UT (US Naval Observatory, rounded to the minute). The real
// sunset, 18:02 on the clock, comes after the date's kept end at 18:00, so
// it falls on the next date.
#[test]
fn real_sunrise_and_sunset_beyond_60() {
    let near = |moment: &BadiMoment, h, m| {
        let usno = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 3, 20, h, m, 0)
            .unwrap();
        let off = (moment
            .zoned()
            .timestamp()
            .with_timezone(&jiff::tz::TimeZone::UTC)
            - usno)
            .abs();
        assert!(
            off <= SignedDuration::from_mins(1),
            "{}",
            moment.zoned().timestamp()
        );
    };
    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    let noon = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, 20, 12, 0, 0)
        .unwrap();
    let moment = BadiMoment::at(noon, &tromso).unwrap();
    assert_eq!(
        moment.sunrise().zoned().time(),
        Time::from_hms_opt(6, 0, 0).unwrap()
    );
    let sunrise = BadiMoment::at(moment.real_sunrise().unwrap(), &tromso).unwrap();
    near(&sunrise, 4, 44);
    assert_eq!(sunrise.date(), moment.date());
    let sunset = BadiMoment::at(moment.real_sunset().unwrap(), &tromso).unwrap();
    near(&sunset, 17, 2);
    assert_ne!(sunset.date(), moment.date());
}

// The last supported date, 19 ‘Alá’ 1155 BE, ends at a sunset that begins
// 1156 BE, which has no date in the crate. The Sun still sets then: in Ṭihrán
// at the end of the date. On a clock 13 hours behind Tromsø's, the solar noon
// also comes after the date's end at 18:00. It is within 17 minutes (the most
// the Sun runs ahead or behind) of the mean noon at 18.9553° E, 10:44 UTC.
#[test]
fn real_sun_times_on_the_last_supported_date() {
    let last = BadiDate::new(1155, BadiMonth::Ala, 19).unwrap();

    let tehran = last.start(&Location::TEHRAN).unwrap();
    let sunset: Timestamp = tehran.real_sunset().unwrap().into();
    let end = tehran.zoned().timestamp() + tehran.day_duration();
    assert_eq!(sunset, end);

    let behind = jiff::tz::TimeZone::fixed(jiff::tz::offset(-12));
    let tromso = last.start(&location(69.6492, 18.9553, behind)).unwrap();
    let noon: Timestamp = tromso.real_solar_noon().into();
    let mean_noon = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2999, 3, 20, 10, 44, 0)
        .unwrap();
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
    for month in [6, 12] {
        let noon = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, month, 21, 12, 0, 0)
            .unwrap();
        let moment = BadiMoment::at(noon, &longyearbyen).unwrap();
        assert_eq!(moment.real_sunrise(), None, "{month}");
        assert_eq!(moment.real_sunset(), None, "{month}");
    }
}

// Samoa's clocks skipped Friday 30 December 2011, so 19 Masá’il 168, which
// would end on it, never happens there ("whole_day_clock_changes.rs"), and
// neither does its midnight: an error, not the next day's midnight. The
// next date, 1 S͟haraf, has its midnight on Saturday.
#[test]
fn midnight_of_a_date_the_clock_skipped_never_happens() {
    let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
    let masail_19 = BadiDate::new(168, BadiMonth::Masail, 19).unwrap();
    assert!(matches!(
        masail_19.midnight(&apia),
        Err(BadiDateError::DateNeverHappens(date)) if date == masail_19
    ));
    let sharaf_1 = masail_19.next_day().unwrap();
    let midnight = sharaf_1.midnight(&apia).unwrap();
    assert_eq!(midnight.date(), sharaf_1);
    assert_eq!(
        midnight.zoned().timestamp(),
        jiff::tz::get!("Pacific/Apia")
            .at_ymd_hms(2011, 12, 31, 0, 0, 0)
            .unwrap()
    );
    // From a moment on Thursday, moved onto the skipped date: the move
    // itself is the error.
    let thursday = BadiMoment::at(
        jiff::tz::get!("Pacific/Apia")
            .at_ymd_hms(2011, 12, 29, 12, 0, 0)
            .unwrap(),
        &apia,
    )
    .unwrap();
    assert!(matches!(
        thursday.next_day(),
        Err(BadiDateError::DateNeverHappens(date)) if date == masail_19
    ));
}

// 100° W kept on UTC: the clock is about 6 h 40 min ahead of the sun, so the
// sunset that begins 1 Bahá 1 BE comes after midnight on 21 March 1844
// (the US Naval Observatory gives 00:52 UT at 40° N, 100° W). At that
// midnight the date in progress is the one before 1 BE: an error, not a
// panic.
#[test]
fn midnight_before_the_first_date_is_an_error() {
    let far = location(40.0, -100.0, jiff::tz::TimeZone::UTC);
    let first = BadiDate::new(1, BadiMonth::Baha, 1).unwrap();
    let start = first.start(&far).unwrap();
    assert_eq!(start.date(), first);
    assert!(matches!(
        start.midnight(),
        Err(BadiDateError::DateNotSupported)
    ));
}
