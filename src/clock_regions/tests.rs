//! The clock regions and their rules.

use jiff::Timestamp;

use super::{ClockRegion, REGIONS};
use crate::{
    BadiDateLike, BadiMonth, Coordinates, Location,
    test_support::{ending, gregorian, location, near_usno},
};

mod borders;

// The six regions are read, each within its country's extent with its sea:
// Iceland from Surtsey, 63.3° N, to Kolbeinsey, 67.1° N, with 12 nautical
// miles; Alaska from Amatignak Island in the Aleutians, 51.2° N, to Point
// Barrow, 71.4° N, with its state waters, 3 nautical miles; Finland
// 59.5–70.1° N, 19.1–31.6° E; Norway from Lindesnes, 58.0° N, to Rossøya in
// Svalbard, 80.8° N; Canada from 60° N to Cape Columbia, 83.1° N; the United
// Kingdom from the 59.9° N cut to Muckle Flugga, 60.86° N, and from Foula,
// 2.1° W, to Out Skerries, 0.7° W, each with 12 nautical miles of sea (0.2°
// of latitude, 0.4° of longitude).
#[test]
fn regions_are_read() {
    let regions = REGIONS;
    let names: Vec<ClockRegion> = regions.iter().map(|region| region.region).collect();
    assert_eq!(
        names,
        [
            ClockRegion::Alaska,
            ClockRegion::Finland,
            ClockRegion::Norway,
            ClockRegion::Canada,
            ClockRegion::UnitedKingdom,
            ClockRegion::Iceland,
        ]
    );
    let near = |a: f64, b: f64| (a - b).abs() < 0.5;
    for region in regions {
        assert!(!region.polygons.is_empty());
        let [west, south, east, north] = region.bounds.map(|b| f64::from(b) / 1e5);
        let (s, n) = match region.region {
            ClockRegion::Alaska => (51.2, 71.4),
            ClockRegion::Iceland => (63.1, 67.3),
            ClockRegion::Finland => {
                assert!(near(west, 19.1) && near(east, 31.6), "{west} {east}");
                (59.5, 70.1)
            }
            ClockRegion::Norway => (58.0, 81.0),
            ClockRegion::Canada => (60.0, 83.1),
            ClockRegion::UnitedKingdom => {
                assert!(near(west, -2.5) && near(east, -0.3), "{west} {east}");
                (59.9, 61.06)
            }
        };
        assert!(
            near(south, s) && near(north, n),
            "{:?}: {south} {north}",
            region.region
        );
    }
}

// `ClockRegion::ALL` lists every region in the shapes, and no other.
#[test]
fn all_lists_every_region_in_the_shapes() {
    let read: Vec<ClockRegion> = REGIONS.iter().map(|region| region.region).collect();
    assert_eq!(ClockRegion::ALL.len(), read.len());
    for region in &read {
        assert!(ClockRegion::ALL.contains(region), "{region:?}");
    }
}

// The bounds the tool writes are those of the points, found here one point
// at a time: each polygon's, and each region's of all its polygons.
#[test]
fn bounds_are_the_points_bounds() {
    let of = |points: &mut dyn Iterator<Item = &[i32; 2]>| {
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for &[x, y] in points {
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
        }
        bounds
    };
    for region in REGIONS {
        for polygon in region.polygons {
            assert_eq!(polygon.bounds, of(&mut polygon.points.iter()));
        }
        let all = &mut region.polygons.iter().flat_map(|p| p.points);
        assert_eq!(region.bounds, of(all), "{:?}", region.region);
    }
}

/// A point's latitude and longitude, to compare exactly.
fn degrees(point: Coordinates) -> (f64, f64) {
    (point.latitude(), point.longitude())
}

// `polygons` gives each polygon as a closed ring of points, its last
// repeating its first exactly. Finland lies 59.5–70.1° N, 19.1–31.6° E (as
// in `regions_are_read`), so a point with its latitude and longitude
// swapped would fall outside it. Canada's region begins at 60° N, and its
// western edge is the 141st meridian, its boundary with Alaska.
#[test]
fn polygons_are_closed_rings() {
    for region in ClockRegion::ALL {
        let polygons = region.polygons();
        assert!(!polygons.is_empty(), "{region:?}");
        for ring in &polygons {
            assert!(ring.len() >= 4, "{region:?}");
            let (first, last) = (ring[0], ring[ring.len() - 1]);
            assert_eq!(degrees(first), degrees(last), "{region:?}");
        }
    }
    for point in ClockRegion::Finland.polygons().into_iter().flatten() {
        assert!(
            (59.4..=70.2).contains(&point.latitude()) && (19.0..=31.7).contains(&point.longitude()),
            "{point:?}"
        );
    }
    let canada: Vec<Coordinates> = ClockRegion::Canada
        .polygons()
        .into_iter()
        .flatten()
        .collect();
    assert!(canada.iter().all(|point| point.latitude() >= 59.9999));
    assert!(canada.iter().any(|point| point.longitude() == -141.0));
}

/// Whether `point` is inside `ring` by its winding number: a different rule
/// from the crate's even-odd test.
fn winds_around(ring: &[Coordinates], point: Coordinates) -> bool {
    let (y, x) = degrees(point);
    let mut winding = 0;
    for &[from, to] in ring.array_windows() {
        let ((y0, x0), (y1, x1)) = (degrees(from), degrees(to));
        let side = (x1 - x0) * (y - y0) - (x - x0) * (y1 - y0);
        if y0 <= y && y < y1 && side > 0.0 {
            winding += 1;
        } else if y1 <= y && y < y0 && side < 0.0 {
            winding -= 1;
        }
    }
    winding != 0
}

// Known places lie inside their own region's polygons and no other's:
// Helsinki in Finland, Tromsø in Norway, Anchorage in Alaska, Yellowknife in
// Canada, Lerwick in Shetland, Reykjavík in Iceland; Stockholm in none. The
// last three are in the Tana river, on Finland's side of the border of 2025
// (National Land Survey of Finland's 2026 outline) and on Norway's side of the
// older one.
#[test]
fn places_lie_in_their_polygons() {
    let places = [
        ([60.1699, 24.9384], Some(ClockRegion::Finland)),
        ([69.6492, 18.9553], Some(ClockRegion::Norway)),
        ([61.2181, -149.9003], Some(ClockRegion::Alaska)),
        ([62.454, -114.3718], Some(ClockRegion::Canada)),
        ([60.155, -1.145], Some(ClockRegion::UnitedKingdom)),
        ([64.1466, -21.9426], Some(ClockRegion::Iceland)),
        ([59.3293, 18.0686], None),
        ([69.9623, 26.6776], Some(ClockRegion::Finland)),
        ([70.0904, 27.9552], Some(ClockRegion::Finland)),
        ([69.5462, 25.8368], Some(ClockRegion::Finland)),
    ];
    for ([latitude, longitude], expected) in places {
        let point = Coordinates::new(latitude, longitude).unwrap();
        for region in ClockRegion::ALL {
            let inside = region
                .polygons()
                .iter()
                .any(|ring| winds_around(ring, point));
            assert_eq!(inside, expected == Some(*region), "{point:?} {region:?}");
        }
    }
}

// `bounds` is the south-west and north-east corners. Alaska crosses the
// 180th meridian, so its west, Attu Island at 172.4° E, is greater than its
// east, the Portland Canal at 130.0° W; south and north as in
// `regions_are_read`. Canada's west is the 141st meridian; Finland's extent
// as in `regions_are_read`. Every region's points lie within its bounds.
#[test]
fn bounds_are_the_regions_extent() {
    let near = |a: f64, b: f64, within: f64| (a - b).abs() < within;
    let [south_west, north_east] = ClockRegion::Alaska.bounds();
    let ((south, west), (north, east)) = (degrees(south_west), degrees(north_east));
    assert!(
        near(west, 172.4, 0.2) && near(east, -130.0, 0.2),
        "{west} {east}"
    );
    assert!(
        near(south, 51.2, 0.5) && near(north, 71.4, 0.5),
        "{south} {north}"
    );
    assert_eq!(ClockRegion::Canada.bounds()[0].longitude(), -141.0);
    let [south_west, north_east] = ClockRegion::Finland.bounds();
    let ((south, west), (north, east)) = (degrees(south_west), degrees(north_east));
    assert!(
        near(west, 19.1, 0.5) && near(east, 31.6, 0.5),
        "{west} {east}"
    );
    assert!(
        near(south, 59.5, 0.5) && near(north, 70.1, 0.5),
        "{south} {north}"
    );
    for region in ClockRegion::ALL {
        let [south_west, north_east] = region.bounds();
        let ((south, west), (north, east)) = (degrees(south_west), degrees(north_east));
        for point in region.polygons().into_iter().flatten() {
            let (latitude, longitude) = degrees(point);
            let across = if west <= east {
                west <= longitude && longitude <= east
            } else {
                west <= longitude || longitude <= east
            };
            assert!(
                across && south <= latitude && latitude <= north,
                "{region:?}: {latitude} {longitude}"
            );
        }
    }
}

/// When the next Badí‘ day begins in the evening of `day` at `location`.
fn begins(location: &Location, day: &str) -> Timestamp {
    location.sunset(gregorian(day)).unwrap().timestamp()
}

/// `hour`:00 on the clock at `location` on `day`.
fn clock(location: &Location, day: &str, hour: i8) -> Timestamp {
    let shown = gregorian(day).at(hour, 0, 0, 0);
    location.time_zone().to_timestamp(shown).unwrap()
}

// The standard noon and midnight are one rule in every region, in the fallback
// (Nuuk) and with the real sun (Denver): 12:00 and 0:00 standard time, an hour
// later on the clock in summer time; Iceland has none. The solar noon is the
// Sun's in all of them, never on the hour. 5 March 2025 is in ‘Alá’, when
// Finland keeps the real sunset and sunrise.
#[test]
fn noon_is_one_rule_in_every_region() {
    let places = [
        location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki")),
        location(59.9139, 10.7522, jiff::tz::get!("Europe/Oslo")),
        location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo")),
        location(62.454, -114.3718, jiff::tz::get!("America/Edmonton")),
        location(61.2181, -149.9003, jiff::tz::get!("America/Anchorage")),
        location(60.155, -1.145, jiff::tz::get!("Europe/London")),
        location(64.1466, -21.9426, jiff::tz::get!("Atlantic/Reykjavik")),
        location(64.18, -51.72, jiff::tz::get!("America/Nuuk")),
        location(39.7392, -104.9903, jiff::tz::get!("America/Denver")),
    ];
    for place in places {
        let summer = i8::from(place.clock_region() != Some(ClockRegion::Iceland));
        for (day, later) in [("2025-06-21", summer), ("2025-12-21", 0), ("2025-03-05", 0)] {
            let date = ending(day);
            for (found, hour) in [
                (date.standard_midnight(&place), 0),
                (date.standard_noon(&place), 12),
            ] {
                assert_eq!(
                    found.zoned_date_time().timestamp(),
                    clock(&place, day, hour + later),
                    "{place:?} {day}"
                );
                assert_eq!(found.badi_date(), date, "{place:?}");
            }
            let solar = date.solar_noon(&place).zoned_date_time().timestamp();
            assert!(is_real(solar), "{place:?} {solar}");
        }
    }
}

/// A real sunset or sunrise: never exactly on the minute.
fn is_real(moment: Timestamp) -> bool {
    moment.as_nanosecond() % 60_000_000_000 != 0
}

// Finland around the Fast: 18:00 standard time (19:00 in summer), except
// that every sunset that begins or ends a day of ‘Alá’ is the real one, and
// so is each sunrise of ‘Alá’. In 183 BE Ayyám-i-Há ends on 1 March 2027,
// ‘Alá’ runs 2–20 March, and Naw-Rúz 184 is 21 March (World Centre table);
// 182 BE has 5 days of Ayyám-i-Há, 25 February to 1 March 2026, the last of
// which begins at 18:00, and the Fast at sunset. The real sunrise in Helsinki
// on 10 March 2027 is 06:53 (US Naval Observatory).
#[test]
fn finland_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    for (day, hour) in [
        ("2026-06-21", 19),
        ("2026-12-21", 18),
        ("2026-02-28", 18),
        ("2027-02-28", 18),
        ("2027-03-21", 18),
    ] {
        assert_eq!(begins(&helsinki, day), clock(&helsinki, day, hour), "{day}");
    }
    for day in ["2026-03-01", "2027-03-01", "2027-03-02", "2027-03-20"] {
        assert!(is_real(begins(&helsinki, day)), "{day}");
    }
    let ala_9 = ending("2027-03-10");
    assert_eq!(ala_9.month(), BadiMonth::Ala);
    let sunrise = ala_9.sunrise(&helsinki).zoned_date_time().timestamp();
    near_usno(sunrise, "2027-03-10T06:53+02:00");
}

// Finland's sunrise around the Fast: the real one on each day of ‘Alá’ only,
// not on the day before it, whose ending sunset is real, nor on Naw-Rúz,
// whose starting sunset is real. Otherwise 06:00 in winter time (the rule on
// `ClockRegion::Finland`). Days as in `finland_around_the_fast`.
#[test]
fn finland_sunrise_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    for day in ["2027-03-01", "2027-03-21"] {
        let date = ending(day);
        assert_ne!(date.month(), BadiMonth::Ala);
        assert_eq!(
            date.sunrise(&helsinki).zoned_date_time().timestamp(),
            clock(&helsinki, day, 6)
        );
    }
    for day in ["2027-03-02", "2027-03-20"] {
        let date = ending(day);
        assert_eq!(date.month(), BadiMonth::Ala);
        let sunrise = date.sunrise(&helsinki).zoned_date_time().timestamp();
        assert!(is_real(sunrise), "{sunrise}");
    }
}

// Finland's noon around the Fast: the Sun's on each day of ‘Alá’ only, as the
// National Spiritual Assembly says ("auringon korkeimmasta hetkestä eli
// keskipäivästä", from the Sun's highest moment, that is noon); otherwise
// 12:00, and 13:00 in summer time. In Helsinki on 10 March 2027 the Sun's is
// at 12:31 (US Naval Observatory, upper transit, retrieved 1 January 2027).
// Days as in `finland_around_the_fast`.
#[test]
fn finland_noon_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    for (day, hour) in [
        ("2027-03-01", 12),
        ("2027-03-21", 12),
        ("2026-12-21", 12),
        ("2026-06-21", 13),
    ] {
        let noon = ending(day).noon(&helsinki).zoned_date_time().timestamp();
        assert_eq!(noon, clock(&helsinki, day, hour), "{day}");
    }
    for day in ["2027-03-02", "2027-03-20"] {
        let noon = ending(day).noon(&helsinki).zoned_date_time().timestamp();
        assert!(is_real(noon), "{day}: {noon}");
    }
    let noon = ending("2027-03-10").noon(&helsinki);
    near_usno(noon.zoned_date_time().timestamp(), "2027-03-10T12:31+02:00");
}

// The noon kept where sunrise goes by the clock, in June and December:
// Finland, Norway, Alaska, Canada, and the fallback in Norrland (Umeå) and
// Nuuk 12:00 standard time, 13:00 in summer time; Iceland, with no summer
// time, 12:00 all year. A date, a moment on it and a location give the same
// one, on the same date. Lerwick, in Shetland, goes by the Sun: the US Naval
// Observatory's upper transit, retrieved 1 January 2027. The other places that
// go by the Sun: `solar_noon` in `src/badi_moment/tests.rs`.
#[test]
fn the_noon_each_region_keeps() {
    for (latitude, longitude, zone, june) in [
        (60.1699, 24.9384, "Europe/Helsinki", 13),
        (59.9139, 10.7522, "Europe/Oslo", 13),
        (61.2181, -149.9003, "America/Anchorage", 13),
        (62.454, -114.3718, "America/Edmonton", 13),
        (63.8258, 20.263, "Europe/Stockholm", 13),
        (64.18, -51.72, "America/Nuuk", 13),
        (64.1466, -21.9426, "Atlantic/Reykjavik", 12),
    ] {
        let place = location(latitude, longitude, jiff::tz::TimeZone::get(zone).unwrap());
        for (day, hour) in [("2026-06-21", june), ("2026-12-21", 12)] {
            let date = ending(day);
            let noon = date.noon(&place);
            let expected = clock(&place, day, hour);
            assert_eq!(noon.zoned_date_time().timestamp(), expected, "{zone} {day}");
            assert_eq!(noon.badi_date(), date, "{zone} {day}");
            assert_eq!(date.start(&place).noon(), noon, "{zone} {day}");
            let found = place.noon(gregorian(day)).unwrap();
            assert_eq!(found.timestamp(), expected, "{zone} {day}");
        }
    }
    let lerwick = location(60.155, -1.145, jiff::tz::get!("Europe/London"));
    for (day, usno) in [
        ("2026-06-21", "2026-06-21T12:06Z"),
        ("2026-12-21", "2026-12-21T12:03Z"),
    ] {
        let noon = lerwick.noon(gregorian(day)).unwrap();
        near_usno(noon.timestamp(), usno);
    }
}
