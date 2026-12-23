//! The clock regions and their rules ("Clock times in the far north and
//! south" in `docs/design.md`).

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Timelike};
use chrono_tz::{Europe, Tz};

use super::{ClockRegion, REGIONS, unpack};
use crate::{BadiDateLike, BadiMonth, Location, NaiveBadiDate, test_support::location};

mod borders;

// The four regions are read, each within its country's extent with its
// sea: Finland 59.5–70.1° N, 19.1–31.6° E; Norway from Lindesnes,
// 58.0° N, to the 60.1° N cut; Canada from 60° N to Cape Columbia,
// 83.1° N; the United Kingdom from the 59.9° N cut to Muckle Flugga,
// 60.86° N, and from Foula, 2.1° W, to Out Skerries, 0.7° W, each with
// 12 nautical miles of sea (0.2° of latitude, 0.4° of longitude).
#[test]
fn regions_are_read() {
    let regions = &*REGIONS;
    let names: Vec<ClockRegion> = regions.iter().map(|region| region.region).collect();
    assert_eq!(
        names,
        [
            ClockRegion::Finland,
            ClockRegion::Norway,
            ClockRegion::Canada,
            ClockRegion::UnitedKingdom,
        ]
    );
    let near = |a: f64, b: f64| (a - b).abs() < 0.5;
    for region in regions {
        assert!(!region.polygons.is_empty());
        let [west, south, east, north] = region.bounds.0;
        let (s, n) = match region.region {
            ClockRegion::Finland => {
                assert!(near(west, 19.1) && near(east, 31.6), "{west} {east}");
                (59.5, 70.1)
            }
            ClockRegion::Norway => (58.0, 60.1),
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

// `ClockRegion::ALL` lists every region in the shapes file, and no other.
#[test]
fn all_lists_every_region_in_the_shapes() {
    let read: Vec<ClockRegion> = REGIONS.iter().map(|region| region.region).collect();
    assert_eq!(ClockRegion::ALL.len(), read.len());
    for region in &read {
        assert!(ClockRegion::ALL.contains(region), "{region:?}");
    }
}

// A file cut short, a region the crate does not know, a number too long
// to read, or a negative count is an error, never a panic.
#[test]
fn a_bad_file_is_an_error() {
    let bytes = include_bytes!("../clock_regions.bin");
    for length in [1, 5, 100, bytes.len() / 2, bytes.len() - 1] {
        assert_eq!(
            unpack(&bytes[..length]).err(),
            Some("the regions end too soon".to_string()),
            "{length}"
        );
    }
    assert!(unpack(&[0xFF; 20]).is_err());
    assert_eq!(
        unpack(b"\x06Sweden").err(),
        Some("unknown region Sweden".to_string())
    );
    // Ten bytes that each say "more follows": past 64 bits.
    let mut too_long = b"\x06Canada".to_vec();
    too_long.extend([0x80; 10]);
    assert_eq!(
        unpack(&too_long).err(),
        Some("a number in the regions is too long".to_string())
    );
    // Zigzag 1 is −1.
    assert_eq!(
        unpack(b"\x06Canada\x01").err(),
        Some("a count of -1 in the regions".to_string())
    );
}

// Unpacking every region, once, at the first lookup: about 0.3 ms
// optimized, under 20 ms in a debug build.
#[test]
fn regions_unpack_quickly() {
    let bytes = include_bytes!("../clock_regions.bin");
    let start = std::time::Instant::now();
    let regions = unpack(bytes).unwrap();
    let elapsed = start.elapsed();
    println!("unpacked {} regions in {elapsed:?}", regions.len());
    assert!(elapsed.as_millis() < 100, "{elapsed:?}");
}

/// When the next Badí‘ day begins in the evening of `y-m-d` at `location`.
fn begins(location: Location, y: i32, m: u32, d: u32) -> DateTime<Tz> {
    location
        .day_end(NaiveDate::from_ymd_opt(y, m, d).unwrap())
        .unwrap()
}

/// `hour`:00 on the clock at `location` on `y-m-d`.
fn clock(location: Location, y: i32, m: u32, d: u32, hour: u32) -> DateTime<Tz> {
    location
        .time_zone()
        .with_ymd_and_hms(y, m, d, hour, 0, 0)
        .unwrap()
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
