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

use crate::NaiveBadiDate;
use chrono::{DateTime, NaiveDate, NaiveTime, TimeZone, Timelike};
use chrono_tz::{America, Antarctica, Arctic, Asia, Atlantic, Europe, OffsetComponents, Tz};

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
const PLACES: &[(&str, f64, f64, Tz, Rule)] = &[
    // Norway: its lighthouses and islands, south of 60° too, Svalbard and
    // Jan Mayen.
    (
        "Lindesnes lighthouse",
        57.9826,
        7.0477,
        Europe::Oslo,
        Norway,
    ),
    ("Færder lighthouse", 59.027, 10.5258, Europe::Oslo, Norway),
    ("Oslo", 59.9139, 10.7522, Europe::Oslo, Norway),
    ("Utsira", 59.3083, 4.8806, Europe::Oslo, Norway),
    ("Halden", 59.1229, 11.3875, Europe::Oslo, Norway),
    ("Tromsø", 69.6492, 18.9553, Europe::Oslo, Norway),
    ("Kirkenes", 69.7271, 30.045, Europe::Oslo, Norway),
    ("Vardø", 70.3705, 31.1107, Europe::Oslo, Norway),
    ("Grense Jakobselv", 69.7883, 30.8, Europe::Oslo, Norway),
    (
        "Longyearbyen",
        78.2232,
        15.6267,
        Arctic::Longyearbyen,
        Norway,
    ),
    ("Jan Mayen", 70.98, -8.5, Arctic::Longyearbyen, Norway),
    // Sweden: Norrland only; Stockholm and the south at sunset.
    ("Stockholm", 59.3293, 18.0686, Europe::Stockholm, Sunset),
    ("Uppsala", 59.8586, 17.6389, Europe::Stockholm, Sunset),
    ("Gävle", 60.6749, 17.1413, Europe::Stockholm, Clock),
    ("Sundsvall", 62.3908, 17.3069, Europe::Stockholm, Clock),
    ("Umeå", 63.8258, 20.2630, Europe::Stockholm, Clock),
    ("Haparanda", 65.8355, 24.1368, Europe::Stockholm, Clock),
    ("Kiruna", 67.8558, 20.2253, Europe::Stockholm, Clock),
    ("Malmö", 55.605, 13.0038, Europe::Stockholm, Sunset),
    ("Gothenburg", 57.7089, 11.9746, Europe::Stockholm, Sunset),
    ("Visby", 57.6348, 18.2948, Europe::Stockholm, Sunset),
    // Finland, south of 60° too, and Åland.
    ("Helsinki", 60.1699, 24.9384, Europe::Helsinki, Finland),
    ("Hanko", 59.8236, 22.9508, Europe::Helsinki, Finland),
    (
        "Bogskär lighthouse",
        59.503,
        20.351,
        Europe::Mariehamn,
        Finland,
    ),
    ("Mariehamn", 60.0973, 19.9348, Europe::Mariehamn, Finland),
    ("Turku", 60.4518, 22.2666, Europe::Helsinki, Finland),
    ("Kemi", 65.736, 24.564, Europe::Helsinki, Finland),
    ("Rovaniemi", 66.5, 25.73, Europe::Helsinki, Finland),
    ("Utsjoki", 69.9079, 27.0272, Europe::Helsinki, Finland),
    // Russia: no region; beyond 60° at 18:00, below at sunset.
    ("Nikel", 69.41, 30.22, Europe::Moscow, Clock),
    ("Vyborg", 60.71, 28.75, Europe::Moscow, Clock),
    ("St Petersburg", 59.9343, 30.3351, Europe::Moscow, Sunset),
    ("Anadyr", 64.73, 177.51, Asia::Anadyr, Clock),
    ("Provideniya", 64.42, -173.23, Asia::Anadyr, Clock),
    // Iceland, within its territorial sea, its islands too; the open sea
    // beyond, about 70 km off the West Fjords, keeps the fallback.
    ("Reykjavík", 64.1466, -21.9426, Atlantic::Reykjavik, Iceland),
    (
        "Vestmannaeyjar",
        63.44,
        -20.27,
        Atlantic::Reykjavik,
        Iceland,
    ),
    ("Grímsey", 66.54, -18.0, Atlantic::Reykjavik, Iceland),
    ("Kolbeinsey", 67.14, -18.69, Atlantic::Reykjavik, Iceland),
    ("Denmark Strait", 66.5, -24.5, Atlantic::Reykjavik, Clock),
    // North Atlantic islands outside the regions.
    ("Tórshavn", 62.0107, -6.7741, Atlantic::Faroe, Clock),
    ("Skagen", 57.72, 10.58, Europe::Copenhagen, Sunset),
    // Canada's territorial sea, 12 nautical miles (about 22 km; Oceans Act,
    // section 4): Barrow Strait, about 15 km south of Resolute's shore.
    (
        "Barrow Strait off Resolute",
        74.55,
        -94.83,
        America::Resolute,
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
        America::Anchorage,
        Clock,
    ),
    // Shetland keeps the real sun beyond 60° ("Clock times beyond 60°,
    // Shetland excepted" in DECISIONS.md), within the United Kingdom's
    // territorial sea, 12 nautical miles (about 22 km; Territorial Sea Act
    // 1987, section 1); the open sea beyond it does not.
    ("15 km west of Foula", 60.135, -2.4, Europe::London, Sunset),
    ("Lerwick", 60.155, -1.145, Europe::London, Sunset),
    (
        "Muckle Flugga lighthouse",
        60.855,
        -0.885,
        Europe::London,
        Sunset,
    ),
    ("Foula", 60.135, -2.07, Europe::London, Sunset),
    ("Out Skerries", 60.42, -0.75, Europe::London, Sunset),
    ("north of Muckle Flugga", 61.2, -0.9, Europe::London, Clock),
    ("west of Foula", 60.13, -3.0, Europe::London, Clock),
    (
        "Sumburgh Head lighthouse",
        59.853,
        -1.275,
        Europe::London,
        Sunset,
    ),
    ("Kirkwall", 58.98, -2.96, Europe::London, Sunset),
    // Greenland: no region; its southern tip below 60°.
    ("Nuuk", 64.18, -51.72, America::Nuuk, Clock),
    ("Qaqortoq", 60.72, -46.03, America::Nuuk, Clock),
    ("Cape Farewell", 59.77, -43.92, America::Nuuk, Sunset),
    (
        "Ittoqqortoormiit",
        70.48,
        -21.97,
        America::Scoresbysund,
        Clock,
    ),
    // Canada north of 60°; the provinces below at sunset.
    (
        "Whitehorse",
        60.7212,
        -135.0568,
        America::Whitehorse,
        Canada,
    ),
    ("Yellowknife", 62.454, -114.3718, America::Edmonton, Canada),
    ("Iqaluit", 63.7467, -68.517, America::Iqaluit, Canada),
    ("Fort Smith", 60.005, -111.88, America::Edmonton, Canada),
    ("Hay River", 60.816, -115.799, America::Edmonton, Canada),
    ("Inuvik", 68.3607, -133.723, America::Inuvik, Canada),
    ("Beaver Creek", 62.38, -140.87, America::Whitehorse, Canada),
    ("Edmonton", 53.5461, -113.4938, America::Edmonton, Sunset),
    (
        "Fort McMurray",
        56.7267,
        -111.381,
        America::Edmonton,
        Sunset,
    ),
    ("Churchill", 58.7684, -94.165, America::Winnipeg, Sunset),
    (
        "Prince Rupert",
        54.315,
        -130.3208,
        America::Vancouver,
        Sunset,
    ),
    ("Stewart", 55.9361, -129.9892, America::Vancouver, Sunset),
    ("Goose Bay", 53.3, -60.42, America::Goose_Bay, Sunset),
    ("Nain", 56.54, -61.69, America::Goose_Bay, Sunset),
    ("Kuujjuaq", 58.1, -68.4, America::Toronto, Sunset),
    // The 60th parallel at 100° W: Canada's rule applies "at and north of
    // 60 degrees latitude" (docs/design.md).
    ("60° N", 60.0, -100.0, America::Winnipeg, Canada),
    (
        "just above 60° N",
        60.000_000_1,
        -100.0,
        America::Winnipeg,
        Canada,
    ),
    // 11 m south of it, past the region's 1 m margin (tools/clock-regions).
    (
        "just below 60° N",
        59.999_9,
        -100.0,
        America::Winnipeg,
        Sunset,
    ),
    // All of Alaska, from the Canadian border to the far Aleutians past
    // 180°, south of 60° too.
    ("Hyder", 55.9167, -130.0247, America::Sitka, Alaska),
    ("Anchorage", 61.2181, -149.9003, America::Anchorage, Alaska),
    ("Fairbanks", 64.8378, -147.7164, America::Anchorage, Alaska),
    ("Juneau", 58.3019, -134.4197, America::Juneau, Alaska),
    ("Ketchikan", 55.3422, -131.6461, America::Sitka, Alaska),
    ("Metlakatla", 55.13, -131.57, America::Metlakatla, Alaska),
    ("Northway", 62.96, -141.94, America::Anchorage, Alaska),
    ("Utqiaġvik", 71.29, -156.79, America::Anchorage, Alaska),
    ("Little Diomede", 65.758, -168.95, America::Nome, Alaska),
    ("Unalaska", 53.87, -166.54, America::Nome, Alaska),
    ("Adak", 51.88, -176.65, America::Adak, Alaska),
    ("Semisopochnoi", 51.95, 179.6, America::Adak, Alaska),
    ("Attu", 52.93, 173.18, America::Adak, Alaska),
    // Big Diomede, 4 km away, is Russian: beyond 60°, 18:00 on its clock.
    ("Big Diomede", 65.78, -169.06, Asia::Anadyr, Clock),
    // The far south, outside every region: beyond 60° 18:00 on the clock,
    // in the polar day and night too (the South Pole keeps New Zealand
    // time); 60° S itself at sunset.
    ("South Pole", -90.0, 0.0, Antarctica::McMurdo, Clock),
    ("Antarctic coast", -67.0, 14.0, Tz::UTC, Clock),
    ("60° S", -60.0, -45.0, Tz::UTC, Sunset),
    ("just beyond 60° S", -60.01, -45.0, Tz::UTC, Clock),
    // The sea on the 180th meridian between the Aleutians: outside.
    ("180° E", 51.7, 180.0, America::Adak, Sunset),
    ("180° W", 51.7, -180.0, America::Adak, Sunset),
];

/// The three evenings, and whether each is in ‘Alá.
const EVENINGS: [(i32, u32, u32, bool); 3] = [
    (2026, 3, 10, true),
    (2026, 6, 21, false),
    (2026, 12, 21, false),
];

fn at(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).unwrap()
}

/// A real sunset or sunrise is never on the exact minute.
fn is_real(moment: DateTime<Tz>) -> bool {
    moment.second() != 0 || moment.nanosecond() != 0
}

#[test]
fn each_place_keeps_its_regions_clock() {
    for &(name, latitude, longitude, tz, rule) in PLACES {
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
        let tz: Tz = cols[4].parse().unwrap();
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
        let evening = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        // Whether the place's own clock keeps summer time at noon that day.
        let dst = place
            .time_zone()
            .from_local_datetime(&evening.and_time(at(12, 0)))
            .unwrap()
            .offset()
            .dst_offset()
            != chrono::TimeDelta::zero();
        let start = place.day_end(evening).unwrap();
        let date = NaiveBadiDate::try_from(evening).unwrap();
        let sunrise = date.sunrise(place).unwrap().datetime();
        let noon = date.solar_noon(place).unwrap().datetime();
        // A sunset just after midnight on the clock belongs to the evening
        // before (western Alaska in June, on a clock 3 hours ahead of the sun).
        let after_midnight = rule == Sunset && start.date_naive() == evening.succ_opt().unwrap();
        assert!(
            start.date_naive() == evening || after_midnight,
            "{name} {evening}: {start}"
        );
        assert_eq!(sunrise.date_naive(), evening, "{name} {evening}");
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
            ("sunrise", sunrise, rises),
            ("noon", noon, noon_at),
        ] {
            match expected {
                Some(time) => assert_eq!(moment.time(), time, "{name} {evening} {what}"),
                None => assert!(is_real(moment), "{name} {evening} {what} {moment}"),
            }
        }
    }
}

// Longitude 180 and −180 are one meridian: the same sunset.
#[test]
fn both_sides_of_the_180th_meridian_agree() {
    for latitude in [-59.0, -45.0, 0.0, 30.0, 51.7, 59.0] {
        for tz in [America::Adak, Tz::Pacific__Fiji, Tz::Etc__GMTMinus12] {
            let east = location(latitude, 180.0, tz);
            let west = location(latitude, -180.0, tz);
            for day in [(2026, 3, 10), (2026, 6, 21), (2045, 12, 21)] {
                let evening = NaiveDate::from_ymd_opt(day.0, day.1, day.2).unwrap();
                assert_eq!(
                    east.day_end(evening).unwrap(),
                    west.day_end(evening).unwrap(),
                    "{latitude} {tz} {evening}"
                );
            }
        }
    }
}
