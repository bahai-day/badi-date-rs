use std::assert_matches;

use badi_date::{
    BadiDate, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates, Error, LocalMoments,
    Location,
};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, DateTime, Time},
    tz,
};

mod common;
use common::{ending, place};

fn kathmandu() -> Location {
    place(27.7172, 85.324, "Asia/Kathmandu")
}

fn auckland() -> Location {
    place(-36.8485, 174.7633, "Pacific/Auckland")
}

fn sao_paulo() -> Location {
    place(-23.5505, -46.6333, "America/Sao_Paulo")
}

fn new_york() -> Location {
    place(40.7128, -74.0060, "America/New_York")
}

fn timestamp(text: &str) -> Timestamp {
    text.parse().unwrap()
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
        assert_matches!(BadiDate::try_from(date), Err(Error::DateNotSupported));
    }
}

#[test]
fn date_time_uses_a_jiff_clock_time() {
    let date = BadiDate::new(183, BadiMonth::Qawl, 5).unwrap();
    let time = Time::new(14, 5, 9, 26_490_000).unwrap();
    let date_time = BadiDateTime::new(date, time);
    assert_eq!(date_time.date(), date);
    assert_eq!(date_time.to_string(), "183-14-05T14:05:09.02649");
    let text = "183-14-05T19:00:00";
    let parsed: BadiDateTime = text.parse().unwrap();
    assert_eq!(parsed, date.and_time(Time::new(19, 0, 0, 0).unwrap()));
    assert_eq!(parsed.to_string(), text);
    assert_matches!("183-14-05 19:00:00".parse::<BadiDateTime>(), Err(_));
    assert_matches!("183-14-20T19:00:00".parse::<BadiDateTime>(), Err(_));
    assert_matches!("183-14-05T25:00:00".parse::<BadiDateTime>(), Err(_));
    assert_eq!(date_time.time(), time);
    assert_eq!(date.and_time(time), date_time);
}

// The clock time after the `T` is read as Jiff's `DateTime` reads it.
#[test]
fn date_time_text_takes_the_clock_times_jiff_takes() {
    let expected = [
        ("19:00:00", Some(Time::constant(19, 0, 0, 0))),
        ("19:00:00,5", Some(Time::constant(19, 0, 0, 500_000_000))),
        ("1230", Some(Time::constant(12, 30, 0, 0))),
        ("19:00:0", None),
        ("24:00:00", None),
        ("T19:00:00", None),
        ("2026-06-01T19:00:00", None),
    ];
    let jiff = expected.map(|(after_t, _)| {
        let read = format!("2026-06-01T{after_t}").parse::<DateTime>();
        (after_t, read.ok().map(|read| read.time()))
    });
    assert_eq!(jiff, expected);
    let badi = expected.map(|(after_t, _)| {
        let read = format!("183-14-05T{after_t}").parse::<BadiDateTime>();
        (after_t, read.ok().map(|read| read.time()))
    });
    assert_eq!(badi, expected);
}

// The date has no place, so an offset or a time zone is refused, real or not;
// so is a date alone, or with another separator.
#[test]
fn date_time_text_is_only_a_date_and_a_clock_time() {
    for text in [
        "183-14-05T19:00:00-03:00",
        "183-14-05T19:00:00+03:30",
        "183-14-05T19:00:00Z",
        "183-14-05T2026-06",
        "183-14-05T19:00:00[Asia/Tehran]",
        "183-14-05T19:00:00[No/Where]",
        "183-14-05T19:00:00-03:00[America/Sao_Paulo]",
        "183-14-05T19:00:00[u-ca=hebrew]",
        "183-14-05TT19:00:00",
        "183-14-05T2026-06-01T19:00:00",
        "183-14-05 19:00:00",
        "183-14-05",
        "",
    ] {
        let error = text.parse::<BadiDateTime>().unwrap_err();
        assert_matches!(&error, Error::DateTimeTextInvalid(read) if read == text, "{text}");
    }
    assert_eq!(
        "183-14-05".parse::<BadiDateTime>().unwrap_err().to_string(),
        "\"183-14-05\" is not a date and clock time in the form YYY-MM-DDTHH:MM:SS"
    );
}

#[test]
fn a_moment_accepts_timestamps_and_owned_or_borrowed_zoned_values() {
    let timestamp = timestamp("2026-03-21T00:00:00Z");
    let zoned = timestamp.to_zoned_datetime(tz::get!("Asia/Kathmandu"));
    let from_timestamp = BadiMoment::at(timestamp, &kathmandu()).unwrap();
    let from_borrowed = BadiMoment::at(&zoned, &kathmandu()).unwrap();
    let from_owned = BadiMoment::at(zoned, &kathmandu()).unwrap();
    assert_eq!(from_timestamp, from_owned);
    assert_eq!(from_timestamp, from_borrowed);
    assert_eq!(from_timestamp.zoned_date_time().timestamp(), timestamp);
    assert_eq!(
        from_timestamp.zoned_date_time().time_zone().iana_name(),
        Some("Asia/Kathmandu")
    );
    assert_eq!(from_timestamp.local().time(), from_timestamp.time());
}

#[test]
fn signed_duration_arithmetic_accepts_both_signs_and_checks_the_range() {
    for place in [new_york(), kathmandu(), auckland(), sao_paulo()] {
        let start = BadiDate::new(183, BadiMonth::Jamal, 1)
            .unwrap()
            .start(&place);
        let hour = SignedDuration::from_hours(1);
        let forward = start.checked_add(hour).unwrap();
        let backward = start.checked_add(-hour).unwrap();
        assert_eq!(
            forward.zoned_date_time().timestamp(),
            start.zoned_date_time().timestamp() + hour
        );
        assert_eq!(
            backward.zoned_date_time().timestamp(),
            start.zoned_date_time().timestamp() - hour
        );
        assert_eq!(forward.checked_sub(hour).unwrap(), start);
        assert_eq!(start.checked_sub(-hour).unwrap(), forward);
        let first = BadiDate::new(1, BadiMonth::Baha, 1).unwrap().start(&place);
        assert_matches!(
            first.checked_sub(SignedDuration::from_nanos(1)),
            Err(Error::DateNotSupported)
        );
        assert_matches!(
            first.checked_add(SignedDuration::MAX),
            Err(Error::DateNotSupported)
        );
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
    assert_eq!(two.clone().one(), None);
    assert_eq!(two.clone().earliest(), Some(3));
    assert_eq!(two.clone().latest(), Some(7));
    assert_eq!(
        two.map(|n| n.to_string()),
        LocalMoments::Two {
            earlier: "3".to_string(),
            later: "7".to_string(),
        }
    );
    assert_eq!(LocalMoments::One(3).map(|n| n * 2), LocalMoments::One(6));
    assert_eq!(LocalMoments::<i32>::None.map(|n| n * 2), LocalMoments::None);

    let multiple = LocalMoments::Multiple(vec![3, 7, 11]);
    assert_eq!(multiple.clone().one(), None);
    assert_eq!(multiple.clone().earliest(), Some(3));
    assert_eq!(multiple.clone().latest(), Some(11));
    assert_eq!(
        multiple.map(|n| n.to_string()),
        LocalMoments::Multiple(vec!["3".to_string(), "7".to_string(), "11".to_string(),])
    );
}

#[test]
fn local_moments_are_given_in_order() {
    assert_eq!(LocalMoments::<i32>::None.into_iter().next(), None);
    assert!(LocalMoments::One(3).into_iter().eq([3]));
    let two = LocalMoments::Two {
        earlier: 3,
        later: 7,
    };
    assert!(two.into_iter().eq([3, 7]));
    assert!(
        LocalMoments::Multiple(vec![3, 7, 11])
            .into_iter()
            .eq([3, 7, 11])
    );
}

#[test]
fn location_at_in_a_gap_a_fold_and_an_ordinary_time() {
    let date = ending("2026-11-01");
    let fold = date
        .and_time(Time::new(1, 30, 0, 0).unwrap())
        .and_location(&new_york())
        .unwrap();
    let LocalMoments::Two { earlier, later } = fold else {
        panic!("01:30 in New York must occur twice");
    };
    assert_eq!(
        earlier.zoned_date_time().timestamp().to_string(),
        "2026-11-01T05:30:00Z"
    );
    assert_eq!(
        later.zoned_date_time().timestamp().to_string(),
        "2026-11-01T06:30:00Z"
    );
    assert!(earlier < later);

    let ordinary = new_york()
        .at(
            date.year(),
            date.month(),
            date.day(),
            Time::new(2, 30, 0, 0).unwrap(),
        )
        .unwrap();
    assert_eq!(
        ordinary
            .one()
            .unwrap()
            .zoned_date_time()
            .timestamp()
            .to_string(),
        "2026-11-01T07:30:00Z"
    );

    let spring = ending("2026-03-08");
    assert_eq!(
        new_york()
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

// When summer 2023 ended, Greenland kept its summer clock, UTC−2, as its
// standard time: Nuuk's clocks did not go back on 28 October 2023 (time zone
// database, `europe`, America/Nuuk: "-2:00 - -02 2023 Oct 29 1:00u"). Jiff@1
// reads 23:00 to 24:00 that evening as an hour that came twice, the
// first time an hour ahead of the clock; each time came once. A year later
// the clocks did go back, at 0:00 on 27 October 2024 to 23:00, and that hour
// came twice. Beyond 60° the day begins at 18:00, so the evening is on the
// date that ends the next day.
#[test]
fn an_hour_only_the_time_zone_rule_repeats_comes_once() {
    let nuuk = place(64.1833, -51.7333, "America/Nuuk");
    let at = |day: &str, hour, minute| {
        ending(day)
            .and_time(Time::new(hour, minute, 0, 0).unwrap())
            .and_location(&nuuk)
            .unwrap()
            .map(|moment| moment.zoned_date_time().timestamp().to_string())
    };
    for (minute, utc) in [
        (0, "2023-10-29T01:00:00Z"),
        (30, "2023-10-29T01:30:00Z"),
        (59, "2023-10-29T01:59:00Z"),
    ] {
        assert_eq!(
            at("2023-10-29", 23, minute),
            LocalMoments::One(utc.to_string()),
            "23:{minute:02}"
        );
    }
    assert_eq!(
        at("2024-10-27", 23, 30),
        LocalMoments::Two {
            earlier: "2024-10-27T00:30:00Z".to_string(),
            later: "2024-10-27T01:30:00Z".to_string(),
        }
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

#[cfg(feature = "serde")]
#[test]
fn json_shapes() {
    let date = BadiDate::new(183, BadiMonth::AyyamIHa, 2).unwrap();
    assert_eq!(serde_json::to_string(&date).unwrap(), r#""183-00-02""#);
    let date_time = date.and_time(Time::new(19, 0, 0, 0).unwrap());
    assert_eq!(
        serde_json::to_string(&date_time).unwrap(),
        "\"183-00-02T19:00:00\""
    );
    let moment = BadiMoment::at(timestamp("2026-03-21T00:00:00Z"), &sao_paulo()).unwrap();
    assert_eq!(
        serde_json::to_string(&moment).unwrap(),
        "{\"badi_date\":\"183-01-01\",\"zoned_date_time\":\"2026-03-20T21:00:00-03:00[America/Sao_Paulo]\",\"location\":{\"latitude\":-23.5505,\"longitude\":-46.6333,\"time_zone\":\"America/Sao_Paulo\"}}"
    );
    assert_eq!(
        serde_json::to_string(&sao_paulo()).unwrap(),
        r#"{"latitude":-23.5505,"longitude":-46.6333,"time_zone":"America/Sao_Paulo"}"#
    );
    let back: BadiMoment = serde_json::from_str(&serde_json::to_string(&moment).unwrap()).unwrap();
    assert_eq!(back, moment);
    // The same moment on other clocks, one a quarter hour off.
    for (place, written) in [
        (kathmandu(), "2026-03-21T05:45:00+05:45[Asia/Kathmandu]"),
        (auckland(), "2026-03-21T13:00:00+13:00[Pacific/Auckland]"),
        (new_york(), "2026-03-20T20:00:00-04:00[America/New_York]"),
    ] {
        let there = BadiMoment::at(moment.zoned_date_time(), &place).unwrap();
        let json = serde_json::to_string(&there).unwrap();
        assert_eq!(saved_moment(&json), written);
        let back: BadiMoment = serde_json::from_str(&json).unwrap();
        assert_eq!(back, moment);
        assert_eq!(back.location(), &place);
    }
}

/// The `zoned_date_time` text in a saved [`BadiMoment`].
#[cfg(feature = "serde")]
fn saved_moment(json: &str) -> String {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
    value["zoned_date_time"].as_str().unwrap().to_string()
}

// `approximate` is saved only when it is true, and is false when missing.
#[cfg(feature = "serde")]
#[test]
fn approximate_is_saved_only_when_true() {
    let rough = auckland().approximate();
    assert_eq!(
        serde_json::to_value(&rough).unwrap()["approximate"],
        serde_json::Value::Bool(true)
    );
    let moment = BadiMoment::at(timestamp("2026-03-21T00:00:00Z"), &rough).unwrap();
    let json = serde_json::to_string(&moment).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&json).unwrap()["location"]["approximate"],
        serde_json::Value::Bool(true)
    );
    let back: BadiMoment = serde_json::from_str(&json).unwrap();
    assert!(back.is_approximate());
    let back: BadiMoment =
        serde_json::from_str(&json.replace(r#","approximate":true"#, "")).unwrap();
    assert!(!back.is_approximate());
}

// The moment decides: the date is worked out from it again, whatever the
// saved one says, or if there is none.
#[cfg(feature = "serde")]
#[test]
fn the_saved_moment_decides_the_date() {
    let rest = "\"zoned_date_time\":\"2026-03-20T20:00:00-04:00[America/New_York]\",\"location\":{\"latitude\":40.7128,\"longitude\":-74.0060,\"time_zone\":\"America/New_York\"}}";
    let naw_ruz = BadiDate::new(183, BadiMonth::Baha, 1).unwrap();
    for json in [
        format!(r#"{{"badi_date":"183-01-01",{rest}"#),
        format!(r#"{{"badi_date":"170-05-05",{rest}"#),
        format!("{{{rest}"),
    ] {
        let read: BadiMoment = serde_json::from_str(&json).unwrap();
        assert_eq!(read.badi_date(), naw_ruz, "{json}");
    }
}

// If a government changes its clock after a moment is saved, the saved
// offset no longer fits the time zone. The offset gives the instant, and the
// clock shows its new time: Lima is on UTC−5, not −4.
#[cfg(feature = "serde")]
#[test]
fn a_saved_offset_keeps_the_instant() {
    let json = "{\"zoned_date_time\":\"2026-03-21T12:00:00-04:00[America/Lima]\",\"location\":{\"latitude\":-12.0464,\"longitude\":-77.0428,\"time_zone\":\"America/Lima\"}}";
    let read: BadiMoment = serde_json::from_str(json).unwrap();
    assert_eq!(
        read.zoned_date_time().timestamp(),
        timestamp("2026-03-21T16:00:00Z")
    );
    assert_eq!(
        read.zoned_date_time().time(),
        Time::new(11, 0, 0, 0).unwrap()
    );
}

// Ṭihrán's clock was UTC+3:25:44 in 1844 (IANA, `asia`). The offset is saved
// with its seconds, so the moment doesn't move, here or when Jiff reads it.
// Jiff's own text rounds the offset, and is read as the same moment.
#[cfg(feature = "serde")]
#[test]
fn a_moment_on_a_clock_with_offset_seconds_survives_json() {
    let timestamp: Timestamp = "1844-05-23T12:00:00Z".parse().unwrap();
    let moment = BadiMoment::at(timestamp, &Location::TEHRAN).unwrap();
    let json = serde_json::to_string(&moment).unwrap();
    let written = "1844-05-23T15:25:44+03:25:44[Asia/Tehran]";
    assert_eq!(saved_moment(&json), written);
    assert_eq!(written.parse::<Timestamp>().unwrap(), timestamp);
    assert_eq!(
        written.parse::<jiff::ZonedDateTime>().unwrap().timestamp(),
        timestamp
    );
    let from_jiff = json.replace(written, "1844-05-23T15:25:44+03:26[Asia/Tehran]");
    assert_ne!(from_jiff, json);
    for json in [json, from_jiff] {
        let back: BadiMoment = serde_json::from_str(&json).unwrap();
        assert_eq!(back, moment, "{json}");
    }
}

#[cfg(feature = "serde")]
#[test]
fn malformed_fixed_offsets_are_rejected() {
    let saved =
        |zone: &str| format!(r#"{{"latitude":10.0,"longitude":70.0,"time_zone":"{zone}"}}"#);
    assert_matches!(serde_json::from_str::<Location>(&saved("+05:30")), Ok(_));
    for zone in [
        "+05:xx",
        "+05:30:zz",
        "+05:99",
        "+05:30:60",
        "++5",
        "+-5",
        "--5",
    ] {
        let json = saved(zone);
        assert_matches!(
            serde_json::from_str::<Location>(&json),
            Err(_),
            "{zone} was accepted"
        );
    }
}

// Longer than Jiff can add at all, from a moment well inside the range.
#[test]
fn a_move_too_long_for_jiff_is_out_of_range() {
    let moment = BadiMoment::at(timestamp("2026-03-21T00:00:00Z"), &auckland()).unwrap();
    for result in [
        moment.checked_add(SignedDuration::MAX),
        moment.checked_add(SignedDuration::MIN),
        moment.checked_sub(SignedDuration::MAX),
        moment.checked_sub(SignedDuration::MIN),
        moment.checked_add_gregorian(SignedDuration::MAX),
        moment.checked_sub_gregorian(SignedDuration::MAX),
    ] {
        assert_matches!(result, Err(Error::DateNotSupported), "{result:?}");
    }
}

// The Sun's times end where the estimate of the Earth's rotation does, at
// the year 3000 and before the year −500.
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
            place.solar_midnight(day).map(Some),
            place.real_sunset(day),
            place.real_sunrise(day),
        ] {
            assert_matches!(result, Err(Error::DateNotSupported), "{day}: {result:?}");
        }
    }
}

// Khartoum's clock went from 12:00 to 13:00 on 15 January 2000 (IANA,
// `africa`). It lost an hour, not the day.
#[test]
fn a_clock_change_at_noon_does_not_skip_the_day() {
    let khartoum = Location::approximate_from_time_zone(tz::get!("Africa/Khartoum")).unwrap();
    let date = ending("2000-01-15");
    let midnight = date.standard_midnight(&khartoum);
    assert_eq!(
        midnight.zoned_date_time().timestamp().to_string(),
        "2000-01-14T22:00:00Z"
    );
    let morning: Timestamp = "2000-01-15T06:00:00Z".parse().unwrap();
    assert_eq!(
        BadiMoment::at(morning, &khartoum).unwrap().badi_date(),
        date
    );
}

// Abidjan's clock went from 00:00:00 to 00:16:08 on 1 January 1912 (IANA,
// `africa`), to UTC+0: the day's first moment is 00:16:08.
#[test]
fn midnight_in_a_gap_is_the_first_moment_after_it() {
    let abidjan = Location::approximate_from_time_zone(tz::get!("Africa/Abidjan")).unwrap();
    let date = ending("1912-01-01");
    let midnight = date.standard_midnight(&abidjan);
    assert_eq!(
        midnight.zoned_date_time().timestamp().to_string(),
        "1912-01-01T00:16:08Z"
    );
}
