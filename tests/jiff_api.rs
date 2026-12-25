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
    let from_timestamp = BadiMoment::at(timestamp, littleton()).unwrap();
    let from_owned = BadiMoment::at(zoned.clone(), littleton()).unwrap();
    let from_borrowed = BadiMoment::at(&zoned, littleton()).unwrap();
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
    let start = BadiDate::new(183, BadiMonth::Jamal, 1)
        .unwrap()
        .start(littleton())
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
        .start(littleton())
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
        .and_location(littleton())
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
        .at(date.year(), date.month(), date.day(), 2, 30, 0)
        .unwrap();
    assert_eq!(
        ordinary.one().unwrap().zoned().timestamp().to_string(),
        "2026-11-01T09:30:00Z"
    );

    let spring = BadiDate::try_from(Date::new(2026, 3, 8).unwrap()).unwrap();
    assert_eq!(
        littleton()
            .at(spring.year(), spring.month(), spring.day(), 2, 30, 0)
            .unwrap(),
        LocalMoments::None
    );
    assert_eq!(
        littleton().at(183, BadiMonth::Jamal, 1, 24, 0, 0).unwrap(),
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
    let moment = BadiMoment::at(denver("2026-03-21T00:00:00Z"), littleton()).unwrap();
    assert_eq!(
        serde_json::to_string(&moment).unwrap(),
        r#"{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.613319,"longitude":-105.016647},"time_zone":"America/Denver","approximate":false}}"#
    );
    let back: BadiMoment = serde_json::from_str(&serde_json::to_string(&moment).unwrap()).unwrap();
    assert_eq!(back, moment);
}
