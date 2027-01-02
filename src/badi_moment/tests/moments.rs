use std::assert_matches;

use jiff::{SignedDuration, Timestamp, ZonedDateTime, civil::Date};

use crate::{
    BadiDate, BadiDateLike, BadiMoment, BadiMonth, Error, Location,
    test_support::{cities, date_numbered as month, ending, gregorian, location, moment, world},
};

/// On UTC−6 all year.
fn mexico_city() -> Location {
    location(19.4326, -99.1332, jiff::tz::get!("America/Mexico_City"))
}

fn new_york() -> Location {
    location(40.7128, -74.0060, jiff::tz::get!("America/New_York"))
}

fn tromso() -> Location {
    location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"))
}

// The Badí‘ date in progress in cities around the world: the one that ends
// on a Gregorian day is in progress at 23:00 the evening before, just after
// midnight, and at noon. Minutes around sunset itself, in 68 cities:
// `the_date_changes_at_the_published_sunset`.
#[test]
fn date_in_progress() {
    let ayyamiha = |day| BadiDate::new(181, BadiMonth::AyyamIHa, day).unwrap();
    let days = [
        ("2024-03-19", month(180, 19, 19)),
        ("2024-03-20", month(181, 1, 1)),
        ("2024-03-21", month(181, 1, 2)),
        ("2024-04-07", month(181, 1, 19)),
        ("2024-04-08", month(181, 2, 1)),
        ("2024-06-04", month(181, 5, 1)),
        ("2024-09-06", month(181, 9, 19)),
        ("2024-09-07", month(181, 10, 1)),
        ("2024-12-29", month(181, 15, 19)),
        ("2024-12-30", month(181, 16, 1)),
        ("2025-02-24", month(181, 18, 19)),
        ("2025-02-25", ayyamiha(1)),
        ("2025-02-28", ayyamiha(4)),
        ("2025-03-01", month(181, 19, 1)),
        ("2025-04-08", month(182, 2, 1)),
    ];
    for (city, place) in cities() {
        for (day, expected) in days {
            let start = expected.start(&place);
            let end = expected.end(&place).unwrap();
            let clock = |day: Date, hour, minute| {
                let shown = day.at(hour, minute, 0, 0);
                place.time_zone().to_timestamp(shown).unwrap()
            };
            let day = gregorian(day);
            for moment in [
                clock(day.yesterday().unwrap(), 23, 0),
                clock(day, 0, 15),
                clock(day, 12, 0),
            ] {
                let badi = BadiMoment::at(moment, &place).unwrap();
                assert_eq!(badi.badi_date(), expected, "{city} {moment}");
                assert_eq!(badi.zoned_date_time().timestamp(), moment);
                assert!(start <= badi && badi < end, "{city} {moment}");
            }
        }
    }
}

// The date changes at sunset: a second before is the day before.
#[test]
fn date_changes_at_sunset() {
    for (name, place) in world() {
        let start = month(183, 3, 1).start(&place);
        let before = start.checked_sub(SignedDuration::from_secs(1)).unwrap();
        assert_eq!(before.badi_date(), month(183, 2, 19), "{name}");
        assert_eq!(start.badi_date(), month(183, 3, 1), "{name}");
    }
}

// In Norway the day begins at 18:00 on the location's clock.
#[test]
fn far_north_begins_at_18_00() {
    let start = ending("2026-06-21").start(&tromso());
    assert_eq!(
        start.zoned_date_time().timestamp(),
        moment("2026-06-20T18:00:00+02:00")
    );
}

// A moment on any clock is put on the location's clock.
#[test]
fn moment_on_the_places_clock() {
    let utc = moment("2026-04-28T02:00:00Z");
    for (name, place) in world() {
        let badi = BadiMoment::at(utc, &place).unwrap();
        assert_eq!(
            badi.zoned_date_time().time_zone(),
            place.time_zone(),
            "{name}"
        );
        assert_eq!(badi.zoned_date_time().timestamp(), utc, "{name}");
        assert_eq!(Timestamp::from(badi.clone()), utc, "{name}");
        assert_eq!(badi.location(), &place, "{name}");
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
        assert_eq!(badi.badi_date(), expected, "{name}");
    }
}

/// `moment`, written on any clock, gives `expected` in Mexico City: the same
/// moment, on Mexico City's clock, with Mexico City's Badí‘ date.
fn same_in_mexico_city(moment: &ZonedDateTime, expected: &BadiMoment) {
    let badi = BadiMoment::at(moment, &mexico_city()).unwrap();
    assert_eq!(
        badi.zoned_date_time().timestamp(),
        expected.zoned_date_time().timestamp(),
        "{moment:?}"
    );
    assert_eq!(
        badi.zoned_date_time().time_zone(),
        mexico_city().time_zone(),
        "{moment:?}"
    );
    assert_eq!(badi.badi_date(), expected.badi_date(), "{moment:?}");
    assert_eq!(badi.location(), &mexico_city(), "{moment:?}");
}

// The location's clock wins. 18:00 on 19 March 2024 in Mexico City is 09:00
// on 20 March in Tokyo, the next calendar day there, and 05:30 on 20 March at
// UTC+05:30. Written on any of these clocks, it is 18:00 in Mexico City,
// before sunset, on 19 ‘Alá’ 180.
#[test]
fn moment_from_another_time_zone() {
    let here = moment("2024-03-19T18:00:00-06:00");
    let expected = BadiMoment::at(here, &mexico_city()).unwrap();
    assert_eq!(expected.badi_date(), month(180, 19, 19));

    let india =
        jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(5 * 3600 + 30 * 60).unwrap());
    for (clock, shows) in [
        (jiff::tz::get!("Asia/Tokyo"), "2024-03-20T09:00:00"),
        (jiff::tz::TimeZone::UTC, "2024-03-20T00:00:00"),
        (india, "2024-03-20T05:30:00"),
    ] {
        let there = here.to_zoned_datetime(clock);
        assert_eq!(there.datetime().to_string(), shows);
        same_in_mexico_city(&there, &expected);
    }
}

// The same moment in Tokyo gives Tokyo's date: 09:00 on 20 March 2024 is
// after Tokyo's sunset of 19 March, on Naw-Rúz 181. The moment's own clock
// never picks the location.
#[test]
fn place_not_clock_picks_the_date() {
    let moment = moment("2024-03-19T18:00:00-06:00");
    let tokyo = location(35.6895, 139.6917, jiff::tz::get!("Asia/Tokyo"));
    let in_tokyo = BadiMoment::at(moment, &tokyo).unwrap();
    assert_eq!(in_tokyo.badi_date(), month(181, 1, 1));
    assert_eq!(in_tokyo.zoned_date_time().time_zone(), tokyo.time_zone());
    let tokyo_clock = moment.to_zoned_datetime(jiff::tz::get!("Asia/Tokyo"));
    let in_mexico_city = BadiMoment::at(tokyo_clock, &mexico_city()).unwrap();
    assert_eq!(in_mexico_city.badi_date(), month(180, 19, 19));
}

// Mexico City's sunset, written on Tokyo's and UTC's clocks: a second before
// is still the day before; at sunset the new date begins.
#[test]
fn sunset_from_another_time_zone() {
    let start = month(183, 3, 1).start(&mexico_city());
    let second = SignedDuration::from_secs(1);
    for clock in [jiff::tz::get!("Asia/Tokyo"), jiff::tz::TimeZone::UTC] {
        let sunset = start.zoned_date_time().with_time_zone(clock);
        same_in_mexico_city(&sunset, &start);
        let before = BadiMoment::at(&sunset - second, &mexico_city()).unwrap();
        assert_eq!(before.badi_date(), month(183, 2, 19));
    }
}

// The time after the sunset that began the date, as the Báb dates His
// Declaration "when two hours and eleven minutes had passed on the eve"
// (Persian Bayán 2:7; "two hours and eleven minutes after sunset" in
// The Dawn-Breakers). Known answers: zero at sunset, 2 h 11 min at
// 2 h 11 min after it, and 10 hours at 10 hours after it. It is elapsed
// time, not the clock's difference: on the date that ends 1 November 2026
// in New York the clocks go back an hour at 2:00, so 10 hours after sunset
// the clock shows only 9 hours later.
#[test]
fn after_sunset() {
    let declaration = SignedDuration::from_hours(2) + SignedDuration::from_mins(11);
    let ten_hours = SignedDuration::from_hours(10);
    let clock_change = ending("2026-11-01");
    let mut cases = vec![
        (Location::TEHRAN, month(183, 4, 8)),
        (new_york(), clock_change),
    ];
    cases.extend(
        cities()
            .into_iter()
            .map(|(_, place)| (place, month(183, 1, 1))),
    );
    for (location, date) in cases {
        let start = date.start(&location).zoned_date_time().timestamp();
        let at = |moment| BadiMoment::at(moment, &location).unwrap().after_sunset();
        assert_eq!(at(start), SignedDuration::ZERO, "{date}");
        assert_eq!(at(start + declaration), declaration, "{date}");
        assert_eq!(at(start + ten_hours), ten_hours, "{date}");
    }
    let start = clock_change.start(&new_york());
    let later = start.zoned_date_time() + ten_hours;
    assert_eq!(
        later
            .datetime()
            .duration_since(start.zoned_date_time().datetime()),
        SignedDuration::from_hours(9)
    );
}

// The length of the date, from the sunset that begins it to the one that
// ends it. Known answers where the day begins at 18:00 on the clock: 24 hours
// in Tromsø, 23 when Norway's clocks go forward (29 March 2026) and 25 when
// they go back (25 October 2026); 48 for the date that held Anchorage's
// repeated day in 1867 (`whole_day_clock_changes.rs`). Where the sun sets,
// within a few minutes of 24 hours, and longer than any moment's
// `after_sunset`.
#[test]
fn day_duration() {
    let anchorage = location(61.2181, -149.9003, jiff::tz::get!("America/Anchorage"));
    let cases = [
        (tromso(), "2026-06-21", 24),
        (tromso(), "2026-03-29", 23),
        (tromso(), "2026-10-25", 25),
        (anchorage, "1867-10-19", 48),
    ];
    for (location, day, hours) in cases {
        let date = ending(day);
        let start = date.start(&location).zoned_date_time().timestamp();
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
            let start = date.start(&place).zoned_date_time().timestamp();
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

// Finland keeps clock times, and the Sun in the Fast. There as elsewhere,
// every sunrise, noon and midnight, the Sun's too, is on the Badí‘ date it is
// asked of, which is the one in progress at that moment.
#[test]
fn sunrise_and_noon_are_on_the_date_in_progress() {
    let oulu = location(65.0121, 25.4651, jiff::tz::get!("Europe/Helsinki"));
    let auckland = location(-36.8485, 174.7633, jiff::tz::get!("Pacific/Auckland"));
    let last_of_ayyamiha = BadiDate::new(182, BadiMonth::AyyamIHa, 5).unwrap();
    for place in [oulu, auckland, new_york(), Location::TEHRAN] {
        for day in last_of_ayyamiha.iter_days().take(30) {
            for found in [
                day.sunrise(&place),
                day.standard_midnight(&place),
                day.standard_noon(&place),
                day.solar_midnight(&place),
                day.solar_noon(&place),
            ] {
                assert_eq!(found.badi_date(), day, "{}", found.zoned_date_time());
                let there = BadiMoment::at(found.zoned_date_time().timestamp(), &place).unwrap();
                assert_eq!(
                    found.badi_date(),
                    there.badi_date(),
                    "{}",
                    found.zoned_date_time()
                );
                assert_eq!(found.start(), there.start(), "{}", found.zoned_date_time());
                assert_eq!(
                    found.day_duration(),
                    there.day_duration(),
                    "{}",
                    found.zoned_date_time()
                );
            }
        }
    }
}

// The current moment at a location, on its clock, within its Badí‘ date.
// Both `BadiMoment::now` and `Location::now` are the same.
#[test]
fn now_at_a_place() {
    for (name, place) in world() {
        let before = jiff::Timestamp::now();
        let now = BadiMoment::now(&place);
        let after = jiff::Timestamp::now();
        assert!(
            before <= now.zoned_date_time().timestamp()
                && now.zoned_date_time().timestamp() <= after
        );
        assert_eq!(
            now.zoned_date_time().time_zone(),
            place.time_zone(),
            "{name}"
        );
        assert_eq!(now.location(), &place, "{name}");
        assert!(now.start() <= now && now < now.end().unwrap(), "{name}");

        let also = place.now();
        assert_eq!(also.location(), &place, "{name}");
        assert_eq!(also.badi_date(), now.badi_date(), "{name}");
    }
}

// A moment's start and end are its date's, every 10 minutes for three days:
// around sunsets in Nairobi and São Paulo, and across the Friday Samoa
// skipped (30 December 2011, `whole_day_clock_changes.rs`).
#[test]
fn start_and_end_are_the_dates() {
    let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
    let nairobi = location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"));
    let sao_paulo = location(-23.5505, -46.6333, jiff::tz::get!("America/Sao_Paulo"));
    for (location, first) in [
        (nairobi, "2024-03-19T00:00:00Z"),
        (sao_paulo, "2024-03-19T00:00:00Z"),
        (apia, "2011-12-28T00:00:00-10:00"),
    ] {
        let first = moment(first);
        for step in 0..3 * 144 {
            let moment = first + SignedDuration::from_mins(10 * step);
            let badi = BadiMoment::at(moment, &location).unwrap();
            let start = badi.badi_date().start(&location);
            let end = badi.badi_date().end(&location).unwrap();
            assert_eq!(badi.start(), start, "{moment}");
            assert_eq!(badi.start().badi_date(), start.badi_date(), "{moment}");
            assert_eq!(badi.end().unwrap(), end, "{moment}");
            assert_eq!(badi.end().unwrap().badi_date(), end.badi_date(), "{moment}");
            assert_eq!(start.end().unwrap(), end, "{moment}");
            assert_eq!(end.start(), end, "{moment}");
            assert!(start <= badi && badi < end, "{moment}");
        }
    }
}

#[test]
fn is_approximate_asks_the_location() {
    let utc = moment("2026-04-28T02:00:00Z");
    for (name, place) in world() {
        let known = BadiMoment::at(utc, &place).unwrap();
        let rough = BadiMoment::at(utc, &place.approximate()).unwrap();
        assert!(!known.is_approximate(), "{name}");
        assert!(rough.is_approximate(), "{name}");
    }
}

// Exact elapsed time; the date is worked out again. In April sunsets get
// later each day in the north, so 24 hours after a sunset is still the same
// Badí‘ date; in the south they get earlier, so it is the next. 25 hours
// after is the next in both.
#[test]
fn add_time() {
    for (city, place) in cities() {
        let north = match city {
            "London" | "Berlin" | "Vancouver" | "Tokyo" | "Mumbai" | "Mexico City" => true,
            "Johannesburg" | "São Paulo" | "Auckland" => false,
            // Near the equator the sunset hardly moves.
            _ => continue,
        };
        let start = month(183, 3, 1).start(&place);
        let day = start.checked_add(SignedDuration::from_hours(24)).unwrap();
        let expected = month(183, 3, if north { 1 } else { 2 });
        assert_eq!(day.badi_date(), expected, "{city}");
        let day_later = start.checked_add(SignedDuration::from_hours(25)).unwrap();
        assert_eq!(day_later.badi_date(), month(183, 3, 2), "{city}");
        let back = day_later
            .checked_sub(SignedDuration::from_hours(25))
            .unwrap();
        assert_eq!(back, start, "{city}");
        assert_eq!(back.badi_date(), month(183, 3, 1), "{city}");
    }
}

// Before the first Badí‘ day and after the last, an error.
#[test]
fn outside_the_range_is_err() {
    let far = moment("7000-01-01T00:00:00Z");
    for (name, place) in world() {
        let first = month(1, 1, 1).start(&place);
        let before = first.checked_sub(SignedDuration::from_secs(1));
        let after = month(1155, 19, 19).end(&place);
        for result in [before, after, BadiMoment::at(far, &place)] {
            assert_matches!(result, Err(Error::DateNotSupported), "{name}: {result:?}");
        }
    }
}

// A moment displays its Badí‘ date and local time, offset and zone. It does
// not include the location's coordinates.
#[test]
fn display() {
    let nairobi = location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"));
    let moment = BadiMoment::at(moment("2027-03-21T12:00:00Z"), &nairobi).unwrap();
    assert_eq!(
        moment.to_string(),
        "184-01-01T15:00:00+03:00[Africa/Nairobi]"
    );

    let offset = jiff::tz::Offset::from_seconds(-23_796).unwrap();
    let fixed = Location::new(
        mexico_city().coordinates(),
        jiff::tz::TimeZone::fixed(offset),
    );
    let moment = BadiMoment::at(
        crate::test_support::moment("2027-03-21T12:34:56.123456789Z"),
        &fixed,
    )
    .unwrap();
    assert_eq!(
        moment.to_string(),
        "184-01-01T05:58:20.123456789-06:36:36[-06:36:36]"
    );
}

// Saved as JSON and read back, a moment is the same. In 1 BE most clocks
// kept local mean time, with seconds in the offset.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trip() {
    for (name, place) in world() {
        for date in [month(1, 4, 8), month(183, 3, 1), month(1155, 19, 1)] {
            let start = date.start(&place);
            let json = serde_json::to_string(&start).unwrap();
            let back: BadiMoment = serde_json::from_str(&json).unwrap();
            assert_eq!(back, start, "{name} {date}");
            assert_eq!(back.badi_date(), start.badi_date(), "{name} {date}");
            assert_eq!(back.location(), &place, "{name} {date}");
        }
    }
}

// A clock with a fixed offset is saved with the offset as its time zone:
// Mexico City's today, and its local mean time before 1922 (IANA,
// `northamerica`), which has seconds.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trip_fixed_offset() {
    for (seconds, zone) in [(-21_600, "[-06:00]"), (-23_796, "[-06:36:36]")] {
        let offset = jiff::tz::Offset::from_seconds(seconds).unwrap();
        let location = Location::new(
            mexico_city().coordinates(),
            jiff::tz::TimeZone::fixed(offset),
        );
        let start = month(183, 3, 1).start(&location);
        let json = serde_json::to_string(&start).unwrap();
        assert!(json.contains(zone), "{json}");
        let back: BadiMoment = serde_json::from_str(&json).unwrap();
        assert_eq!(back, start);
        assert_eq!(back.badi_date(), start.badi_date());
        assert_eq!(back.location(), &location);
        assert_eq!(
            back.location().time_zone().to_fixed_offset().unwrap(),
            offset
        );
    }
}

// Formats without field names, such as Postcard, read the fields in order.
// JSON reads a list the same way.
#[cfg(feature = "serde")]
#[test]
fn fields_are_read_in_order() {
    let mexico_city = mexico_city();
    let place: Location =
        serde_json::from_str(r#"[19.4326,-99.1332,"America/Mexico_City",false]"#).unwrap();
    assert_eq!(place, mexico_city);
    let read: BadiMoment = serde_json::from_str(
        "[\"183-01-01\",\"2026-03-21T12:00:00-06:00[America/Mexico_City]\",[19.4326,-99.1332,\"America/Mexico_City\",true]]",
    )
    .unwrap();
    assert_eq!(read.badi_date(), month(183, 1, 1));
    assert_eq!(read.location(), &mexico_city.approximate());
}
