//! The edges: days a clock skipped or repeated at the date line, the 60th
//! parallels, the first and last supported dates, and dates past what Jiff or
//! the astronomy can hold.

use std::assert_matches;

use badi_date::{
    BadiDate, BadiDateError, BadiDateLike, BadiMoment, BadiMonth, BahaiEvent, LocalMoments,
    Location,
};
use jiff::{
    SignedDuration, Timestamp, ToSpan, ZonedDateTime,
    civil::{Date, Time},
    tz::{Offset, TimeZone},
};

mod common;
use common::place;

const NOON: Time = Time::constant(12, 0, 0, 0);

/// The Badí‘ date that ends on a Gregorian day.
fn ending(day: &str) -> BadiDate {
    BadiDate::try_from(day.parse::<Date>().unwrap()).unwrap()
}

fn first_date() -> BadiDate {
    BadiDate::new(1, BadiMonth::Baha, 1).unwrap()
}

fn last_date() -> BadiDate {
    BadiDate::new(1155, BadiMonth::Ala, 19).unwrap()
}

fn clock(moment: &BadiMoment) -> String {
    moment.zoned().datetime().to_string()
}

/// `latitude`, `longitude` on a clock `hours` from UTC.
fn at_offset(latitude: f64, longitude: f64, hours: i32) -> Location {
    let zone = TimeZone::fixed(Offset::from_seconds(hours * 3600).unwrap());
    Location::new(
        badi_date::Coordinates::new(latitude, longitude).unwrap(),
        zone,
    )
}

// Every place whose clock skipped a whole day since 1844, by moving to the
// other side of the date line (IANA, `asia` and `australasia`). The Badí‘ date
// ending on that day never happened there: everything asked of it is the next
// date's, no clock time falls on it, and a day's move steps over it.
#[test]
fn a_day_skipped_at_the_date_line() {
    for (name, place, before, skipped, after) in [
        (
            "Manila",
            place(14.5995, 120.9842, "Asia/Manila"),
            "1844-12-30",
            "1844-12-31",
            "1845-01-01",
        ),
        (
            "Guam",
            place(13.4757, 144.7489, "Pacific/Guam"),
            "1844-12-30",
            "1844-12-31",
            "1845-01-01",
        ),
        (
            "Palau",
            place(7.3411, 134.4772, "Pacific/Palau"),
            "1844-12-30",
            "1844-12-31",
            "1845-01-01",
        ),
        (
            "Kosrae",
            place(5.3167, 162.9833, "Pacific/Kosrae"),
            "1844-12-30",
            "1844-12-31",
            "1845-01-01",
        ),
        (
            "Kwajalein",
            place(8.7167, 167.7333, "Pacific/Kwajalein"),
            "1993-08-20",
            "1993-08-21",
            "1993-08-22",
        ),
        (
            "Kiritimati",
            place(1.8721, -157.4278, "Pacific/Kiritimati"),
            "1994-12-30",
            "1994-12-31",
            "1995-01-01",
        ),
        (
            "Kanton",
            place(-2.8106, -171.6810, "Pacific/Kanton"),
            "1994-12-30",
            "1994-12-31",
            "1995-01-01",
        ),
        (
            "Apia",
            place(-13.8333, -171.7667, "Pacific/Apia"),
            "2011-12-29",
            "2011-12-30",
            "2011-12-31",
        ),
        (
            "Tokelau",
            place(-9.3803, -171.2188, "Pacific/Fakaofo"),
            "2011-12-29",
            "2011-12-30",
            "2011-12-31",
        ),
    ] {
        let (never, next) = (ending(skipped), ending(after));
        assert_eq!(never.start(&place), next.start(&place), "{name}");
        assert_eq!(never.start(&place).date(), next, "{name}");
        assert_eq!(never.sunrise(&place), next.sunrise(&place), "{name}");
        assert_eq!(never.solar_noon(&place), next.solar_noon(&place), "{name}");
        assert_eq!(
            clock(&never.midnight(&place)),
            format!("{after}T00:00:00"),
            "{name}"
        );
        for hour in 0..24 {
            let time = Time::new(hour, 0, 0, 0).unwrap();
            assert_eq!(
                never.and_time(time).and_location(&place).unwrap(),
                LocalMoments::None,
                "{name} {hour}:00"
            );
        }
        let LocalMoments::One(noon) = ending(before).and_time(NOON).and_location(&place).unwrap()
        else {
            panic!("{name}: noon on {before} must come once")
        };
        assert_eq!((&noon + 1.day()).date(), next, "{name}");
        assert_eq!(noon.next_day().unwrap().date(), next, "{name}");
        // Noon to noon over the skipped day is still about 24 hours.
        let next_noon = noon.checked_add_gregorian(1.day()).unwrap();
        assert_eq!(clock(&next_noon), format!("{after}T12:00:00"), "{name}");
        assert_eq!(
            next_noon.zoned().timestamp() - noon.zoned().timestamp(),
            SignedDuration::from_hours(24),
            "{name}"
        );
    }
}

// Places that moved the other way had the same Gregorian day twice (IANA,
// `australasia`). The Badí‘ date ending on the day after it begins at the
// first of its two sunsets, so it lasts two days, and noon comes on it twice.
#[test]
fn a_day_repeated_at_the_date_line() {
    for (name, place, day_after, noons) in [
        (
            "Pago Pago",
            place(-14.2781, -170.7025, "Pacific/Pago_Pago"),
            "1892-07-05",
            ["1892-07-04T12:00:00", "1892-07-05T12:00:00"],
        ),
        (
            "Apia",
            place(-13.8333, -171.7667, "Pacific/Apia"),
            "1892-07-05",
            ["1892-07-04T12:00:00", "1892-07-05T12:00:00"],
        ),
        (
            "Rarotonga",
            place(-21.2292, -159.7763, "Pacific/Rarotonga"),
            "1899-12-26",
            ["1899-12-25T12:00:00", "1899-12-26T12:00:00"],
        ),
    ] {
        let date = ending(day_after);
        let length = date.start(&place).day_duration();
        let off = (length - SignedDuration::from_hours(48)).abs();
        assert!(off < SignedDuration::from_mins(3), "{name}: {length}");
        let LocalMoments::Two { earlier, later } =
            date.and_time(NOON).and_location(&place).unwrap()
        else {
            panic!("{name}: noon must come twice")
        };
        assert_eq!([clock(&earlier), clock(&later)], noons, "{name}");
        assert_eq!(
            later.zoned().timestamp() - earlier.zoned().timestamp(),
            SignedDuration::from_hours(24),
            "{name}"
        );
    }
}

// Exactly 60° keeps the real Sun, the whole way round; one step of the
// coordinates beyond it (about 1 m), outside the clock regions, the day runs
// from 18:00 to 18:00 with sunrise at 06:00 and noon at 12:00.
//
// The length of daylight at 60°, from the sunrise equation by hand:
// cos H = (sin −0.833° − sin 60° sin ±23.44°) / (cos 60° cos 23.44°), and
// daylight is 2H ÷ 15° an hour: 18 h 52 min at the summer solstice, 5 h 52 min
// at the winter one.
#[test]
fn both_60th_parallels_all_the_way_round() {
    let (long, short) = (18 * 60 + 52, 5 * 60 + 52);
    // North: the Atlantic and Russia, outside the regions. South: ocean.
    let north = [-30, 60, 90, 120, 150];
    let south = [
        -180, -150, -120, -90, -60, -30, 0, 30, 60, 90, 120, 150, 180,
    ];
    let parallels = north
        .map(|longitude| (1.0, longitude))
        .into_iter()
        .chain(south.map(|longitude| (-1.0, longitude)));
    for (side, longitude) in parallels {
        let on = at_offset(60.0 * side, longitude.into(), longitude / 15);
        let beyond = at_offset(60.000_01 * side, longitude.into(), longitude / 15);
        let (june, december) = if side > 0.0 {
            (long, short)
        } else {
            (short, long)
        };
        for (day, daylight) in [("2026-06-21", june), ("2026-12-21", december)] {
            let context = format!("{on:?} {day}");
            let date = ending(day);
            let sunset = date.end(&on).unwrap().zoned().timestamp();
            let lasted = sunset - date.sunrise(&on).zoned().timestamp();
            let off = (lasted - SignedDuration::from_mins(daylight)).abs();
            assert!(off < SignedDuration::from_mins(2), "{context}: {lasted}");

            assert_eq!(
                clock(&date.end(&beyond).unwrap()),
                format!("{day}T18:00:00")
            );
            assert_eq!(clock(&date.sunrise(&beyond)), format!("{day}T06:00:00"));
            assert_eq!(clock(&date.solar_noon(&beyond)), format!("{day}T12:00:00"));
            // The real Sun is still there to ask for, a metre away.
            let real = beyond.real_sunset(day.parse().unwrap()).unwrap().unwrap();
            let apart = (real.timestamp() - sunset).abs();
            assert!(apart < SignedDuration::from_secs(1), "{context}: {apart}");
        }
    }
}

// The first and last moments Jiff holds, thousands of years outside the
// calendar.
#[test]
fn moments_at_the_ends_of_jiff_are_not_supported() {
    for place in [
        Location::TEHRAN,
        place(-18.1248, 178.4501, "Pacific/Fiji"),
        place(-17.5516, -149.5585, "Pacific/Tahiti"),
    ] {
        for moment in [Timestamp::MIN, Timestamp::MAX] {
            assert_matches!(
                BadiMoment::at(moment, &place),
                Err(BadiDateError::DateNotSupported),
                "{moment} at {place:?}"
            );
        }
    }
}

// The real Sun on the first and last days Jiff holds is an error, never a
// panic, on either side of the world and of the date line.
#[test]
fn the_real_sun_at_the_ends_of_jiff_is_an_error() {
    let days = [
        Date::MIN,
        Date::MIN.tomorrow().unwrap(),
        Date::MAX.yesterday().unwrap(),
        Date::MAX,
    ];
    // Ṭihrán, Guam, Honolulu, and Papeete, whose last noon is within two
    // minutes of the last moment Jiff holds, 22:00 UTC on 30 December 9999.
    for place in [
        Location::TEHRAN,
        place(13.4757, 144.7489, "Pacific/Guam"),
        place(21.3069, -157.8583, "Pacific/Honolulu"),
        place(-17.5516, -149.5585, "Pacific/Tahiti"),
    ] {
        for day in days {
            for result in [
                place.real_sunset(day),
                place.real_sunrise(day),
                place.real_solar_noon(day).map(Some),
            ] {
                assert_matches!(
                    result,
                    Err(BadiDateError::DateNotSupported),
                    "{day} at {place:?}"
                );
            }
        }
    }
}

// A date past its last day, or before its first, has no next or previous one
// to step to; every other step from the ends works, at a location too.
#[test]
fn stepping_at_the_ends_of_the_calendar() {
    let auckland = place(-36.8485, 174.7633, "Pacific/Auckland");
    let (first, last) = (first_date().start(&auckland), last_date().start(&auckland));
    assert_matches!(
        last.next_day_with_events(),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        first.previous_day_with_events(),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(last.end(), Err(BadiDateError::DateNotSupported));
    assert_matches!(
        last_date().end(&auckland),
        Err(BadiDateError::DateNotSupported)
    );
    assert_eq!(last.previous_day().unwrap().date(), last_date() - 1.day());
    assert_eq!(first.next_day().unwrap().date(), first_date() + 1.day());
}

// Years and months no calendar here has: past Jiff's last year, before 1 BE,
// and March 2999, whose last days are after 1155 BE ends on the 19th.
#[test]
fn events_outside_the_calendar_are_errors() {
    assert_matches!(
        BahaiEvent::in_month(0, BadiMonth::Baha),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        BahaiEvent::in_month(1156, BadiMonth::Baha),
        Err(BadiDateError::DateNotSupported)
    );
    for (year, month) in [(10_000, 1), (1844, 2), (1844, 3), (2999, 3), (2999, 4)] {
        assert_matches!(
            BahaiEvent::in_gregorian_month(year, month),
            Err(BadiDateError::DateNotSupported),
            "{year}-{month}"
        );
    }
    assert_matches!(BahaiEvent::in_gregorian_month(2999, 2), Ok(_));
    assert_matches!(BahaiEvent::in_gregorian_month(1844, 4), Ok(_));
}

// A moment becomes Jiff's own on the same clock, in every kind of zone.
#[test]
fn a_moment_becomes_jiffs() {
    let timestamp: Timestamp = "2026-07-01T00:00:00Z".parse().unwrap();
    for (place, expected) in [
        (
            place(-43.9535, -176.5597, "Pacific/Chatham"),
            "2026-07-01T12:45:00",
        ),
        (
            place(27.7172, 85.3240, "Asia/Kathmandu"),
            "2026-07-01T05:45:00",
        ),
        (
            place(-72.0117, 2.5350, "Antarctica/Troll"),
            "2026-07-01T02:00:00",
        ),
        (
            place(47.5615, -52.7126, "America/St_Johns"),
            "2026-06-30T21:30:00",
        ),
    ] {
        let zoned = ZonedDateTime::from(BadiMoment::at(timestamp, &place).unwrap());
        assert_eq!(zoned.timestamp(), timestamp);
        assert_eq!(zoned.datetime().to_string(), expected);
        assert_eq!(zoned.time_zone(), place.time_zone());
    }
}

// Jiff's widest offset is 25:59:59, and RFC 3339 has no seconds: rounded to
// the minute it is 26:00, past the limit, so the moment cannot be saved.
#[test]
fn an_offset_that_rounds_past_the_limit_cannot_be_saved() {
    let timestamp: Timestamp = "2026-03-21T00:00:00Z".parse().unwrap();
    for offset in [Offset::MAX, Offset::MIN] {
        let place = Location::new(
            badi_date::Coordinates::new(0.0, 0.0).unwrap(),
            TimeZone::fixed(offset),
        );
        let moment = BadiMoment::at(timestamp, &place).unwrap();
        assert_matches!(serde_json::to_string(&moment), Err(_), "{offset}");
    }
}

// Saved moments and places with a part missing, of the wrong kind, or
// impossible are errors, not panics.
#[test]
fn malformed_saved_moments_and_places_are_errors() {
    let suva = r#"{"coordinates":{"latitude":-18.1248,"longitude":178.4501},"time_zone":"Pacific/Fiji","approximate":false}"#;
    assert_matches!(serde_json::from_str::<Location>(suva), Ok(_));
    for json in [
        r#"{"coordinates":{"latitude":-18.1248},"time_zone":"Pacific/Fiji","approximate":false}"#,
        r#"{"coordinates":{"latitude":-98.1,"longitude":178.4501},"time_zone":"Pacific/Fiji","approximate":false}"#,
        r#"{"coordinates":{"latitude":-18.1248,"longitude":178.4501},"approximate":false}"#,
        r#"{"coordinates":{"latitude":-18.1248,"longitude":178.4501},"time_zone":"+12:00:00:00","approximate":false}"#,
        r#"{"coordinates":{"latitude":-18.1248,"longitude":178.4501},"time_zone":"+26:00","approximate":false}"#,
        r#"{"coordinates":{"latitude":-18.1248,"longitude":178.4501},"time_zone":"12:00","approximate":false}"#,
    ] {
        assert_matches!(serde_json::from_str::<Location>(json), Err(_), "{json}");
    }
    for (moment, valid) in [
        (r#""2026-03-20T18:00:00Z""#, true),
        (r#""1844-01-01T00:00:00Z""#, false),
        (r#""2026-03-20""#, false),
        ("5", false),
    ] {
        let json = format!(r#"{{"moment":{moment},"location":{suva}}}"#);
        let read = serde_json::from_str::<BadiMoment>(&json);
        assert_eq!(read.is_ok(), valid, "{json}");
    }
    assert_matches!(
        serde_json::from_str::<BadiMoment>(&format!(r#"{{"location":{suva}}}"#)),
        Err(_)
    );
}

// A clock with no name has no main city.
#[test]
fn an_unnamed_zone_has_no_city() {
    for zone in [
        TimeZone::fixed(Offset::from_seconds(-12_600).unwrap()),
        TimeZone::posix("NZST-12NZDT,M9.5.0,M4.1.0/3").unwrap(),
    ] {
        assert_matches!(
            Location::approximate_from_time_zone(zone),
            Err(BadiDateError::TimeZoneHasNoLocation(name)) if !name.is_empty()
        );
    }
}
