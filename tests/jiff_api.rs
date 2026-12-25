use badi_date::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, BadiWeekday,
    Coordinates, LocalMoments, Location,
};
use jiff::{
    SignedDuration, Timestamp, ZonedDateTime,
    civil::{Date, Time, Weekday},
    tz,
};

fn littleton() -> Location {
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        tz::get!("America/Denver"),
    )
}

fn kathmandu() -> Location {
    Location::new(
        Coordinates::new(27.7172, 85.324).unwrap(),
        tz::get!("Asia/Kathmandu"),
    )
}

fn auckland() -> Location {
    Location::new(
        Coordinates::new(-36.8485, 174.7633).unwrap(),
        tz::get!("Pacific/Auckland"),
    )
}

fn sao_paulo() -> Location {
    Location::new(
        Coordinates::new(-23.5505, -46.6333).unwrap(),
        tz::get!("America/Sao_Paulo"),
    )
}

fn denver(text: &str) -> ZonedDateTime {
    let timestamp: Timestamp = text.parse().unwrap();
    timestamp.to_zoned_datetime(tz::get!("America/Denver"))
}

#[test]
fn civil_date_conversions_round_trip_and_check_the_range() {
    let gregorian = Date::new(2026, 3, 20).unwrap();
    let badi = BadiDate::try_from(gregorian).unwrap();
    assert_eq!(badi, BadiDate::new(182, BadiMonth::Ala, 19).unwrap());
    assert_eq!(Date::from(badi), gregorian);
    for date in [
        Date::new(1844, 3, 20).unwrap(),
        Date::new(3000, 3, 21).unwrap(),
    ] {
        assert!(matches!(
            BadiDate::try_from(date),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}

#[test]
fn every_weekday_converts_in_both_directions() {
    let table = [
        (BadiWeekday::Jalal, Weekday::Saturday),
        (BadiWeekday::Jamal, Weekday::Sunday),
        (BadiWeekday::Kamal, Weekday::Monday),
        (BadiWeekday::Fidal, Weekday::Tuesday),
        (BadiWeekday::Idal, Weekday::Wednesday),
        (BadiWeekday::Istijlal, Weekday::Thursday),
        (BadiWeekday::Istiqlal, Weekday::Friday),
    ];
    for (badi, gregorian) in table {
        assert_eq!(BadiWeekday::from(gregorian), badi);
        assert_eq!(Weekday::from(badi), gregorian);
    }
}

#[test]
fn date_time_uses_a_jiff_clock_time() {
    let date = BadiDate::new(183, BadiMonth::Qawl, 5).unwrap();
    let time = Time::new(14, 5, 9, 26_490_000).unwrap();
    let date_time = BadiDateTime::new(date, time);
    assert_eq!(date_time.date(), date);
    assert_eq!(date_time.time(), time);
    assert_eq!(date.and_time(time), date_time);
}

#[test]
fn a_moment_accepts_timestamps_and_owned_or_borrowed_zoned_values() {
    let zoned = denver("2026-03-21T00:00:00Z");
    let timestamp = zoned.timestamp();
    let from_timestamp = BadiMoment::at(timestamp, &littleton()).unwrap();
    let from_owned = BadiMoment::at(zoned.clone(), &littleton()).unwrap();
    let from_borrowed = BadiMoment::at(&zoned, &littleton()).unwrap();
    assert_eq!(from_timestamp, from_owned);
    assert_eq!(from_timestamp, from_borrowed);
    assert_eq!(from_timestamp.zoned().timestamp(), timestamp);
    assert_eq!(
        from_timestamp.zoned().time_zone().iana_name(),
        Some("America/Denver")
    );
    assert_eq!(from_timestamp.local().time(), from_timestamp.time());
}

#[test]
fn signed_duration_arithmetic_accepts_both_signs_and_checks_the_range() {
    for place in [littleton(), kathmandu(), auckland(), sao_paulo()] {
        let start = BadiDate::new(183, BadiMonth::Jamal, 1)
            .unwrap()
            .start(&place)
            .unwrap();
        let hour = SignedDuration::from_hours(1);
        let forward = start.checked_add(hour).unwrap();
        let backward = start.checked_add(-hour).unwrap();
        assert_eq!(
            forward.zoned().timestamp(),
            start.zoned().timestamp() + hour
        );
        assert_eq!(
            backward.zoned().timestamp(),
            start.zoned().timestamp() - hour
        );
        assert_eq!(forward.checked_sub(hour).unwrap(), start);
        assert_eq!(start.checked_sub(-hour).unwrap(), forward);
        let first = BadiDate::new(1, BadiMonth::Baha, 1)
            .unwrap()
            .start(&place)
            .unwrap();
        assert!(matches!(
            first.checked_sub(SignedDuration::from_nanos(1)),
            Err(BadiDateError::DateNotSupported)
        ));
        assert!(matches!(
            first.checked_add(SignedDuration::MAX),
            Err(BadiDateError::DateNotSupported)
        ));
    }
}

#[test]
fn local_moments_helpers_have_one_unambiguous_meaning() {
    assert_eq!(LocalMoments::<i32>::None.one(), None);
    assert_eq!(LocalMoments::<i32>::None.earliest(), None);
    assert_eq!(LocalMoments::<i32>::None.latest(), None);
    assert_eq!(LocalMoments::One(3).one(), Some(3));
    assert_eq!(LocalMoments::One(3).earliest(), Some(3));
    assert_eq!(LocalMoments::One(3).latest(), Some(3));
    let two = LocalMoments::Two {
        earlier: 3,
        later: 7,
    };
    assert_eq!(two.one(), None);
    assert_eq!(two.earliest(), Some(3));
    assert_eq!(two.latest(), Some(7));
    assert_eq!(
        two.map(|n| n.to_string()),
        LocalMoments::Two {
            earlier: "3".to_string(),
            later: "7".to_string(),
        }
    );
    assert_eq!(LocalMoments::One(3).map(|n| n * 2), LocalMoments::One(6));
    assert_eq!(LocalMoments::<i32>::None.map(|n| n * 2), LocalMoments::None);
}

#[test]
fn location_at_and_denver_gap_fold_and_ordinary_time() {
    let date = BadiDate::try_from(Date::new(2026, 11, 1).unwrap()).unwrap();
    let fold = date
        .and_time(Time::new(1, 30, 0, 0).unwrap())
        .and_location(&littleton())
        .unwrap();
    let LocalMoments::Two { earlier, later } = fold else {
        panic!("Denver 01:30 must occur twice");
    };
    assert_eq!(
        earlier.zoned().timestamp().to_string(),
        "2026-11-01T07:30:00Z"
    );
    assert_eq!(
        later.zoned().timestamp().to_string(),
        "2026-11-01T08:30:00Z"
    );
    assert!(earlier < later);

    let ordinary = littleton()
        .at(
            date.year(),
            date.month(),
            date.day(),
            Time::new(2, 30, 0, 0).unwrap(),
        )
        .unwrap();
    assert_eq!(
        ordinary.one().unwrap().zoned().timestamp().to_string(),
        "2026-11-01T09:30:00Z"
    );

    let spring = BadiDate::try_from(Date::new(2026, 3, 8).unwrap()).unwrap();
    assert_eq!(
        littleton()
            .at(
                spring.year(),
                spring.month(),
                spring.day(),
                Time::new(2, 30, 0, 0).unwrap()
            )
            .unwrap(),
        LocalMoments::None
    );
}

#[test]
fn tehran_uses_the_bundled_zone() {
    assert_eq!(Location::TEHRAN.coordinates(), Coordinates::TEHRAN);
    assert_eq!(
        Location::TEHRAN.time_zone().iana_name(),
        Some("Asia/Tehran")
    );
    let timestamp: Timestamp = "2026-03-20T12:00:00Z".parse().unwrap();
    assert_eq!(
        timestamp
            .to_zoned_datetime(Location::TEHRAN.time_zone().clone())
            .offset()
            .to_string(),
        "+03:30"
    );
}

#[test]
fn json_shapes_are_unchanged() {
    let date = BadiDate::new(183, BadiMonth::AyyamIHa, 2).unwrap();
    assert_eq!(
        serde_json::to_string(&date).unwrap(),
        r#"{"year":183,"month":"AyyamIHa","day":2}"#
    );
    let date_time = date.and_time(Time::new(19, 0, 0, 0).unwrap());
    assert_eq!(
        serde_json::to_string(&date_time).unwrap(),
        r#"{"date":{"year":183,"month":"AyyamIHa","day":2},"time":"19:00:00"}"#
    );
    let moment = BadiMoment::at(denver("2026-03-21T00:00:00Z"), &littleton()).unwrap();
    assert_eq!(
        serde_json::to_string(&moment).unwrap(),
        r#"{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}}"#
    );
    let back: BadiMoment = serde_json::from_str(&serde_json::to_string(&moment).unwrap()).unwrap();
    assert_eq!(back, moment);
    // The same moment on clocks ahead of UTC, one a quarter hour off.
    for (place, written) in [
        (kathmandu(), "2026-03-21T05:45:00+05:45"),
        (auckland(), "2026-03-21T13:00:00+13:00"),
        (sao_paulo(), "2026-03-20T21:00:00-03:00"),
    ] {
        let there = BadiMoment::at(moment.zoned(), &place).unwrap();
        let json = serde_json::to_string(&there).unwrap();
        assert!(
            json.starts_with(&format!(r#"{{"moment":"{written}""#)),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<BadiMoment>(&json).unwrap(), moment);
    }
}

// Ṭihrán's clock was UTC+3:25:44 in 1844 (IANA, `asia`). RFC 3339 offsets
// have no seconds, so the offset is rounded and the moment must not move.
#[test]
fn a_moment_on_a_clock_with_offset_seconds_survives_json() {
    let timestamp: Timestamp = "1844-05-23T12:00:00Z".parse().unwrap();
    let moment = BadiMoment::at(timestamp, &Location::TEHRAN).unwrap();
    let json = serde_json::to_string(&moment).unwrap();
    assert!(
        json.starts_with(r#"{"moment":"1844-05-23T15:26:00+03:26""#),
        "{json}"
    );
    let back: BadiMoment = serde_json::from_str(&json).unwrap();
    assert_eq!(back, moment);
}

// Jiff's own parser reads second 60 as 59; the crate rejects it ("Jiff by
// default, Chrono by opt-in" in `DECISIONS.md`).
#[test]
fn second_60_in_json_is_rejected() {
    let location = serde_json::to_string(&Location::TEHRAN).unwrap();
    for (second, accepted) in [("59", true), ("60", false)] {
        for text in [
            format!("2016-12-31T23:59:{second}Z"),
            format!("20161231T2359{second}Z"),
        ] {
            let json = format!(r#"{{"moment":"{text}","location":{location}}}"#);
            let read = serde_json::from_str::<BadiMoment>(&json);
            assert_eq!(read.is_ok(), accepted, "{text}: {read:?}");
        }
        for text in [format!("23:59:{second}"), format!("T2359{second}")] {
            let json =
                format!(r#"{{"date":{{"year":173,"month":"Sharaf","day":2}},"time":"{text}"}}"#);
            let read = serde_json::from_str::<BadiDateTime>(&json);
            assert_eq!(read.is_ok(), accepted, "{text}: {read:?}");
        }
    }
}

#[test]
fn malformed_fixed_offsets_are_rejected() {
    for zone in [
        "+05:xx",
        "+05:30:zz",
        "+05:99",
        "+05:30:60",
        "++5",
        "+-5",
        "--5",
    ] {
        let json = format!(
            r#"{{"coordinates":{{"latitude":10.0,"longitude":70.0}},"time_zone":"{zone}","approximate":false}}"#
        );
        assert!(
            serde_json::from_str::<Location>(&json).is_err(),
            "{zone} was accepted"
        );
    }
}

// Longer than Jiff can add at all, from a moment well inside the range.
#[test]
fn a_move_too_long_for_jiff_is_out_of_range() {
    let moment = BadiMoment::at(denver("2026-03-21T00:00:00Z"), &littleton()).unwrap();
    for result in [
        moment.checked_add(SignedDuration::MAX),
        moment.checked_add(SignedDuration::MIN),
        moment.checked_sub(SignedDuration::MAX),
        moment.checked_sub(SignedDuration::MIN),
    ] {
        assert!(
            matches!(result, Err(BadiDateError::DateNotSupported)),
            "{result:?}"
        );
    }
}

// The Sun's times end where the estimate of the Earth's rotation does, at
// the year 3000 and before the year −500 ("Supported range" in
// `docs/design.md`).
#[test]
fn sun_times_beyond_the_astronomy_are_out_of_range() {
    let years = [3001, 9000, -600, -9000];
    for (place, year) in [auckland(), sao_paulo(), Location::TEHRAN]
        .into_iter()
        .flat_map(|place| years.map(|year| (place.clone(), year)))
    {
        let day = Date::new(year, 6, 1).unwrap();
        for result in [
            place.sunset(day).map(Some),
            place.sunrise(day).map(Some),
            place.solar_noon(day).map(Some),
            place.real_solar_noon(day).map(Some),
            place.real_sunset(day),
            place.real_sunrise(day),
        ] {
            assert!(
                matches!(result, Err(BadiDateError::DateNotSupported)),
                "{day}: {result:?}"
            );
        }
    }
}

// Khartoum's clock went from 12:00 to 13:00 on 15 January 2000 (IANA,
// `africa`). It lost an hour, not the day.
#[test]
fn a_clock_change_at_noon_does_not_skip_the_day() {
    let khartoum = Location::approximate_from_time_zone(tz::get!("Africa/Khartoum")).unwrap();
    let date = BadiDate::try_from(Date::new(2000, 1, 15).unwrap()).unwrap();
    let midnight = date.midnight(&khartoum).unwrap();
    assert_eq!(
        midnight.zoned().timestamp().to_string(),
        "2000-01-14T22:00:00Z"
    );
    let morning: Timestamp = "2000-01-15T06:00:00Z".parse().unwrap();
    assert_eq!(BadiMoment::at(morning, &khartoum).unwrap().date(), date);
}

// Abidjan's clock went from 00:00:00 to 00:16:08 on 1 January 1912 (IANA,
// `africa`), to UTC+0: the day's first moment is 00:16:08.
#[test]
fn midnight_in_a_gap_is_the_first_moment_after_it() {
    let abidjan = Location::approximate_from_time_zone(tz::get!("Africa/Abidjan")).unwrap();
    let date = BadiDate::try_from(Date::new(1912, 1, 1).unwrap()).unwrap();
    let midnight = date.midnight(&abidjan).unwrap();
    assert_eq!(
        midnight.zoned().timestamp().to_string(),
        "1912-01-01T00:16:08Z"
    );
}
