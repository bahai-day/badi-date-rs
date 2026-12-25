use crate::test_support::{
    DateTestExt as _, TimeZoneTestExt as _, ZonedTestExt as _, cities, location, world,
};
use jiff::{SignedDuration, Timestamp, civil::Date};
// Rules: "Types", "Location and time zone", "When a day begins",
// "Conversions", "Equality and order" and "Arithmetic" in docs/design.md.

use crate::{BadiDate, BadiDateError, BadiMoment, BadiMonth, Coordinates, Location};

fn littleton() -> Location {
    Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        jiff::tz::get!("America/Denver"),
    )
}

fn month(year: u16, month: u8, day: u16) -> BadiDate {
    BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
}

fn denver(y: i32, mo: u32, d: u32, h: u32, mi: u32, s: u32) -> Timestamp {
    jiff::tz::get!("America/Denver")
        .at_ymd_hms(y, mo, d, h, mi, s)
        .unwrap()
}

/// `moment` rounds to `second` (the design lists sunsets to the nearest
/// second).
fn within_second(moment: Timestamp, second: Timestamp) {
    let off = (moment - second).abs();
    assert!(
        off <= SignedDuration::from_millis(500),
        "{moment}, expected {second}"
    );
}

// The Badí‘ date in progress in cities around the world: the one that ends
// on a Gregorian day is in progress at 23:00 the evening before, just after
// midnight, and at noon. Minutes around sunset itself, in 68 cities:
// `the_date_changes_at_the_published_sunset`.
#[test]
fn date_in_progress() {
    let ayyamiha = |day| BadiDate::new(181, BadiMonth::AyyamIHa, day).unwrap();
    let days = [
        ((2024, 3, 19), month(180, 19, 19)),
        ((2024, 3, 20), month(181, 1, 1)),
        ((2024, 3, 21), month(181, 1, 2)),
        ((2024, 4, 7), month(181, 1, 19)),
        ((2024, 4, 8), month(181, 2, 1)),
        ((2024, 6, 4), month(181, 5, 1)),
        ((2024, 9, 6), month(181, 9, 19)),
        ((2024, 9, 7), month(181, 10, 1)),
        ((2024, 12, 29), month(181, 15, 19)),
        ((2024, 12, 30), month(181, 16, 1)),
        ((2025, 2, 24), month(181, 18, 19)),
        ((2025, 2, 25), ayyamiha(1)),
        ((2025, 2, 28), ayyamiha(4)),
        ((2025, 3, 1), month(181, 19, 1)),
        ((2025, 4, 8), month(182, 2, 1)),
    ];
    for (city, place) in cities() {
        for ((y, m, d), expected) in days {
            let start = expected.start(&place).unwrap();
            let end = expected.end(&place).unwrap();
            let clock = |day: Date, h, mi| {
                place
                    .time_zone()
                    .at_ymd_hms(
                        day.year().into(),
                        day.month() as u32,
                        day.day() as u32,
                        h,
                        mi,
                        0,
                    )
                    .unwrap()
            };
            let day = Date::from_ymd_opt(y, m, d).unwrap();
            for moment in [
                clock(day.yesterday().unwrap(), 23, 0),
                clock(day, 0, 15),
                clock(day, 12, 0),
            ] {
                let badi = BadiMoment::at(moment, &place).unwrap();
                assert_eq!(badi.date(), expected, "{city} {moment}");
                assert_eq!(badi.zoned().timestamp(), moment);
                assert!(start <= badi && badi < end, "{city} {moment}");
            }
        }
    }
}

// "A clock time on a Badí‘ date, at a location": the sunsets in Littleton as
// the crate computes them.
#[test]
fn start_and_end_in_littleton() {
    let jamal = month(183, 3, 1);
    let start = jamal.start(&littleton()).unwrap();
    let end = jamal.end(&littleton()).unwrap();
    within_second(start.zoned().timestamp(), denver(2026, 4, 27, 19, 50, 12));
    within_second(end.zoned().timestamp(), denver(2026, 4, 28, 19, 51, 12));
    assert_eq!(start.date(), jamal);
    assert_eq!(end.date(), month(183, 3, 2));
    let mashiyyat = month(183, 11, 1);
    let start = mashiyyat.start(&littleton()).unwrap();
    let end = mashiyyat.end(&littleton()).unwrap();
    within_second(start.zoned().timestamp(), denver(2026, 9, 26, 18, 50, 20));
    within_second(end.zoned().timestamp(), denver(2026, 9, 27, 18, 48, 42));
}

// The date changes at sunset: a second before is the day before.
#[test]
fn date_changes_at_sunset() {
    for (name, place) in world() {
        let start = month(183, 3, 1).start(&place).unwrap();
        let before = start.checked_sub(SignedDuration::from_secs(1)).unwrap();
        assert_eq!(before.date(), month(183, 2, 19), "{name}");
        assert_eq!(start.date(), month(183, 3, 1), "{name}");
    }
}

// A ship at 55° S, 100° W keeping UTC−2 (`Etc/GMT+2`), far ahead of the
// sun: in late December the sun sets after midnight on its clock, at
// 03:20 UTC (US Naval Observatory), 01:20 on the ship's clock. That sunset
// ends the Badí‘ date of the day before, so just after midnight the sun is
// still up and the date is the one that ends on the day before.
#[test]
fn sunset_after_midnight() {
    let ship = Location::new(
        Coordinates::new(-55.0, -100.0).unwrap(),
        jiff::tz::get!("Etc/GMT+2"),
    );
    let at = |d: u32, h: u32, m: u32| {
        let moment = jiff::tz::TimeZone::UTC
            .at_ymd_hms(2026, 12, d, h, m, 0)
            .unwrap();
        let badi = BadiMoment::at(moment, &ship).unwrap();
        Date::from(badi.date())
    };
    let day = |d: u32| Date::from_ymd_opt(2026, 12, d).unwrap();
    assert_eq!(at(21, 14, 0), day(21)); // noon on the ship
    assert_eq!(at(22, 1, 30), day(21)); // 23:30 on 21 December
    assert_eq!(at(22, 2, 30), day(21)); // 00:30 on 22 December, before sunset
    assert_eq!(at(22, 3, 30), day(22)); // 01:30 on 22 December, after sunset
    let date = BadiDate::try_from(day(22)).unwrap();
    let start = date
        .start(&ship)
        .unwrap()
        .zoned()
        .timestamp()
        .with_timezone(&jiff::tz::TimeZone::UTC);
    let usno = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 12, 22, 3, 20, 0)
        .unwrap();
    assert!(
        (start - usno).abs() < SignedDuration::from_mins(1),
        "{start}"
    );
}

// "When a day begins": in Norway the day begins at 18:00 on the location's
// clock.
#[test]
fn far_north_begins_at_18_00() {
    let tromso = Location::new(
        Coordinates::new(69.6492, 18.9553).unwrap(),
        jiff::tz::get!("Europe/Oslo"),
    );
    let day = BadiDate::try_from("2026-06-21".parse::<Date>().unwrap()).unwrap();
    let start = day.start(&tromso).unwrap();
    assert_eq!(
        start.zoned().timestamp(),
        jiff::tz::get!("Europe/Oslo")
            .at_ymd_hms(2026, 6, 20, 18, 0, 0)
            .unwrap()
    );
}

// "Location and time zone": a moment on any clock is put on the location's clock.
#[test]
fn moment_on_the_places_clock() {
    let utc = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 4, 28, 2, 0, 0)
        .unwrap();
    for (name, place) in world() {
        let badi = BadiMoment::at(utc, &place).unwrap();
        assert_eq!(badi.zoned().time_zone(), place.time_zone(), "{name}");
        assert_eq!(badi.zoned().timestamp(), utc, "{name}");
        assert_eq!(Timestamp::from(badi.clone()), utc, "{name}");
        assert_eq!(badi.location(), place, "{name}");
    }
    // 02:00 UTC is evening on 27 April in the Americas, morning on the 28th
    // in Asia: 1 Jamál in all, begun at sunset on the 27th.
    for (name, place) in cities() {
        let badi = BadiMoment::at(utc, &place).unwrap();
        // In Vancouver the clock shows 19:00 and the sun is still up.
        let expected = if name == "Vancouver" {
            month(183, 2, 19)
        } else {
            month(183, 3, 1)
        };
        assert_eq!(badi.date(), expected, "{name}");
    }
}

fn tokyo_place() -> Location {
    Location::new(
        Coordinates::new(35.6895, 139.6917).unwrap(),
        jiff::tz::get!("Asia/Tokyo"),
    )
}

/// `moment`, written on any clock, gives `expected` at Littleton: the same
/// moment, on Littleton's clock, with Littleton's Badí‘ date.
fn same_at_littleton(moment: Timestamp, expected: &BadiMoment) {
    let badi = BadiMoment::at(moment, &littleton()).unwrap();
    assert_eq!(
        badi.zoned().timestamp(),
        expected.zoned().timestamp(),
        "{moment:?}"
    );
    assert_eq!(
        badi.zoned().time_zone(),
        &jiff::tz::get!("America/Denver"),
        "{moment:?}"
    );
    assert_eq!(badi.date(), expected.date(), "{moment:?}");
    assert_eq!(badi.location(), littleton(), "{moment:?}");
}

// "Location and time zone": the location's clock wins. 18:00 on 19 March 2024 in
// Littleton is 09:00 on 20 March in Asia/Tokyo, the next calendar day there, and
// 05:30 on 20 March at UTC+05:30. Written on any of these clocks, it is
// 18:00 in Littleton, before sunset, on 19 Mulk 180.
#[test]
fn moment_from_another_time_zone() {
    let here = denver(2024, 3, 19, 18, 0, 0);
    let expected = BadiMoment::at(here, &littleton()).unwrap();
    assert_eq!(expected.date(), month(180, 19, 19));

    let tokyo = here.with_timezone(&jiff::tz::get!("Asia/Tokyo"));
    assert_eq!(
        tokyo,
        jiff::tz::get!("Asia/Tokyo")
            .at_ymd_hms(2024, 3, 20, 9, 0, 0)
            .unwrap()
    );
    same_at_littleton(tokyo, &expected);

    let utc = here.with_timezone(&jiff::tz::TimeZone::UTC);
    same_at_littleton(utc, &expected);

    let india =
        jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(5 * 3600 + 30 * 60).unwrap());
    let fixed = here.with_timezone(&india);
    assert_eq!(fixed, india.at_ymd_hms(2024, 3, 20, 5, 30, 0).unwrap());
    same_at_littleton(fixed, &expected);
}

// The same moment at Asia/Tokyo gives Asia/Tokyo's date: 09:00 on 20 March 2024 is
// after Asia/Tokyo's sunset of 19 March, on Naw-Rúz 181. The moment's own clock
// never picks the location.
#[test]
fn place_not_clock_picks_the_date() {
    let moment = denver(2024, 3, 19, 18, 0, 0);
    let at_tokyo = BadiMoment::at(moment, &tokyo_place()).unwrap();
    assert_eq!(at_tokyo.date(), month(181, 1, 1));
    assert_eq!(at_tokyo.zoned().time_zone(), &jiff::tz::get!("Asia/Tokyo"));
    let tokyo_clock = moment.with_timezone(&jiff::tz::get!("Asia/Tokyo"));
    let at_littleton = BadiMoment::at(tokyo_clock, &littleton()).unwrap();
    assert_eq!(at_littleton.date(), month(180, 19, 19));
}

// Littleton's sunset, written on Asia/Tokyo's and UTC's clocks: a second before
// is still the day before; at sunset the new date begins.
#[test]
fn sunset_from_another_time_zone() {
    let start = month(183, 3, 1).start(&littleton()).unwrap();
    let second = SignedDuration::from_secs(1);
    let tokyo = start
        .zoned()
        .timestamp()
        .with_timezone(&jiff::tz::get!("Asia/Tokyo"));
    same_at_littleton(tokyo, &start);
    let before = BadiMoment::at(tokyo - second, &littleton()).unwrap();
    assert_eq!(before.date(), month(183, 2, 19));
    let utc = start
        .zoned()
        .timestamp()
        .with_timezone(&jiff::tz::TimeZone::UTC);
    same_at_littleton(utc, &start);
    let before = BadiMoment::at(utc - second, &littleton()).unwrap();
    assert_eq!(before.date(), month(183, 2, 19));
}

// The time after the sunset that began the date, as the Báb dates His
// Declaration "when two hours and eleven minutes had passed on the eve"
// (Persian Bayán 2:7; "two hours and eleven minutes after sunset" in
// The Dawn-Breakers). Known answers: zero at sunset, 2 h 11 min at
// 2 h 11 min after it, and 10 hours at 10 hours after it. It is elapsed
// time, not the clock's difference: on the date that ends 1 November 2026
// in Littleton the clocks go back an hour at 2:00, so 10 hours after
// sunset the clock shows only 9 hours later.
#[test]
fn after_sunset() {
    let declaration = SignedDuration::from_hours(2) + SignedDuration::from_mins(11);
    let ten_hours = SignedDuration::from_hours(10);
    let clock_change = BadiDate::try_from(Date::from_ymd_opt(2026, 11, 1).unwrap()).unwrap();
    let mut cases = vec![
        (Location::TEHRAN, month(183, 4, 8)),
        (littleton(), clock_change),
    ];
    cases.extend(
        cities()
            .into_iter()
            .map(|(_, place)| (place, month(183, 1, 1))),
    );
    for (location, date) in cases {
        let start = date.start(&location).unwrap().zoned().timestamp();
        let at = |moment| BadiMoment::at(moment, &location).unwrap().after_sunset();
        assert_eq!(at(start), SignedDuration::ZERO, "{date}");
        assert_eq!(at(start + declaration), declaration, "{date}");
        assert_eq!(at(start + ten_hours), ten_hours, "{date}");
    }
    let start = clock_change
        .start(&littleton())
        .unwrap()
        .zoned()
        .timestamp();
    let later = start + ten_hours;
    assert_eq!(
        later
            .to_zoned_datetime(jiff::tz::get!("America/Denver"))
            .datetime()
            .duration_since(
                start
                    .to_zoned_datetime(jiff::tz::get!("America/Denver"))
                    .datetime(),
            ),
        SignedDuration::from_hours(9)
    );
}

// The length of the date, from the sunset that begins it to the one that
// ends it. Known answers where the day begins at 18:00 on the clock
// ("Clock times in the far north and south" in docs/design.md): 24 hours
// in Tromsø, 23 when Norway's clocks go forward (29 March 2026) and 25
// when they go back (25 October 2026); 48 for the date that held
// America/Anchorage's repeated day in 1867 ("whole_day_clock_changes.rs"). Where the sun sets,
// within a few minutes of 24 hours, and longer than any moment's
// `after_sunset`.
#[test]
fn day_duration() {
    let tromso = Location::new(
        Coordinates::new(69.6492, 18.9553).unwrap(),
        jiff::tz::get!("Europe/Oslo"),
    );
    let anchorage = Location::new(
        Coordinates::new(61.2181, -149.9003).unwrap(),
        jiff::tz::get!("America/Anchorage"),
    );
    let ends_on = |y, m, d| BadiDate::try_from(Date::from_ymd_opt(y, m, d).unwrap()).unwrap();
    let cases = [
        (tromso.clone(), ends_on(2026, 6, 21), 24),
        (tromso.clone(), ends_on(2026, 3, 29), 23),
        (tromso, ends_on(2026, 10, 25), 25),
        (anchorage, ends_on(1867, 10, 19), 48),
    ];
    for (location, date, hours) in cases {
        let start = date.start(&location).unwrap().zoned().timestamp();
        for into in [
            SignedDuration::ZERO,
            SignedDuration::from_hours(1),
            SignedDuration::from_hours(20),
        ] {
            let moment = BadiMoment::at(start + into, &location).unwrap();
            assert_eq!(
                moment.day_duration(),
                SignedDuration::from_hours(hours),
                "{date} {into}"
            );
        }
    }
    for (city, place) in cities() {
        for date in [month(183, 1, 1), month(183, 11, 1), month(183, 16, 1)] {
            let start = date.start(&place).unwrap().zoned().timestamp();
            let moment = BadiMoment::at(start + SignedDuration::from_hours(5), &place).unwrap();
            let length = moment.day_duration();
            assert!(
                (length - SignedDuration::from_hours(24)).abs() < SignedDuration::from_mins(5),
                "{city} {date}: {length}"
            );
            assert!(moment.after_sunset() < length, "{city} {date}");
        }
    }
}

// Finland keeps clock times, and the Sun in the Fast. On a clock far from
// the Sun's time, the real sunset that begins the Fast comes before the
// clock's 06:00 or 12:00 of that day: the sunrise and noon kept then are
// already on 1 ‘Alá’ 182. Every sunrise and noon is on the Badí‘ date in
// progress at that moment.
#[test]
fn sunrise_and_noon_are_on_the_date_in_progress() {
    let kiritimati = location(65.0, 26.0, jiff::tz::get!("Pacific/Kiritimati"));
    let los_angeles = location(65.0, 26.0, jiff::tz::get!("America/Los_Angeles"));
    let last_of_ayyamiha = BadiDate::new(182, BadiMonth::AyyamIHa, 5).unwrap();
    let ala_1 = BadiDate::new(182, BadiMonth::Ala, 1).unwrap();
    for moment in [
        last_of_ayyamiha.sunrise(&kiritimati).unwrap(),
        last_of_ayyamiha.solar_noon(&kiritimati).unwrap(),
        last_of_ayyamiha.solar_noon(&los_angeles).unwrap(),
    ] {
        assert_eq!(moment.date(), ala_1, "{}", moment.zoned());
    }
    for place in [kiritimati, los_angeles, littleton(), Location::TEHRAN] {
        for day in last_of_ayyamiha.iter_days().take(30) {
            for found in [
                day.sunrise(&place).unwrap(),
                day.solar_noon(&place).unwrap(),
            ] {
                let there = BadiMoment::at(found.zoned().timestamp(), &place).unwrap();
                assert_eq!(found.date(), there.date(), "{}", found.zoned());
                assert_eq!(found.start(), there.start(), "{}", found.zoned());
                assert_eq!(
                    found.day_duration(),
                    there.day_duration(),
                    "{}",
                    found.zoned()
                );
            }
        }
    }
}

// The current moment at a location, on its clock, within its Badí’ date.
// Both `BadiMoment::now` and `Location::now` are the same.
#[test]
fn now_at_a_place() {
    for (name, place) in world() {
        let before = jiff::Timestamp::now();
        let now = BadiMoment::now(&place);
        let after = jiff::Timestamp::now();
        assert!(before <= now.zoned().timestamp() && now.zoned().timestamp() <= after);
        assert_eq!(now.zoned().time_zone(), place.time_zone(), "{name}");
        assert_eq!(now.location(), place, "{name}");
        assert!(now.start() <= now && now < now.end().unwrap(), "{name}");

        let also = place.now();
        assert_eq!(also.location(), place, "{name}");
        assert_eq!(also.date(), now.date(), "{name}");
    }
}

// A date time's start and end are its date's, every 10 minutes for three
// days: around sunsets in Nairobi and São Paulo, and across the Friday Samoa
// skipped (30 December 2011, "whole_day_clock_changes.rs").
#[test]
fn start_and_end_are_the_dates() {
    let apia = Location::new(
        Coordinates::new(-13.8333, -171.7667).unwrap(),
        jiff::tz::get!("Pacific/Apia"),
    );
    let nairobi = location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"));
    let sao_paulo = location(-23.5505, -46.6333, jiff::tz::get!("America/Sao_Paulo"));
    let naw_ruz_eve = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2024, 3, 19, 0, 0, 0)
        .unwrap();
    let firsts = [
        (nairobi, naw_ruz_eve),
        (sao_paulo, naw_ruz_eve),
        (
            apia,
            jiff::tz::get!("Pacific/Apia")
                .at_ymd_hms(2011, 12, 28, 0, 0, 0)
                .unwrap(),
        ),
    ];
    for (location, first) in firsts {
        for step in 0..3 * 144 {
            let moment = first + SignedDuration::from_mins(10 * step);
            let badi = BadiMoment::at(moment, &location).unwrap();
            let start = badi.date().start(&location).unwrap();
            let end = badi.date().end(&location).unwrap();
            assert_eq!(badi.start(), start, "{moment}");
            assert_eq!(badi.start().date(), start.date(), "{moment}");
            assert_eq!(badi.end().unwrap(), end, "{moment}");
            assert_eq!(badi.end().unwrap().date(), end.date(), "{moment}");
            assert_eq!(start.end().unwrap(), end, "{moment}");
            assert_eq!(end.start(), end, "{moment}");
            assert!(start <= badi && badi < end, "{moment}");
        }
    }
}

// "Equality and order": by the moment. The same moment at two locations is
// equal, even when their Badí‘ dates differ: noon in Littleton is 21:30 in
// Ṭihrán, after its sunset.
#[test]
fn equal_and_ordered_by_moment() {
    let utc = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 4, 28, 18, 0, 0)
        .unwrap();
    let here = BadiMoment::at(utc, &littleton()).unwrap();
    let tehran = BadiMoment::at(utc, &Location::TEHRAN).unwrap();
    assert_eq!(here, tehran);
    assert_ne!(here.date(), tehran.date());
    let later = here.checked_add(SignedDuration::from_mins(1)).unwrap();
    assert!(here < later);
    assert!(tehran < later);
}

#[test]
fn is_approximate_asks_the_location() {
    let utc = jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 4, 28, 2, 0, 0)
        .unwrap();
    for (name, place) in world() {
        let known = BadiMoment::at(utc, &place).unwrap();
        let rough = BadiMoment::at(utc, &place.approximate()).unwrap();
        assert!(!known.is_approximate(), "{name}");
        assert!(rough.is_approximate(), "{name}");
    }
}

// "Arithmetic": exact elapsed time; the date is worked out again. In April
// sunsets get later each day in the north, so 24 hours after a sunset is
// still the same Badí‘ date; in the south they get earlier, so it is the
// next. 25 hours after is the next in both.
#[test]
fn add_time() {
    for (city, place) in cities() {
        let north = match city {
            "London" | "Berlin" | "Vancouver" | "Tokyo" | "Mumbai" | "Mexico City" => true,
            "Johannesburg" | "São Paulo" | "Auckland" => false,
            // Near the equator the sunset hardly moves.
            _ => continue,
        };
        let start = month(183, 3, 1).start(&place).unwrap();
        let day = start.checked_add(SignedDuration::from_hours(24)).unwrap();
        let expected = month(183, 3, if north { 1 } else { 2 });
        assert_eq!(day.date(), expected, "{city}");
        let day_later = start.checked_add(SignedDuration::from_hours(25)).unwrap();
        assert_eq!(day_later.date(), month(183, 3, 2), "{city}");
        let back = day_later
            .checked_sub(SignedDuration::from_hours(25))
            .unwrap();
        assert_eq!(back, start, "{city}");
        assert_eq!(back.date(), month(183, 3, 1), "{city}");
    }
}

// "Supported range": before the first Badí‘ day and after the last, an
// error.
#[test]
fn outside_the_range_is_err() {
    let far = jiff::tz::TimeZone::UTC
        .at_ymd_hms(7000, 1, 1, 0, 0, 0)
        .unwrap();
    for (name, place) in world() {
        let first = month(1, 1, 1).start(&place).unwrap();
        let before = first.checked_sub(SignedDuration::from_secs(1));
        let after = month(1155, 19, 19).end(&place);
        for result in [before, after, BadiMoment::at(far, &place)] {
            assert!(
                matches!(result, Err(BadiDateError::DateNotSupported)),
                "{name}: {result:?}"
            );
        }
    }
}

// "Errors": deserializing checks a value the same way as creating it. In
// 1 BE most clocks kept local mean time, with seconds in the offset.
#[test]
fn serde_round_trip() {
    for (name, place) in world() {
        for date in [month(1, 4, 8), month(183, 3, 1), month(1155, 19, 1)] {
            let start = date.start(&place).unwrap();
            let json = serde_json::to_string(&start).unwrap();
            let back: BadiMoment = serde_json::from_str(&json).unwrap();
            assert_eq!(back, start, "{name} {date}");
            assert_eq!(back.date(), start.date(), "{name} {date}");
            assert_eq!(back.location(), place, "{name} {date}");
        }
    }
}

// A nested Location uses the same whole-hour fixed-offset representation.
#[test]
fn serde_round_trip_fixed_offset() {
    let location = Location::new(
        littleton().coordinates(),
        jiff::tz::TimeZone::fixed(jiff::tz::offset(5)),
    );
    let start = month(183, 3, 1).start(&location).unwrap();
    let json = serde_json::to_string(&start).unwrap();
    let back: BadiMoment = serde_json::from_str(&json).unwrap();
    assert_eq!(back, start);
    assert_eq!(back.date(), start.date());
    assert_eq!(back.location(), location);
    assert_eq!(
        back.location().time_zone().to_fixed_offset().unwrap(),
        jiff::tz::offset(5)
    );
}
