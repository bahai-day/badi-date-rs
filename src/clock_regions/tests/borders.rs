use crate::test_support::{
    DateTestExt as _, LocalMomentsTestExt as _, TimeTestExt as _, TimeZoneTestExt as _,
    TimestampTestExt as _,
};
use jiff::{
    Timestamp,
    civil::{Date, Time},
};
// Places near the edges of the clock regions: border towns, lighthouses
// and islands, the 60th parallel, and both sides of the 180th meridian
// ("When a day begins" and "Clock times in the far north and south" in
// docs/design.md). Each place's rule follows from the official borders
// (sources in tools/clock-regions/README.md).
//
// What each rule means on the clock, three evenings in 2026: 10 March
// (‘Alá 182; daylight saving not yet in Europe), 21 June (summer) and
// 21 December (winter).
// - Sunset: a real sunset, sunrise and noon, never on the hour.
// - Clock (beyond 60° where no rule is known): 18:00, sunrise 06:00, noon
//   12:00.
// - Iceland: 18:00, sunrise 06:00, noon 13:00.
// - Norway, all of it, Svalbard and Jan Mayen included: 18:00, sunrise
//   06:00, noon 12:00 standard time, so 13:00 during summer time.
// - Canada: 18:00, sunrise 06:30, noon 12:00.
// - Finland: 18:00 standard time, so 19:00 during daylight saving; sunrise
//   06:00 or 07:00; noon 12:00 or 13:00; in ‘Alá the real sunset,
//   sunrise and noon.
// - Alaska, all of it: 18:00, sunrise 06:00, noon 12:00 standard time, so
//   19:00, 07:00 and 13:00 during daylight saving.

use crate::BadiDate;

use crate::test_support::location;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    Sunset,
    Clock,
    Norway,
    Canada,
    Finland,
    Alaska,
    Iceland,
}

use Rule::*;

/// Name, latitude, longitude, clock, and the rule.
const PLACES: &[(&str, f64, f64, jiff::tz::TimeZone, Rule)] = &[
    // Norway: its lighthouses and islands, south of 60° too, Svalbard and
    // Jan Mayen.
    (
        "Lindesnes lighthouse",
        57.9826,
        7.0477,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Færder lighthouse",
        59.027,
        10.5258,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Oslo",
        59.9139,
        10.7522,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Utsira",
        59.3083,
        4.8806,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Halden",
        59.1229,
        11.3875,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Tromsø",
        69.6492,
        18.9553,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Kirkenes",
        69.7271,
        30.045,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Vardø",
        70.3705,
        31.1107,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Grense Jakobselv",
        69.7883,
        30.8,
        jiff::tz::get!("Europe/Oslo"),
        Norway,
    ),
    (
        "Longyearbyen",
        78.2232,
        15.6267,
        jiff::tz::get!("Arctic/Longyearbyen"),
        Norway,
    ),
    (
        "Jan Mayen",
        70.98,
        -8.5,
        jiff::tz::get!("Arctic/Longyearbyen"),
        Norway,
    ),
    // Sweden: Norrland only; Europe/Stockholm and the south at sunset.
    (
        "Stockholm",
        59.3293,
        18.0686,
        jiff::tz::get!("Europe/Stockholm"),
        Sunset,
    ),
    (
        "Uppsala",
        59.8586,
        17.6389,
        jiff::tz::get!("Europe/Stockholm"),
        Sunset,
    ),
    (
        "Gävle",
        60.6749,
        17.1413,
        jiff::tz::get!("Europe/Stockholm"),
        Clock,
    ),
    (
        "Sundsvall",
        62.3908,
        17.3069,
        jiff::tz::get!("Europe/Stockholm"),
        Clock,
    ),
    (
        "Umeå",
        63.8258,
        20.2630,
        jiff::tz::get!("Europe/Stockholm"),
        Clock,
    ),
    (
        "Haparanda",
        65.8355,
        24.1368,
        jiff::tz::get!("Europe/Stockholm"),
        Clock,
    ),
    (
        "Kiruna",
        67.8558,
        20.2253,
        jiff::tz::get!("Europe/Stockholm"),
        Clock,
    ),
    (
        "Malmö",
        55.605,
        13.0038,
        jiff::tz::get!("Europe/Stockholm"),
        Sunset,
    ),
    (
        "Gothenburg",
        57.7089,
        11.9746,
        jiff::tz::get!("Europe/Stockholm"),
        Sunset,
    ),
    (
        "Visby",
        57.6348,
        18.2948,
        jiff::tz::get!("Europe/Stockholm"),
        Sunset,
    ),
    // Finland, south of 60° too, and Åland.
    (
        "Helsinki",
        60.1699,
        24.9384,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    (
        "Hanko",
        59.8236,
        22.9508,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    (
        "Bogskär lighthouse",
        59.503,
        20.351,
        jiff::tz::get!("Europe/Mariehamn"),
        Finland,
    ),
    (
        "Mariehamn",
        60.0973,
        19.9348,
        jiff::tz::get!("Europe/Mariehamn"),
        Finland,
    ),
    (
        "Turku",
        60.4518,
        22.2666,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    (
        "Kemi",
        65.736,
        24.564,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    (
        "Rovaniemi",
        66.5,
        25.73,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    (
        "Utsjoki",
        69.9079,
        27.0272,
        jiff::tz::get!("Europe/Helsinki"),
        Finland,
    ),
    // Russia: no region; beyond 60° at 18:00, below at sunset.
    (
        "Nikel",
        69.41,
        30.22,
        jiff::tz::get!("Europe/Moscow"),
        Clock,
    ),
    (
        "Vyborg",
        60.71,
        28.75,
        jiff::tz::get!("Europe/Moscow"),
        Clock,
    ),
    (
        "St Petersburg",
        59.9343,
        30.3351,
        jiff::tz::get!("Europe/Moscow"),
        Sunset,
    ),
    (
        "Anadyr",
        64.73,
        177.51,
        jiff::tz::get!("Asia/Anadyr"),
        Clock,
    ),
    (
        "Provideniya",
        64.42,
        -173.23,
        jiff::tz::get!("Asia/Anadyr"),
        Clock,
    ),
    // Iceland, within its territorial sea, its islands too; the open sea
    // beyond, about 70 km off the West Fjords, keeps the fallback.
    (
        "Reykjavík",
        64.1466,
        -21.9426,
        jiff::tz::get!("Atlantic/Reykjavik"),
        Iceland,
    ),
    (
        "Vestmannaeyjar",
        63.44,
        -20.27,
        jiff::tz::get!("Atlantic/Reykjavik"),
        Iceland,
    ),
    (
        "Grímsey",
        66.54,
        -18.0,
        jiff::tz::get!("Atlantic/Reykjavik"),
        Iceland,
    ),
    (
        "Kolbeinsey",
        67.14,
        -18.69,
        jiff::tz::get!("Atlantic/Reykjavik"),
        Iceland,
    ),
    (
        "Denmark Strait",
        66.5,
        -24.5,
        jiff::tz::get!("Atlantic/Reykjavik"),
        Clock,
    ),
    // North Atlantic islands outside the regions.
    (
        "Tórshavn",
        62.0107,
        -6.7741,
        jiff::tz::get!("Atlantic/Faroe"),
        Clock,
    ),
    (
        "Skagen",
        57.72,
        10.58,
        jiff::tz::get!("Europe/Copenhagen"),
        Sunset,
    ),
    // Canada's territorial sea, 12 nautical miles (about 22 km; Oceans Act,
    // section 4): Barrow Strait, about 15 km south of Resolute's shore.
    (
        "Barrow Strait off Resolute",
        74.55,
        -94.83,
        jiff::tz::get!("America/Resolute"),
        Canada,
    ),
    // West of the 141st meridian the Beaufort Sea is the United States' by
    // both countries' positions (Canada: the meridian; the United States:
    // an equidistance line east of it), so it is not Canada's: about 11 km
    // off Alaska, 9 km west of the meridian.
    (
        "Beaufort Sea off Demarcation Point",
        69.78,
        -141.2,
        jiff::tz::get!("America/Anchorage"),
        Clock,
    ),
    // Shetland keeps the real sun beyond 60° ("Clock times beyond 60°,
    // Shetland excepted" in DECISIONS.md), within the United Kingdom's
    // territorial sea, 12 nautical miles (about 22 km; Territorial Sea Act
    // 1987, section 1); the open sea beyond it does not.
    (
        "15 km west of Foula",
        60.135,
        -2.4,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "Lerwick",
        60.155,
        -1.145,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "Muckle Flugga lighthouse",
        60.855,
        -0.885,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "Foula",
        60.135,
        -2.07,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "Out Skerries",
        60.42,
        -0.75,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "north of Muckle Flugga",
        61.2,
        -0.9,
        jiff::tz::get!("Europe/London"),
        Clock,
    ),
    (
        "west of Foula",
        60.13,
        -3.0,
        jiff::tz::get!("Europe/London"),
        Clock,
    ),
    (
        "Sumburgh Head lighthouse",
        59.853,
        -1.275,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    (
        "Kirkwall",
        58.98,
        -2.96,
        jiff::tz::get!("Europe/London"),
        Sunset,
    ),
    // Greenland: no region; its southern tip below 60°.
    ("Nuuk", 64.18, -51.72, jiff::tz::get!("America/Nuuk"), Clock),
    (
        "Qaqortoq",
        60.72,
        -46.03,
        jiff::tz::get!("America/Nuuk"),
        Clock,
    ),
    (
        "Cape Farewell",
        59.77,
        -43.92,
        jiff::tz::get!("America/Nuuk"),
        Sunset,
    ),
    (
        "Ittoqqortoormiit",
        70.48,
        -21.97,
        jiff::tz::get!("America/Scoresbysund"),
        Clock,
    ),
    // Canada north of 60°; the provinces below at sunset.
    (
        "Whitehorse",
        60.7212,
        -135.0568,
        jiff::tz::get!("America/Whitehorse"),
        Canada,
    ),
    (
        "Yellowknife",
        62.454,
        -114.3718,
        jiff::tz::get!("America/Edmonton"),
        Canada,
    ),
    (
        "Iqaluit",
        63.7467,
        -68.517,
        jiff::tz::get!("America/Iqaluit"),
        Canada,
    ),
    (
        "Fort Smith",
        60.005,
        -111.88,
        jiff::tz::get!("America/Edmonton"),
        Canada,
    ),
    (
        "Hay River",
        60.816,
        -115.799,
        jiff::tz::get!("America/Edmonton"),
        Canada,
    ),
    (
        "Inuvik",
        68.3607,
        -133.723,
        jiff::tz::get!("America/Inuvik"),
        Canada,
    ),
    (
        "Beaver Creek",
        62.38,
        -140.87,
        jiff::tz::get!("America/Whitehorse"),
        Canada,
    ),
    (
        "Edmonton",
        53.5461,
        -113.4938,
        jiff::tz::get!("America/Edmonton"),
        Sunset,
    ),
    (
        "Fort McMurray",
        56.7267,
        -111.381,
        jiff::tz::get!("America/Edmonton"),
        Sunset,
    ),
    (
        "Churchill",
        58.7684,
        -94.165,
        jiff::tz::get!("America/Winnipeg"),
        Sunset,
    ),
    (
        "Prince Rupert",
        54.315,
        -130.3208,
        jiff::tz::get!("America/Vancouver"),
        Sunset,
    ),
    (
        "Stewart",
        55.9361,
        -129.9892,
        jiff::tz::get!("America/Vancouver"),
        Sunset,
    ),
    (
        "Goose Bay",
        53.3,
        -60.42,
        jiff::tz::get!("America/Goose_Bay"),
        Sunset,
    ),
    (
        "Nain",
        56.54,
        -61.69,
        jiff::tz::get!("America/Goose_Bay"),
        Sunset,
    ),
    (
        "Kuujjuaq",
        58.1,
        -68.4,
        jiff::tz::get!("America/Toronto"),
        Sunset,
    ),
    // The 60th parallel at 100° W: Canada's rule applies "at and north of
    // 60 degrees latitude" (docs/design.md).
    (
        "60° N",
        60.0,
        -100.0,
        jiff::tz::get!("America/Winnipeg"),
        Canada,
    ),
    (
        "just above 60° N",
        60.000_000_1,
        -100.0,
        jiff::tz::get!("America/Winnipeg"),
        Canada,
    ),
    // 11 m south of it, past the region's 1 m margin (tools/clock-regions).
    (
        "just below 60° N",
        59.999_9,
        -100.0,
        jiff::tz::get!("America/Winnipeg"),
        Sunset,
    ),
    // All of Alaska, from the Canadian border to the far Aleutians past
    // 180°, south of 60° too.
    (
        "Hyder",
        55.9167,
        -130.0247,
        jiff::tz::get!("America/Sitka"),
        Alaska,
    ),
    (
        "Anchorage",
        61.2181,
        -149.9003,
        jiff::tz::get!("America/Anchorage"),
        Alaska,
    ),
    (
        "Fairbanks",
        64.8378,
        -147.7164,
        jiff::tz::get!("America/Anchorage"),
        Alaska,
    ),
    (
        "Juneau",
        58.3019,
        -134.4197,
        jiff::tz::get!("America/Juneau"),
        Alaska,
    ),
    (
        "Ketchikan",
        55.3422,
        -131.6461,
        jiff::tz::get!("America/Sitka"),
        Alaska,
    ),
    (
        "Metlakatla",
        55.13,
        -131.57,
        jiff::tz::get!("America/Metlakatla"),
        Alaska,
    ),
    (
        "Northway",
        62.96,
        -141.94,
        jiff::tz::get!("America/Anchorage"),
        Alaska,
    ),
    (
        "Utqiaġvik",
        71.29,
        -156.79,
        jiff::tz::get!("America/Anchorage"),
        Alaska,
    ),
    (
        "Little Diomede",
        65.758,
        -168.95,
        jiff::tz::get!("America/Nome"),
        Alaska,
    ),
    (
        "Unalaska",
        53.87,
        -166.54,
        jiff::tz::get!("America/Nome"),
        Alaska,
    ),
    (
        "Adak",
        51.88,
        -176.65,
        jiff::tz::get!("America/Adak"),
        Alaska,
    ),
    (
        "Semisopochnoi",
        51.95,
        179.6,
        jiff::tz::get!("America/Adak"),
        Alaska,
    ),
    (
        "Attu",
        52.93,
        173.18,
        jiff::tz::get!("America/Adak"),
        Alaska,
    ),
    // Big Diomede, 4 km away, is Russian: beyond 60°, 18:00 on its clock.
    (
        "Big Diomede",
        65.78,
        -169.06,
        jiff::tz::get!("Asia/Anadyr"),
        Clock,
    ),
    // The far south, outside every region: beyond 60° 18:00 on the clock,
    // in the polar day and night too (the South Pole keeps New Zealand
    // time); 60° S itself at sunset.
    (
        "South Pole",
        -90.0,
        0.0,
        jiff::tz::get!("Antarctica/McMurdo"),
        Clock,
    ),
    (
        "Antarctic coast",
        -67.0,
        14.0,
        jiff::tz::TimeZone::UTC,
        Clock,
    ),
    ("60° S", -60.0, -45.0, jiff::tz::TimeZone::UTC, Sunset),
    (
        "just beyond 60° S",
        -60.01,
        -45.0,
        jiff::tz::TimeZone::UTC,
        Clock,
    ),
    // The sea on the 180th meridian between the Aleutians: outside.
    (
        "180° E",
        51.7,
        180.0,
        jiff::tz::get!("America/Adak"),
        Sunset,
    ),
    (
        "180° W",
        51.7,
        -180.0,
        jiff::tz::get!("America/Adak"),
        Sunset,
    ),
];

/// The three evenings, and whether each is in ‘Alá.
const EVENINGS: [(i32, u32, u32, bool); 3] = [
    (2026, 3, 10, true),
    (2026, 6, 21, false),
    (2026, 12, 21, false),
];

fn at(hour: u32, minute: u32) -> Time {
    Time::from_hms_opt(hour, minute, 0).unwrap()
}

/// A real sunset or sunrise is never on the exact minute.
fn is_real(moment: Timestamp) -> bool {
    moment.second() != 0 || moment.nanosecond() != 0
}

#[test]
fn each_place_keeps_its_regions_clock() {
    for (name, latitude, longitude, tz, rule) in PLACES.iter().cloned() {
        assert_keeps(name, location(latitude, longitude, tz), rule);
    }
}

// Every populated place near the regions' borders, in
// tests/data/clock-region-places.tsv: GeoNames' places within 5 km of an
// official border or 0.1° of 60° N, with their rules from the official,
// unsimplified borders (tools/clock-regions/README.md).
#[test]
fn places_near_the_borders() {
    let mut count = 0;
    for line in include_str!("../../../tests/data/clock-region-places.tsv").lines() {
        if line.starts_with('#') || line.starts_with("name\t") {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let rule = match cols[5] {
            "Sunset" => Sunset,
            "Clock" => Clock,
            "Norway" => Norway,
            "Alaska" => Alaska,
            "Iceland" => Iceland,
            "Canada" => Canada,
            "Finland" => Finland,
            other => panic!("rule {other}"),
        };
        let tz: jiff::tz::TimeZone = jiff::tz::TimeZone::get(cols[4]).unwrap();
        let place = location(cols[2].parse().unwrap(), cols[3].parse().unwrap(), tz);
        assert_keeps(&format!("{} ({})", cols[0], cols[1]), place, rule);
        count += 1;
    }
    assert!(count > 4_000, "{count}");
}

/// The day at `place` begins, and its sunrise and noon come, as `rule`
/// says on each of the three evenings.
fn assert_keeps(name: &str, place: crate::Location, rule: Rule) {
    for (y, m, d, in_ala) in EVENINGS {
        let evening = Date::from_ymd_opt(y, m, d).unwrap();
        // Whether the place's own clock keeps summer time at noon that day.
        let noon = place
            .time_zone()
            .resolve_local(&evening.and_time(at(12, 0)))
            .unwrap();
        let dst = place.time_zone().to_offset_info(noon).dst().is_dst();
        let start_zoned = place.sunset(evening).unwrap();
        let start = start_zoned.timestamp();
        let date = BadiDate::try_from(evening).unwrap();
        let sunrise = date.sunrise(place.clone()).unwrap();
        let noon = date.solar_noon(place.clone()).unwrap();
        // A sunset just after midnight on the clock belongs to the evening
        // before (western Alaska in June, on a clock 3 hours ahead of the sun).
        let after_midnight = rule == Sunset && start_zoned.date() == evening.tomorrow().unwrap();
        assert!(
            start_zoned.date() == evening || after_midnight,
            "{name} {evening}: {start}"
        );
        assert_eq!(sunrise.zoned().date(), evening, "{name} {evening}");
        // Each clock time, or `None` for the real sun.
        let (begins, rises, noon_at) = match rule {
            Sunset => (None, None, None),
            Clock => (Some(at(18, 0)), Some(at(6, 0)), Some(at(12, 0))),
            Norway if dst => (Some(at(18, 0)), Some(at(6, 0)), Some(at(13, 0))),
            Norway => (Some(at(18, 0)), Some(at(6, 0)), Some(at(12, 0))),
            Canada => (Some(at(18, 0)), Some(at(6, 30)), Some(at(12, 0))),
            Finland if in_ala => (None, None, None),
            Finland if dst => (Some(at(19, 0)), Some(at(7, 0)), Some(at(13, 0))),
            Finland => (Some(at(18, 0)), Some(at(6, 0)), Some(at(12, 0))),
            Alaska if dst => (Some(at(19, 0)), Some(at(7, 0)), Some(at(13, 0))),
            Alaska => (Some(at(18, 0)), Some(at(6, 0)), Some(at(12, 0))),
            Iceland => (Some(at(18, 0)), Some(at(6, 0)), Some(at(13, 0))),
        };
        for (what, moment, expected) in [
            ("start", start, begins),
            ("sunrise", sunrise.zoned().timestamp(), rises),
            ("noon", noon.zoned().timestamp(), noon_at),
        ] {
            match expected {
                Some(time) => assert_eq!(
                    moment.to_zoned_datetime(place.time_zone().clone()).time(),
                    time,
                    "{name} {evening} {what}"
                ),
                None => assert!(is_real(moment), "{name} {evening} {what} {moment}"),
            }
        }
    }
}

// Longitude 180 and −180 are one meridian: the same sunset.
#[test]
fn both_sides_of_the_180th_meridian_agree() {
    for latitude in [-59.0, -45.0, 0.0, 30.0, 51.7, 59.0] {
        for tz in [
            jiff::tz::get!("America/Adak"),
            jiff::tz::get!("Pacific/Fiji"),
            jiff::tz::get!("Etc/GMT-12"),
        ] {
            let east = location(latitude, 180.0, tz.clone());
            let west = location(latitude, -180.0, tz.clone());
            for day in [(2026, 3, 10), (2026, 6, 21), (2045, 12, 21)] {
                let evening = Date::from_ymd_opt(day.0, day.1, day.2).unwrap();
                assert_eq!(
                    east.sunset(evening).unwrap(),
                    west.sunset(evening).unwrap(),
                    "{latitude} {tz:?} {evening}"
                );
            }
        }
    }
}
