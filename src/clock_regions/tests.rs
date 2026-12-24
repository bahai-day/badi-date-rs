//! The clock regions and their rules ("Clock times in the far north and
//! south" in `docs/design.md`).

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Timelike};
use chrono_tz::{America, Europe, Tz};

use super::{ClockRegion, REGIONS};
use crate::{BadiDateLike, BadiMonth, Location, NaiveBadiDate, test_support::location};

mod borders;

// The six regions are read, each within its country's extent with its
// sea: Iceland from Surtsey, 63.3° N, to Kolbeinsey, 67.1° N, with 12
// nautical miles; Alaska from Amatignak Island in the Aleutians, 51.2° N, to Point
// Barrow, 71.4° N, with its state waters, 3 nautical miles;
// Finland 59.5–70.1° N, 19.1–31.6° E; Norway from Lindesnes,
// 58.0° N, to Rossøya in Svalbard, 80.8° N; Canada from 60° N to Cape Columbia,
// 83.1° N; the United Kingdom from the 59.9° N cut to Muckle Flugga,
// 60.86° N, and from Foula, 2.1° W, to Out Skerries, 0.7° W, each with
// 12 nautical miles of sea (0.2° of latitude, 0.4° of longitude).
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

/// When the next Badí‘ day begins in the evening of `y-m-d` at `location`.
fn begins(location: Location, y: i32, m: u32, d: u32) -> DateTime<Tz> {
    location
        .sunset(NaiveDate::from_ymd_opt(y, m, d).unwrap())
        .unwrap()
}

/// `hour`:00 on the clock at `location` on `y-m-d`.
fn clock(location: Location, y: i32, m: u32, d: u32, hour: u32) -> DateTime<Tz> {
    location
        .time_zone()
        .with_ymd_and_hms(y, m, d, hour, 0, 0)
        .unwrap()
}

/// The solar noon kept at `location` on the Badí‘ date that ends on `y-m-d`.
fn noon(location: Location, y: i32, m: u32, d: u32) -> DateTime<Tz> {
    NaiveBadiDate::try_from(NaiveDate::from_ymd_opt(y, m, d).unwrap())
        .unwrap()
        .solar_noon(location)
        .unwrap()
        .datetime()
}

// The kept noon by each rule (each region's rule on `ClockRegion`). Finland:
// the morning ends at 12:00 in winter time, 13:00 in summer time; during
// ‘Alá the real noon, as badiDate gives it. Norway: the noon prayer from
// 12:00, 13:00 in summer time. Alaska: 12:00 standard time, as badiDate.
// Canada sets no noon, nor does any rule elsewhere beyond 60°: 12:00 on the
// clock, as badiDate. Shetland keeps the real sun.
#[test]
fn noon_by_each_rule() {
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    assert_eq!(
        noon(helsinki, 2026, 12, 21),
        clock(helsinki, 2026, 12, 21, 12)
    );
    assert_eq!(
        noon(helsinki, 2026, 6, 21),
        clock(helsinki, 2026, 6, 21, 13)
    );
    let ala_9 = noon(helsinki, 2027, 3, 10);
    assert!(is_real(ala_9), "{ala_9}");
    assert_eq!(
        ala_9,
        helsinki
            .real_solar_noon(NaiveDate::from_ymd_opt(2027, 3, 10).unwrap())
            .unwrap()
    );
    let oslo = location(59.9139, 10.7522, Europe::Oslo);
    assert_eq!(noon(oslo, 2026, 12, 21), clock(oslo, 2026, 12, 21, 12));
    assert_eq!(noon(oslo, 2026, 6, 21), clock(oslo, 2026, 6, 21, 13));
    // Norway's rule is for all of Norway: Tromsø, 69.6° N, too.
    let tromso = location(69.6492, 18.9553, Europe::Oslo);
    assert_eq!(noon(tromso, 2026, 6, 21), clock(tromso, 2026, 6, 21, 13));
    let yellowknife = location(62.454, -114.3718, America::Edmonton);
    for (m, d) in [(6, 21), (12, 21)] {
        assert_eq!(
            noon(yellowknife, 2026, m, d),
            clock(yellowknife, 2026, m, d, 12)
        );
    }
    let anchorage = location(61.2181, -149.9003, America::Anchorage);
    assert_eq!(
        noon(anchorage, 2026, 6, 21),
        clock(anchorage, 2026, 6, 21, 13)
    );
    let nuuk = location(64.18, -51.72, America::Nuuk);
    assert_eq!(noon(nuuk, 2026, 6, 21), clock(nuuk, 2026, 6, 21, 12));
    let lerwick = location(60.155, -1.145, Europe::London);
    let real = lerwick
        .real_solar_noon(NaiveDate::from_ymd_opt(2026, 6, 21).unwrap())
        .unwrap();
    assert!(is_real(real));
    assert_eq!(noon(lerwick, 2026, 6, 21), real);
}

/// A real sunset or sunrise: never exactly on the hour.
fn is_real(moment: DateTime<Tz>) -> bool {
    moment.minute() != 0 || moment.second() != 0 || moment.nanosecond() != 0
}

// Finland around the Fast: 18:00 standard time (19:00 in summer), except
// that every sunset that begins or ends a day of ‘Alá is the real one, and
// so is each sunrise of ‘Alá. In 183 BE Ayyám-i-Há ends on 1 March 2027,
// ‘Alá runs 2–20 March, and Naw-Rúz 184 is 21 March (World Centre table);
// 182 BE has 5 days of Ayyám-i-Há, 25 February to 1 March 2026. The real
// sunrise in Helsinki on 10 March 2027 is 06:53 (US Naval Observatory,
// rounded to the minute).
#[test]
fn finland_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    assert_eq!(
        begins(helsinki, 2026, 6, 21),
        clock(helsinki, 2026, 6, 21, 19)
    );
    assert_eq!(
        begins(helsinki, 2026, 12, 21),
        clock(helsinki, 2026, 12, 21, 18)
    );
    // The 5th day of Ayyám-i-Há 182 begins at 18:00; the Fast at sunset.
    assert_eq!(
        begins(helsinki, 2026, 2, 28),
        clock(helsinki, 2026, 2, 28, 18)
    );
    assert!(is_real(begins(helsinki, 2026, 3, 1)));
    assert_eq!(
        begins(helsinki, 2027, 2, 28),
        clock(helsinki, 2027, 2, 28, 18)
    );
    for (m, d) in [(3, 1), (3, 2), (3, 20)] {
        assert!(is_real(begins(helsinki, 2027, m, d)), "{m}-{d}");
    }
    assert_eq!(
        begins(helsinki, 2027, 3, 21),
        clock(helsinki, 2027, 3, 21, 18)
    );
    let ala_9 = NaiveBadiDate::try_from(NaiveDate::from_ymd_opt(2027, 3, 10).unwrap()).unwrap();
    assert_eq!(ala_9.month(), BadiMonth::Ala);
    let sunrise = ala_9.sunrise(helsinki).unwrap().datetime();
    let usno = Europe::Helsinki
        .with_ymd_and_hms(2027, 3, 10, 6, 53, 0)
        .unwrap();
    assert!((sunrise - usno).abs() <= TimeDelta::minutes(1), "{sunrise}");
}

// Finland's sunrise and noon around the Fast: the real ones on each day of
// ‘Alá only, not on the day before it, whose ending sunset is real, nor on
// Naw-Rúz, whose starting sunset is real. Otherwise 06:00 and 12:00 in
// winter time (the rule on `ClockRegion::Finland`). Days as in
// `finland_around_the_fast`.
#[test]
fn finland_sunrise_and_noon_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    let ending = |m, d| NaiveBadiDate::try_from(NaiveDate::from_ymd_opt(2027, m, d).unwrap());
    for (m, d) in [(3, 1), (3, 21)] {
        let date = ending(m, d).unwrap();
        assert_ne!(date.month(), BadiMonth::Ala);
        assert_eq!(
            date.sunrise(helsinki).unwrap().datetime(),
            clock(helsinki, 2027, m, d, 6)
        );
        assert_eq!(noon(helsinki, 2027, m, d), clock(helsinki, 2027, m, d, 12));
    }
    for (m, d) in [(3, 2), (3, 20)] {
        let date = ending(m, d).unwrap();
        assert_eq!(date.month(), BadiMonth::Ala);
        let sunrise = date.sunrise(helsinki).unwrap().datetime();
        assert!(is_real(sunrise), "{sunrise}");
        assert!(is_real(noon(helsinki, 2027, m, d)), "{m}-{d}");
    }
}
