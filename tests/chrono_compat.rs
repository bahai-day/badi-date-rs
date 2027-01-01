#![cfg(feature = "chrono-compat")]

use std::{assert_matches, error::Error as _};

use badi_date::{
    BadiDate, BadiMoment, BadiMonth, BadiWeekday, Coordinates, Error, Location, chrono_compat,
};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{Africa::Nairobi, America::Denver, Asia::Tokyo, Tz};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time, Weekday},
};

mod common;
use common::place;

#[test]
fn chrono_dates_and_weekdays_convert_in_both_directions() {
    let naive = NaiveDate::from_ymd_opt(2026, 3, 20).unwrap();
    let badi = BadiDate::try_from(naive).unwrap();
    assert_eq!(badi, BadiDate::new(182, BadiMonth::Ala, 19).unwrap());
    assert_eq!(NaiveDate::from(badi), naive);
    assert_matches!(
        BadiDate::try_from(NaiveDate::from_ymd_opt(3000, 3, 21).unwrap()),
        Err(Error::DateNotSupported)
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
    let nairobi = place(-1.2921, 36.8219, "Africa/Nairobi");
    let clock = Nairobi.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap();
    let expected = BadiMoment::at_chrono(clock, &nairobi).unwrap();
    assert_eq!(
        expected.zoned_date_time().timestamp().to_string(),
        "2026-03-20T15:00:00Z"
    );
    assert_eq!(
        BadiMoment::at_chrono(clock.with_timezone(&Utc), &nairobi).unwrap(),
        expected
    );
    let offset = FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap();
    assert_eq!(
        BadiMoment::at_chrono(clock.with_timezone(&offset), &nairobi).unwrap(),
        expected
    );
    assert_eq!(
        BadiMoment::at_chrono(clock.with_timezone(&Tokyo), &nairobi).unwrap(),
        expected
    );
    let round_trip = DateTime::<Tz>::try_from(expected).unwrap();
    assert_eq!(round_trip, clock);
    assert_eq!(round_trip.timezone(), Nairobi);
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
        assert_eq!(
            badi.zoned_date_time().timestamp().to_string(),
            utc,
            "{zone}"
        );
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

// Every Chrono-Tz zone is one of Jiff's, by the same name, and a moment
// written on its clock is the same moment.
#[test]
fn every_chrono_tz_variant_converts() {
    let lima = place(-12.0464, -77.0428, "America/Lima");
    for zone in chrono_tz::TZ_VARIANTS {
        let jiff_zone = chrono_compat::to_jiff_time_zone(zone)
            .unwrap_or_else(|error| panic!("{}: {error}", zone.name()));
        assert_eq!(jiff_zone.iana_name(), Some(zone.name()));
        let clock = zone.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap();
        let moment = BadiMoment::at_chrono(clock, &lima).unwrap();
        assert_eq!(
            moment.zoned_date_time().timestamp().as_second(),
            clock.timestamp(),
            "{}",
            zone.name()
        );
    }
}

#[test]
fn nanoseconds_and_supported_range_edges_survive() {
    let naive = NaiveDate::from_ymd_opt(2026, 3, 20)
        .unwrap()
        .and_hms_nano_opt(18, 0, 0, 999_999_999)
        .unwrap();
    let kathmandu = place(27.7172, 85.324, "Asia/Kathmandu");
    let moment = BadiMoment::at_chrono(naive.and_utc(), &kathmandu).unwrap();
    assert_eq!(moment.zoned_date_time().time().nanosecond(), 999);
    assert_eq!(moment.zoned_date_time().subsec_nanosecond(), 999_999_999);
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
        Err(Error::DateNotSupported)
    );
}

// Before 1970, Jiff counts a moment's seconds and its fraction both below
// zero; Chrono counts the fraction up from the second before. Half a second
// before 1970, as Chrono's own parser reads it, and a sunset in 1943
// (100 BE), which has a fraction as every computed sunset does, printed by
// each library.
#[test]
fn a_fraction_of_a_second_before_1970_survives() {
    let text = "1969-12-31T23:59:59.5Z";
    let auckland = place(-36.8485, 174.7633, "Pacific/Auckland");
    let moment = BadiMoment::at(text.parse::<Timestamp>().unwrap(), &auckland).unwrap();
    let chrono = DateTime::<Tz>::try_from(moment).unwrap();
    assert_eq!(chrono, DateTime::parse_from_rfc3339(text).unwrap());
    assert_eq!(
        (chrono.timestamp(), chrono.timestamp_subsec_nanos()),
        (-1, 500_000_000)
    );

    let sunset = BadiDate::new(100, BadiMonth::Baha, 1)
        .unwrap()
        .start(&auckland);
    assert_ne!(sunset.zoned_date_time().subsec_nanosecond(), 0);
    let chrono = DateTime::<Tz>::try_from(sunset.clone()).unwrap();
    assert_eq!(
        chrono
            .with_timezone(&Utc)
            .to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
        sunset.zoned_date_time().timestamp().to_string()
    );
    assert_eq!(BadiMoment::at_chrono(chrono, &auckland).unwrap(), sunset);
}

// Chrono's own range is far wider than Jiff's: its first and last moments,
// about 262,000 years either way, are out of range, not a panic.
#[test]
fn chrono_moments_outside_jiff_are_out_of_range() {
    for moment in [DateTime::<Utc>::MIN_UTC, DateTime::<Utc>::MAX_UTC] {
        assert_matches!(
            BadiMoment::at_chrono(moment, &Location::TEHRAN),
            Err(Error::DateNotSupported),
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
        assert_eq!(moment.unwrap().zoned_date_time().timestamp(), expected);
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
            // In the Congo, on UTC+1.
            &Location::new(Coordinates::new(0.0, 15.0).unwrap(), zone),
        )
        .unwrap()
    };

    let named = moment_at(jiff::tz::TimeZone::get("Factory").unwrap());
    let error = DateTime::<Tz>::try_from(named).unwrap_err();
    let inner = match &error {
        Error::ChronoTzConversion { name, source } => {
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
    assert_matches!(error.clone(), Error::ChronoTzConversion { .. });

    let unnamed = moment_at(jiff::tz::TimeZone::fixed(jiff::tz::offset(1)));
    let error = DateTime::<Tz>::try_from(unnamed).unwrap_err();
    match &error {
        Error::ChronoTzConversion { name, source } => {
            assert!(!name.is_empty());
            assert_matches!(source, None);
        }
        other => panic!("expected an unnamed-zone conversion error, got {other:?}"),
    }
    assert_matches!(error.source(), None);
}
