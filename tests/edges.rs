//! The edges: days a clock skipped or repeated at the date line, the 60th
//! parallels, the first and last supported dates, and dates past what Jiff or
//! the astronomy can hold.

use std::assert_matches;

use badi_date::{
    BadiDate, BadiDateLike, BadiMoment, BadiMonth, BahaiEvent, Error, LocalMoments, Location,
};
use jiff::{
    SignedDuration, Timestamp, ToSpan, ZonedDateTime,
    civil::{Date, Time},
    tz::{self, Offset, TimeZone},
};

mod common;
use common::{ending, place};

const NOON: Time = Time::constant(12, 0, 0, 0);

fn first_date() -> BadiDate {
    BadiDate::new(1, BadiMonth::Baha, 1).unwrap()
}

fn last_date() -> BadiDate {
    BadiDate::new(1155, BadiMonth::Ala, 19).unwrap()
}

fn clock(moment: &BadiMoment) -> String {
    moment.zoned_date_time().datetime().to_string()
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
        assert_eq!(never.start(&place).badi_date(), next, "{name}");
        assert_eq!(never.sunrise(&place), next.sunrise(&place), "{name}");
        assert_eq!(never.noon(&place), next.noon(&place), "{name}");
        assert_eq!(never.solar_noon(&place), next.solar_noon(&place), "{name}");
        // Samoa was on daylight saving time then.
        let midnight = if name == "Apia" {
            "01:00:00"
        } else {
            "00:00:00"
        };
        assert_eq!(
            clock(&never.standard_midnight(&place)),
            format!("{after}T{midnight}"),
            "{name}"
        );
        assert_eq!(
            never.standard_noon(&place),
            next.standard_noon(&place),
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
        assert_eq!((&noon + 1.day()).badi_date(), next, "{name}");
        assert_eq!(noon.next_day().unwrap().badi_date(), next, "{name}");
        // Noon to noon over the skipped day is still about 24 hours.
        let next_noon = noon.checked_add_gregorian(1.day()).unwrap();
        assert_eq!(clock(&next_noon), format!("{after}T12:00:00"), "{name}");
        assert_eq!(
            next_noon.zoned_date_time().timestamp() - noon.zoned_date_time().timestamp(),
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
            later.zoned_date_time().timestamp() - earlier.zoned_date_time().timestamp(),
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
            let sunset = date.end(&on).unwrap().zoned_date_time().timestamp();
            let lasted = sunset - date.sunrise(&on).zoned_date_time().timestamp();
            let off = (lasted - SignedDuration::from_mins(daylight)).abs();
            assert!(off < SignedDuration::from_mins(2), "{context}: {lasted}");

            assert_eq!(
                clock(&date.end(&beyond).unwrap()),
                format!("{day}T18:00:00")
            );
            assert_eq!(clock(&date.sunrise(&beyond)), format!("{day}T06:00:00"));
            assert_eq!(
                clock(&date.standard_noon(&beyond)),
                format!("{day}T12:00:00")
            );
            // The real Sun is still there to ask for, a metre away.
            let real = beyond.real_sunset(day.parse().unwrap()).unwrap().unwrap();
            let apart = (real.timestamp() - sunset).abs();
            assert!(apart < SignedDuration::from_secs(1), "{context}: {apart}");
        }
    }
}

/// Places that keep the real Sun, on both sides of the equator.
fn sun_places() -> [Location; 6] {
    [
        Location::TEHRAN,
        place(43.6532, -79.3832, "America/Toronto"),
        place(-1.2921, 36.8219, "Africa/Nairobi"),
        place(-36.8485, 174.7633, "Pacific/Auckland"),
        place(-54.8019, -68.3030, "America/Argentina/Ushuaia"),
        place(51.5074, -0.1278, "Europe/London"),
    ]
}

// `standard_midnight` and `standard_noon` are 0:00 and 12:00 standard time on
// the same Badí‘ date, so 12 hours apart, and later on the clock by what
// daylight saving adds. The clocks are IANA's.
#[test]
fn midnight_and_noon_are_in_standard_time() {
    let tromso = place(69.6492, 18.9553, "Europe/Oslo");
    let auckland = place(-36.8485, 174.7633, "Pacific/Auckland");
    let nairobi = place(-1.2921, 36.8219, "Africa/Nairobi");
    for (place, day, midnight, noon) in [
        // Winter and summer; then the days the clock goes from 2:00 to 3:00,
        // and from 3:00 to 2:00, between midnight and noon.
        (&tromso, "2026-12-21", "00:00:00", "12:00:00"),
        (&tromso, "2026-06-21", "01:00:00", "13:00:00"),
        (&tromso, "2026-03-29", "00:00:00", "13:00:00"),
        (&tromso, "2026-10-25", "01:00:00", "12:00:00"),
        // South of the equator, summer is in March.
        (&auckland, "2026-03-21", "01:00:00", "13:00:00"),
        (&auckland, "2026-06-21", "00:00:00", "12:00:00"),
        // No daylight saving, on the first and last supported dates too.
        (&nairobi, "1844-03-21", "00:00:00", "12:00:00"),
        (&nairobi, "2026-06-21", "00:00:00", "12:00:00"),
        (&nairobi, "2999-03-19", "00:00:00", "12:00:00"),
        // Daylight saving begins at 0:00, which the clock jumps over.
        (
            &place(30.0444, 31.2357, "Africa/Cairo"),
            "2026-04-24",
            "01:00:00",
            "13:00:00",
        ),
        // Daylight saving of 30 minutes, and of 2 hours.
        (
            &place(-31.5553, 159.0821, "Australia/Lord_Howe"),
            "2026-01-15",
            "00:30:00",
            "12:30:00",
        ),
        (
            &place(-72.0117, 2.5350, "Antarctica/Troll"),
            "2026-06-21",
            "02:00:00",
            "14:00:00",
        ),
        // The standard time itself changed, from 12:00 to 13:00.
        (
            &place(15.5007, 32.5599, "Africa/Khartoum"),
            "2000-01-15",
            "00:00:00",
            "13:00:00",
        ),
        // The clock crossed the date line during daylight saving, so the
        // standard time before it is a day off.
        (
            &place(-13.8333, -171.7667, "Pacific/Apia"),
            "2011-12-31",
            "01:00:00",
            "13:00:00",
        ),
        // Turkey's last daylight saving: that September it became the
        // standard time.
        (
            &place(41.0082, 28.9784, "Europe/Istanbul"),
            "2016-07-15",
            "01:00:00",
            "13:00:00",
        ),
        // The standard time changed as daylight saving began, from UTC-1 to
        // UTC-2, so the clock did not move until October.
        (
            &place(70.4853, -21.9667, "America/Scoresbysund"),
            "2024-07-01",
            "01:00:00",
            "13:00:00",
        ),
        // Moscow time, the standard time until 20 September 1941. The clock
        // changed next to German summer time, which is marked as daylight
        // saving and is behind Moscow time, but belongs to a new standard
        // time (IANA, `europe`, Europe/Kyiv).
        (
            &place(50.4501, 30.5234, "Europe/Kyiv"),
            "1941-06-15",
            "00:00:00",
            "12:00:00",
        ),
    ] {
        let date = ending(day);
        let start = date.start(place);
        for (found, time) in [
            (date.standard_midnight(place), midnight),
            (start.standard_midnight(), midnight),
            (date.standard_noon(place), noon),
            (start.standard_noon(), noon),
        ] {
            assert_eq!(clock(&found), format!("{day}T{time}"), "{place:?}");
            assert_eq!(found.badi_date(), date, "{place:?} {day}");
        }
        assert_eq!(
            date.standard_noon(place).zoned_date_time().timestamp()
                - date.standard_midnight(place).zoned_date_time().timestamp(),
            SignedDuration::from_hours(12),
            "{place:?} {day}"
        );
    }
}

// Ireland's clock is an hour ahead in summer. Jiff's time zone data marks
// the summer as daylight saving; the main form of the IANA data marks the
// winter instead, as an hour behind Irish Standard Time (`europe`, "Rule
// Eire ... -1:00", whose rule for the years ahead is
// `IST-1GMT0,M10.5.0,M3.5.0/1`). It is one clock, so standard time is the
// same whichever half is marked: the clock when it is least ahead. Noon and
// midnight are 12:00 and 0:00 in winter, 13:00 and 1:00 in summer, also on
// the days the clock changes, at 1:00 UTC on 29 March and 25 October 2026.
#[test]
fn standard_time_is_the_same_whichever_half_is_marked_daylight_saving() {
    let dublin = badi_date::Coordinates::new(53.3333, -6.25).unwrap();
    let summer_marked = TimeZone::get("Europe/Dublin").unwrap();
    let winter_marked = TimeZone::posix("IST-1GMT0,M10.5.0,M3.5.0/1").unwrap();
    // One clock through the year, marked the opposite way.
    for month in 1..=12 {
        let moment: Timestamp = format!("2026-{month:02}-15T12:00:00Z").parse().unwrap();
        let (ours, theirs) = (
            summer_marked.to_offset_info(moment),
            winter_marked.to_offset_info(moment),
        );
        assert_eq!(ours.offset(), theirs.offset(), "{month}");
        assert_ne!(ours.dst(), theirs.dst(), "{month}");
    }
    for zone in [summer_marked, winter_marked] {
        let place = Location::new(dublin, zone);
        for (day, midnight, noon) in [
            ("2026-01-15", "00:00:00", "12:00:00"),
            ("2026-07-15", "01:00:00", "13:00:00"),
            ("2026-03-29", "00:00:00", "13:00:00"),
            ("2026-10-25", "01:00:00", "12:00:00"),
        ] {
            let date = ending(day);
            let found = (date.standard_midnight(&place), date.standard_noon(&place));
            assert_eq!(clock(&found.0), format!("{day}T{midnight}"), "{place:?}");
            assert_eq!(clock(&found.1), format!("{day}T{noon}"), "{place:?}");
            // Winter time is UTC, so they are 0:00 and 12:00 UTC all year.
            assert_eq!(
                found.0.zoned_date_time().timestamp().to_string(),
                format!("{day}T00:00:00Z"),
                "{place:?}"
            );
            assert_eq!(
                found.1.zoned_date_time().timestamp().to_string(),
                format!("{day}T12:00:00Z"),
                "{place:?}"
            );
            assert_eq!(found.0.badi_date(), date, "{place:?} {day}");
            assert_eq!(found.1.badi_date(), date, "{place:?} {day}");
        }
    }
}

// The solar midnight is halfway between the solar noons on each side of it.
// The Sun's noon moves by at most 30 seconds a day, and that movement changes
// slowly, so the halfway point is right to within 2 seconds.
#[test]
fn solar_midnight_is_halfway_between_the_noons() {
    for place in sun_places() {
        for day in ["2026-02-11", "2026-03-21", "2026-06-21", "2026-12-21"] {
            let date = ending(day);
            let before = (date - 1.day())
                .solar_noon(&place)
                .zoned_date_time()
                .timestamp();
            let after = date.solar_noon(&place).zoned_date_time().timestamp();
            let halfway = before + (after - before) / 2;
            let midnight = date.solar_midnight(&place);
            let off = (midnight.zoned_date_time().timestamp() - halfway).abs();
            assert!(off < SignedDuration::from_secs(2), "{place:?} {day}: {off}");
            assert_eq!(midnight.badi_date(), date, "{place:?} {day}");
            let start = date.start(&place);
            assert_eq!(start.solar_midnight(), midnight);
        }
    }
}

// The solar noon and midnight are the Sun's where clock times are kept too,
// also in the polar day and night: each within 17 minutes (the most the Sun
// runs ahead or behind) of the mean one, 4 minutes earlier for each degree
// east. Tromsø at 18.9553° E: 10:44 and 22:44 UTC; Reykjavík at 21.9426° W:
// 13:28 and 1:28 UTC. In Tromsø in winter, the solar midnight comes before
// 0:00 on the clock (23:42 on 20 December), on the same Badí‘ date.
#[test]
fn solar_noon_and_midnight_where_clock_times_are_kept() {
    let tromso = place(69.6492, 18.9553, "Europe/Oslo");
    let reykjavik = place(64.1466, -21.9426, "Atlantic/Reykjavik");
    for (place, day, midnight, noon) in [
        (
            &tromso,
            "2026-06-21",
            "2026-06-20T22:44:00Z",
            "2026-06-21T10:44:00Z",
        ),
        (
            &tromso,
            "2026-12-21",
            "2026-12-20T22:44:00Z",
            "2026-12-21T10:44:00Z",
        ),
        (
            &reykjavik,
            "2026-06-21",
            "2026-06-21T01:28:00Z",
            "2026-06-21T13:28:00Z",
        ),
        (
            &reykjavik,
            "2026-12-21",
            "2026-12-21T01:28:00Z",
            "2026-12-21T13:28:00Z",
        ),
    ] {
        let date = ending(day);
        for (found, mean) in [
            (date.solar_midnight(place), midnight),
            (date.solar_noon(place), noon),
        ] {
            let mean: Timestamp = mean.parse().unwrap();
            let off = (found.zoned_date_time().timestamp() - mean).abs();
            assert!(off <= SignedDuration::from_mins(17), "{day}: {found:?}");
            assert_eq!(found.badi_date(), date, "{day}: {found:?}");
        }
    }
    let before_zero = ending("2026-12-21").solar_midnight(&tromso);
    assert_eq!(
        before_zero.zoned_date_time().date(),
        "2026-12-20".parse::<Date>().unwrap()
    );
}

// The first supported solar midnight is that of 1 Bahá 1 BE; the last, of
// 19 ‘Alá’ 1155 BE.
#[test]
fn solar_midnight_outside_the_calendar_is_an_error() {
    let ushuaia = place(-54.8019, -68.3030, "America/Argentina/Ushuaia");
    for (day, supported) in [
        ("1844-03-20", false),
        ("1844-03-21", true),
        ("2999-03-19", true),
        ("2999-03-20", false),
    ] {
        let found = ushuaia.solar_midnight(day.parse().unwrap());
        assert_eq!(found.is_ok(), supported, "{day}: {found:?}");
    }
    assert_matches!(
        ushuaia.solar_midnight(Date::new(3001, 6, 1).unwrap()),
        Err(Error::DateNotSupported)
    );
}

// Before a place had a clock (`-00` in the time zone data, which puts it on
// UTC), its first real standard time is its clock: Kanton's is −12:00, from
// 31 August 1937; Casey's +08:00, from 1969; Vostok's +07:00, from 1957, and
// again after it closed from February to October 1994; Iqaluit's −05:00,
// though its first clock, on 1 August 1942, was an hour ahead of that (IANA,
// `australasia`, `antarctica` and `northamerica`). So every date begins in
// the evening, and its midnights and noons are its own.
#[test]
fn before_a_place_had_a_clock() {
    let kanton = place(-2.8106, -171.6810, "Pacific/Kanton");
    let casey = place(-66.2833, 110.5167, "Antarctica/Casey");
    let vostok = place(-78.4000, 106.9000, "Antarctica/Vostok");
    let iqaluit = place(63.7333, -68.4667, "America/Iqaluit");
    for (place, day, midnight) in [
        (&kanton, "1844-03-21", "1844-03-21T12:00:00Z"),
        (&kanton, "1900-06-21", "1900-06-21T12:00:00Z"),
        (&kanton, "1937-08-30", "1937-08-30T12:00:00Z"),
        (&kanton, "1937-08-31", "1937-08-31T12:00:00Z"),
        (&kanton, "1937-09-02", "1937-09-02T12:00:00Z"),
        (&casey, "1844-03-21", "1844-03-20T16:00:00Z"),
        (&casey, "1969-01-01", "1968-12-31T16:00:00Z"),
        (&vostok, "1844-03-21", "1844-03-20T17:00:00Z"),
        (&vostok, "1994-02-01", "1994-01-31T17:00:00Z"),
        (&vostok, "1994-06-21", "1994-06-20T17:00:00Z"),
        (&iqaluit, "1900-06-21", "1900-06-21T05:00:00Z"),
        (&iqaluit, "1942-08-01", "1942-08-01T05:00:00Z"),
    ] {
        let date = ending(day);
        let start = date.start(place);
        let began = start.zoned_date_time();
        assert_eq!(Some(began.date()), Date::from(date).yesterday().ok());
        assert!((17..=18).contains(&began.hour()), "{place:?} {began}");
        let expected: Timestamp = midnight.parse().unwrap();
        let noon = expected + SignedDuration::from_hours(12);
        assert_eq!(
            date.standard_midnight(place).zoned_date_time().timestamp(),
            expected
        );
        assert_eq!(
            date.standard_noon(place).zoned_date_time().timestamp(),
            noon
        );
        for found in [
            start.standard_midnight(),
            start.standard_noon(),
            start.solar_midnight(),
            start.solar_noon(),
            start.sunrise(),
        ] {
            assert_eq!(found.badi_date(), date, "{place:?} {found:?}");
            let again = BadiMoment::at(found.zoned_date_time(), place).unwrap();
            assert_eq!(
                again.zoned_date_time().offset(),
                found.zoned_date_time().offset(),
                "{found:?}"
            );
        }
    }
    // The clock shows its own midnight, not UTC's.
    let midnight = ending("1900-06-21").standard_midnight(&kanton);
    assert_eq!(clock(&midnight), "1900-06-21T00:00:00");

    // Kanton's clock did not jump when it began, so 13:00 the day before came
    // once. Iqaluit's jumped from 19:00 to 20:00.
    let time = |hour, minute| Time::new(hour, minute, 0, 0).unwrap();
    let once = ending("1937-08-30").and_time(time(13, 0));
    let LocalMoments::One(once) = once.and_location(&kanton).unwrap() else {
        panic!("13:00 must come once")
    };
    let expected: Timestamp = "1937-08-31T01:00:00Z".parse().unwrap();
    assert_eq!(once.zoned_date_time().timestamp(), expected);
    // The Sun set there after that jump, so on the new clock.
    let july_31 = "1942-07-31".parse().unwrap();
    let sunset = iqaluit.real_sunset(july_31).unwrap().unwrap();
    assert_eq!(sunset.offset(), tz::offset(-4), "{sunset}");
    let never = ending("1942-08-01").and_time(time(19, 30));
    assert_eq!(never.and_location(&iqaluit).unwrap(), LocalMoments::None);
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
                Err(Error::DateNotSupported),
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
                place.noon(day).map(Some),
                place.solar_noon(day).map(Some),
                place.solar_midnight(day).map(Some),
            ] {
                assert_matches!(result, Err(Error::DateNotSupported), "{day} at {place:?}");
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
    assert_matches!(last.next_day_with_events(), Err(Error::DateNotSupported));
    assert_matches!(
        first.previous_day_with_events(),
        Err(Error::DateNotSupported)
    );
    assert_matches!(last.end(), Err(Error::DateNotSupported));
    assert_matches!(last_date().end(&auckland), Err(Error::DateNotSupported));
    assert_eq!(
        last.previous_day().unwrap().badi_date(),
        last_date() - 1.day()
    );
    assert_eq!(
        first.next_day().unwrap().badi_date(),
        first_date() + 1.day()
    );
}

// Years and months no calendar here has: past Jiff's last year, before 1 BE,
// and March 2999, whose last days are after 1155 BE ends on the 19th.
#[test]
fn events_outside_the_calendar_are_errors() {
    assert_matches!(
        BahaiEvent::in_month(0, BadiMonth::Baha),
        Err(Error::DateNotSupported)
    );
    assert_matches!(
        BahaiEvent::in_month(1156, BadiMonth::Baha),
        Err(Error::DateNotSupported)
    );
    for (year, month) in [(10_000, 1), (1844, 2), (1844, 3), (2999, 3), (2999, 4)] {
        assert_matches!(
            BahaiEvent::in_gregorian_month(year, month),
            Err(Error::DateNotSupported),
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

// Saved moments and places with a part missing, of the wrong kind, or
// impossible are errors, not panics.
#[cfg(feature = "serde")]
#[test]
fn malformed_saved_moments_and_places_are_errors() {
    let suva = r#"{"latitude":-18.1248,"longitude":178.4501,"time_zone":"Pacific/Fiji"}"#;
    assert_matches!(serde_json::from_str::<Location>(suva), Ok(_));
    for json in [
        r#"{"latitude":-18.1248,"time_zone":"Pacific/Fiji"}"#,
        r#"{"latitude":-98.1,"longitude":178.4501,"time_zone":"Pacific/Fiji"}"#,
        r#"{"latitude":-18.1248,"longitude":178.4501}"#,
        r#"{"latitude":-18.1248,"longitude":178.4501,"time_zone":"+12:00:00:00"}"#,
        r#"{"latitude":-18.1248,"longitude":178.4501,"time_zone":"+26:00"}"#,
        r#"{"latitude":-18.1248,"longitude":178.4501,"time_zone":"12:00"}"#,
    ] {
        assert_matches!(serde_json::from_str::<Location>(json), Err(_), "{json}");
    }
    for (moment, valid) in [
        (r#""2026-03-20T18:00:00Z[Pacific/Fiji]""#, true),
        (r#""2026-03-21T06:00:00+12:00[Pacific/Fiji]""#, true),
        (r#""1844-01-01T00:00:00Z[Pacific/Fiji]""#, false),
        (r#""2026-03-20T18:00:00Z""#, false),
        (r#""2026-03-20T18:00:00Z[Pacific/Fiji""#, false),
        (r#""2026-03-20T18:00:00Z[Pacific/Atlantis]""#, false),
        (r#""2026-03-20T18:00:00Z[Etc/Unknown]""#, false),
        (r#""2026-03-20T18:00:00Z[]""#, false),
        (r#""2026-03-20T18:00:00[Pacific/Fiji]""#, false),
        (r#""2026-03-20[Pacific/Fiji]""#, false),
        ("5", false),
    ] {
        let json = format!(
            "{{\"zoned_date_time\":{moment},\"location\":{{\"latitude\":-18.1248,\"longitude\":178.4501,\"time_zone\":\"Pacific/Fiji\"}}}}"
        );
        let read = serde_json::from_str::<BadiMoment>(&json);
        assert_eq!(read.is_ok(), valid, "{json}");
    }
    for json in [
        "{\"location\":{\"latitude\":-18.1248,\"longitude\":178.4501,\"time_zone\":\"Pacific/Fiji\"}}",
        "{\"zoned_date_time\":\"2026-03-20T18:00:00Z[Pacific/Fiji]\",\"location\":{\"latitude\":-18.1248,\"time_zone\":\"Pacific/Fiji\"}}",
        "{\"zoned_date_time\":\"2026-03-20T18:00:00Z[Pacific/Fiji]\",\"location\":{\"latitude\":-98.1,\"longitude\":178.4501,\"time_zone\":\"Pacific/Fiji\"}}",
    ] {
        assert_matches!(serde_json::from_str::<BadiMoment>(json), Err(_), "{json}");
    }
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
            Err(Error::TimeZoneHasNoLocation(name)) if !name.is_empty()
        );
    }
}
