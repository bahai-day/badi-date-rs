#![cfg(feature = "chrono-compat")]

use std::assert_matches;

use std::error::Error as _;

use badi_date::{
    BadiDate, BadiDateError, BadiMoment, BadiMonth, BadiWeekday, Coordinates, Location,
    chrono_compat,
};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{America::Denver, Asia::Tokyo, Tz};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time, Weekday},
};

fn littleton() -> Location {
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        chrono_compat::to_jiff_time_zone(Denver).unwrap(),
    )
}

#[test]
fn chrono_dates_and_weekdays_convert_in_both_directions() {
    let naive = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
    let badi = BadiDate::try_from(naive).unwrap();
    assert_eq!(badi, BadiDate::new(182, BadiMonth::Ala, 19).unwrap());
    assert_eq!(NaiveDate::from(badi), naive);
    assert_matches!(
        BadiDate::try_from(NaiveDate::from_ymd_opt(3000, 3, 21).unwrap()),
        Err(BadiDateError::DateNotSupported)
    );

    let days = [
        (BadiWeekday::Jalal, chrono::Weekday::Sat),
        (BadiWeekday::Jamal, chrono::Weekday::Sun),
        (BadiWeekday::Kamal, chrono::Weekday::Mon),
        (BadiWeekday::Fidal, chrono::Weekday::Tue),
        (BadiWeekday::Idal, chrono::Weekday::Wed),
        (BadiWeekday::Istijlal, chrono::Weekday::Thu),
        (BadiWeekday::Istiqlal, chrono::Weekday::Fri),
    ];
    for (badi, chrono_day) in days {
        assert_eq!(BadiWeekday::from(chrono_day), badi);
        assert_eq!(chrono::Weekday::from(badi), chrono_day);
    }
    assert_eq!(BadiWeekday::from(Weekday::Saturday), BadiWeekday::Jalal);
    assert_eq!(Weekday::from(BadiWeekday::Jalal), Weekday::Saturday);
    assert_eq!(Date::from(badi), Date::new(2026, 3, 20).unwrap());
}

#[test]
fn at_chrono_accepts_utc_fixed_offset_and_chrono_tz_values() {
    let denver = Denver.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap();
    let expected = BadiMoment::at_chrono(denver, &littleton()).unwrap();
    assert_eq!(
        expected.zoned().timestamp().to_string(),
        "2026-03-21T00:00:00Z"
    );
    assert_eq!(
        BadiMoment::at_chrono(denver.with_timezone(&Utc), &littleton()).unwrap(),
        expected
    );
    let offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
    assert_eq!(
        BadiMoment::at_chrono(denver.with_timezone(&offset), &littleton()).unwrap(),
        expected
    );
    assert_eq!(
        BadiMoment::at_chrono(denver.with_timezone(&Tokyo), &littleton()).unwrap(),
        expected
    );
    let round_trip = DateTime::<Tz>::try_from(expected.clone()).unwrap();
    assert_eq!(round_trip, denver);
    assert_eq!(round_trip.timezone(), Denver);
}

// 18:00 on 20 March 2026 on clocks around the world, whole hours from UTC
// and not, in daylight saving and not.
#[test]
fn at_chrono_and_back_around_the_world() {
    use chrono_tz::{Africa, America, Asia, Pacific};

    for (zone, utc) in [
        (Africa::Lagos, "2026-03-20T17:00:00Z"),
        (Asia::Kolkata, "2026-03-20T12:30:00Z"),
        (Asia::Kathmandu, "2026-03-20T12:15:00Z"),
        (Pacific::Auckland, "2026-03-20T05:00:00Z"),
        (Pacific::Kiritimati, "2026-03-20T04:00:00Z"),
        (America::Sao_Paulo, "2026-03-20T21:00:00Z"),
        (America::St_Johns, "2026-03-20T20:30:00Z"),
    ] {
        let place =
            Location::approximate_from_time_zone(chrono_compat::to_jiff_time_zone(zone).unwrap())
                .unwrap();
        let clock = zone.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap();
        let badi = BadiMoment::at_chrono(clock, &place).unwrap();
        assert_eq!(badi.zoned().timestamp().to_string(), utc, "{zone}");
        assert_eq!(badi.time(), Time::new(18, 0, 0, 0).unwrap(), "{zone}");
        let back = DateTime::<Tz>::try_from(badi).unwrap();
        assert_eq!((back, back.timezone()), (clock, zone));
    }
}

#[test]
fn foreign_helpers_convert_time_duration_and_zone() {
    let chrono_time = NaiveTime::from_hms_nano_opt(14, 5, 9, 26_490_000).unwrap();
    let jiff_time = chrono_compat::to_jiff_time(chrono_time);
    assert_eq!(jiff_time, Time::new(14, 5, 9, 26_490_000).unwrap());
    assert_eq!(chrono_compat::to_chrono_time(jiff_time), chrono_time);

    let delta = TimeDelta::new(-91, 123_456_789).unwrap();
    let signed = chrono_compat::to_jiff_duration(delta);
    assert_eq!(signed, SignedDuration::new(-91, 123_456_789));
    assert_eq!(
        chrono_compat::to_jiff_duration(TimeDelta::MAX),
        SignedDuration::new(TimeDelta::MAX.num_seconds(), TimeDelta::MAX.subsec_nanos())
    );

    for name in ["MST7MDT", "US/Mountain", "EST"] {
        let chrono_zone: Tz = name.parse().unwrap();
        let jiff_zone = chrono_compat::to_jiff_time_zone(chrono_zone).unwrap();
        let location = Location::approximate_from_time_zone(jiff_zone).unwrap();
        let denver =
            Location::approximate_from_time_zone(chrono_compat::to_jiff_time_zone(Denver).unwrap())
                .unwrap();
        let panama = Location::approximate_from_time_zone(
            chrono_compat::to_jiff_time_zone(chrono_tz::America::Panama).unwrap(),
        )
        .unwrap();
        assert_eq!(
            location.coordinates(),
            if name == "EST" {
                panama.coordinates()
            } else {
                denver.coordinates()
            }
        );
    }
}

#[test]
fn every_chrono_tz_variant_converts_and_coordinate_expectations_are_separate() {
    let timestamp: Timestamp = "2026-03-21T00:00:00Z".parse().unwrap();
    let moment = BadiMoment::at(timestamp, &littleton()).unwrap();
    for zone in chrono_tz::TZ_VARIANTS {
        let jiff_zone = chrono_compat::to_jiff_time_zone(zone)
            .unwrap_or_else(|error| panic!("{}: {error}", zone.name()));
        assert_eq!(jiff_zone.iana_name(), Some(zone.name()));
        let converted = DateTime::<Tz>::try_from(moment.clone()).unwrap();
        assert_eq!(converted.timestamp(), 1_774_051_200);
        let at_zone = BadiMoment::at_chrono(
            zone.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap(),
            &littleton(),
        )
        .unwrap();
        assert_eq!(
            at_zone.zoned().time_zone().iana_name(),
            Some("America/Denver")
        );
    }

    let no_location = [
        "UTC",
        "UCT",
        "Universal",
        "Zulu",
        "GMT",
        "GMT0",
        "GMT+0",
        "GMT-0",
        "Greenwich",
    ];
    for zone in chrono_tz::TZ_VARIANTS {
        let converted = chrono_compat::to_jiff_time_zone(zone).unwrap();
        let result = Location::approximate_from_time_zone(converted);
        let expected_none = no_location.contains(&zone.name())
            || zone
                .name()
                .strip_prefix("Etc/")
                .is_some_and(|name| no_location.contains(&name))
            || zone.name().starts_with("Etc/GMT+")
            || zone.name().starts_with("Etc/GMT-");
        assert_eq!(result.is_err(), expected_none, "{}", zone.name());
    }
}

#[test]
fn nanoseconds_and_supported_range_edges_survive() {
    let naive = NaiveDate::from_ymd_opt(2026, 3, 20)
        .unwrap()
        .and_hms_nano_opt(18, 0, 0, 999_999_999)
        .unwrap();
    let moment = BadiMoment::at_chrono(naive.and_utc(), &littleton()).unwrap();
    assert_eq!(moment.zoned().time().nanosecond(), 999);
    assert_eq!(moment.zoned().subsec_nanosecond(), 999_999_999);
    let chrono = DateTime::<Tz>::try_from(moment).unwrap();
    assert_eq!(chrono.timestamp_subsec_nanos(), 999_999_999);

    let early = NaiveDate::from_ymd_opt(1844, 3, 21)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    assert_matches!(BadiMoment::at_chrono(early, &Location::TEHRAN), Ok(_));
    let late = NaiveDate::from_ymd_opt(3000, 3, 21)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    assert_matches!(
        BadiMoment::at_chrono(late, &Location::TEHRAN),
        Err(BadiDateError::DateNotSupported)
    );
}

// Chrono's own range is far wider than Jiff's: its first and last moments,
// about 262,000 years either way, are out of range, not a panic.
#[test]
fn chrono_moments_outside_jiff_are_out_of_range() {
    for moment in [DateTime::<Utc>::MIN_UTC, DateTime::<Utc>::MAX_UTC] {
        assert_matches!(
            BadiMoment::at_chrono(moment, &Location::TEHRAN),
            Err(BadiDateError::DateNotSupported),
            "{moment}"
        );
    }
}

// Half a second into 23:59:60 becomes half a second into 23:59:59, as Jiff
// reads the text "23:59:60.5". Chrono lets a leap second sit on any second,
// not only :59: through `with_nanosecond`, or on a clock whose offset has
// seconds.
#[test]
fn a_chrono_leap_second_becomes_the_second_before_it() {
    use chrono::Timelike as _;

    let day = NaiveDate::from_ymd_opt(2016, 12, 31).unwrap();
    for (h, m, s, expected) in [
        (23, 59, 59, "2016-12-31T23:59:59.5Z"),
        (12, 0, 30, "2016-12-31T12:00:30.5Z"),
    ] {
        let leap = NaiveTime::from_hms_opt(h, m, s)
            .unwrap()
            .with_nanosecond(1_500_000_000)
            .unwrap();
        let expected: Timestamp = expected.parse().unwrap();
        assert_eq!(
            chrono_compat::to_jiff_time(leap),
            expected.to_zoned_datetime(jiff::tz::TimeZone::UTC).time()
        );
        let moment = BadiMoment::at_chrono(day.and_time(leap).and_utc(), &Location::TEHRAN);
        assert_eq!(moment.unwrap().zoned().timestamp(), expected);
    }
    assert_eq!(
        "23:59:60.5".parse::<Time>().unwrap(),
        "23:59:59.5".parse::<Time>().unwrap()
    );
}

#[test]
fn chrono_tz_conversion_retains_optional_source() {
    let timestamp: Timestamp = "2026-03-21T00:00:00Z".parse().unwrap();
    let moment_at = |zone| {
        BadiMoment::at(
            timestamp,
            &Location::new(Coordinates::new(0.0, 0.0).unwrap(), zone),
        )
        .unwrap()
    };

    let named = moment_at(jiff::tz::TimeZone::get("Factory").unwrap());
    let error = DateTime::<Tz>::try_from(named).unwrap_err();
    let inner = match &error {
        BadiDateError::ChronoTzConversion { name, source } => {
            assert_eq!(name, "Factory");
            source.as_ref().expect("Chrono-Tz rejected Factory")
        }
        other => panic!("expected a Chrono-Tz conversion error, got {other:?}"),
    };
    let exposed = error
        .source()
        .and_then(|source| source.downcast_ref::<chrono_tz::ParseError>())
        .expect("the Chrono-Tz source must be exposed");
    assert!(std::ptr::eq(inner, exposed));
    assert_matches!(error.clone(), BadiDateError::ChronoTzConversion { .. });

    let unnamed = moment_at(jiff::tz::TimeZone::fixed(jiff::tz::offset(1)));
    let error = DateTime::<Tz>::try_from(unnamed).unwrap_err();
    match &error {
        BadiDateError::ChronoTzConversion { name, source } => {
            assert!(!name.is_empty());
            assert_matches!(source, None);
        }
        other => panic!("expected an unnamed-zone conversion error, got {other:?}"),
    }
    assert_matches!(error.source(), None);
}

#[test]
fn jiff_and_chrono_can_be_used_together_without_changing_behavior() {
    let timestamp: Timestamp = "2026-03-21T00:00:00Z".parse().unwrap();
    let jiff = BadiMoment::at(timestamp, &littleton()).unwrap();
    let chrono = BadiMoment::at_chrono(
        Utc.with_ymd_and_hms(2026, 3, 21, 0, 0, 0).unwrap(),
        &littleton(),
    )
    .unwrap();
    assert_eq!(jiff, chrono);
    assert_eq!(jiff.date(), BadiDate::new(182, BadiMonth::Ala, 19).unwrap());
}
