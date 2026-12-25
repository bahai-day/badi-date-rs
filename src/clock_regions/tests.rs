use crate::test_support::{DateTestExt as _, TimeZoneTestExt as _, TimestampTestExt as _};
use jiff::{SignedDuration, Timestamp, civil::Date};
// The clock regions and their rules ("Clock times in the far north and
// south" in `docs/design.md`).

use super::{ClockRegion, REGIONS};
use crate::{BadiDate, BadiDateLike, BadiMonth, Coordinates, Location, test_support::location};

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
            "{point}"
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
    for edge in ring.windows(2) {
        let ((y0, x0), (y1, x1)) = (degrees(edge[0]), degrees(edge[1]));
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
// Europe/Helsinki in Finland, Tromsø in Norway, America/Anchorage in Alaska, Yellowknife
// in Canada, Lerwick in Shetland, Reykjavík in Iceland; Europe/Stockholm in none.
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
    ];
    for ([latitude, longitude], expected) in places {
        let point = Coordinates::new(latitude, longitude).unwrap();
        for region in ClockRegion::ALL {
            let inside = region
                .polygons()
                .iter()
                .any(|ring| winds_around(ring, point));
            assert_eq!(inside, expected == Some(*region), "{point} {region:?}");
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

/// When the next Badí‘ day begins in the evening of `y-m-d` at `location`.
fn begins(location: Location, y: i32, m: u32, d: u32) -> Timestamp {
    location
        .sunset(Date::from_ymd_opt(y, m, d).unwrap())
        .unwrap()
        .timestamp()
}

/// `hour`:00 on the clock at `location` on `y-m-d`.
fn clock(location: Location, y: i32, m: u32, d: u32, hour: u32) -> Timestamp {
    location
        .time_zone()
        .at_ymd_hms(y, m, d, hour, 0, 0)
        .unwrap()
}

/// The solar noon kept at `location` on the Badí‘ date that ends on `y-m-d`.
fn noon(location: Location, y: i32, m: u32, d: u32) -> Timestamp {
    BadiDate::try_from(Date::from_ymd_opt(y, m, d).unwrap())
        .unwrap()
        .solar_noon(location.clone())
        .unwrap()
        .zoned()
        .timestamp()
}

// The kept noon by each rule (each region's rule on `ClockRegion`). Finland:
// the morning ends at 12:00 in winter time, 13:00 in summer time; during
// ‘Alá the real noon, as badiDate gives it. Norway: the noon prayer from
// 12:00, 13:00 in summer time. Alaska: 12:00 standard time, as badiDate.
// Canada sets no noon, nor does any rule elsewhere beyond 60°: 12:00 on the
// clock, as badiDate. Shetland keeps the real sun.
#[test]
fn noon_by_each_rule() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    assert_eq!(
        noon(helsinki.clone(), 2026, 12, 21),
        clock(helsinki.clone(), 2026, 12, 21, 12)
    );
    assert_eq!(
        noon(helsinki.clone(), 2026, 6, 21),
        clock(helsinki.clone(), 2026, 6, 21, 13)
    );
    let ala_9 = noon(helsinki.clone(), 2027, 3, 10);
    assert!(is_real(ala_9), "{ala_9}");
    assert_eq!(
        ala_9,
        helsinki
            .real_solar_noon(Date::from_ymd_opt(2027, 3, 10).unwrap())
            .unwrap()
            .timestamp()
    );
    let oslo = location(59.9139, 10.7522, jiff::tz::get!("Europe/Oslo"));
    assert_eq!(
        noon(oslo.clone(), 2026, 12, 21),
        clock(oslo.clone(), 2026, 12, 21, 12)
    );
    assert_eq!(
        noon(oslo.clone(), 2026, 6, 21),
        clock(oslo.clone(), 2026, 6, 21, 13)
    );
    // Norway's rule is for all of Norway: Tromsø, 69.6° N, too.
    let tromso = location(69.6492, 18.9553, jiff::tz::get!("Europe/Oslo"));
    assert_eq!(
        noon(tromso.clone(), 2026, 6, 21),
        clock(tromso.clone(), 2026, 6, 21, 13)
    );
    let yellowknife = location(62.454, -114.3718, jiff::tz::get!("America/Edmonton"));
    for (m, d) in [(6, 21), (12, 21)] {
        assert_eq!(
            noon(yellowknife.clone(), 2026, m, d),
            clock(yellowknife.clone(), 2026, m, d, 12)
        );
    }
    let anchorage = location(61.2181, -149.9003, jiff::tz::get!("America/Anchorage"));
    assert_eq!(
        noon(anchorage.clone(), 2026, 6, 21),
        clock(anchorage.clone(), 2026, 6, 21, 13)
    );
    let nuuk = location(64.18, -51.72, jiff::tz::get!("America/Nuuk"));
    assert_eq!(
        noon(nuuk.clone(), 2026, 6, 21),
        clock(nuuk.clone(), 2026, 6, 21, 12)
    );
    let lerwick = location(60.155, -1.145, jiff::tz::get!("Europe/London"));
    let real = lerwick
        .real_solar_noon(Date::from_ymd_opt(2026, 6, 21).unwrap())
        .unwrap();
    assert!(is_real(real.timestamp()));
    assert_eq!(noon(lerwick.clone(), 2026, 6, 21), real.timestamp());
}

/// A real sunset or sunrise: never exactly on the hour.
fn is_real(moment: Timestamp) -> bool {
    moment.time().minute() != 0 || moment.second() != 0 || moment.nanosecond() != 0
}

// Finland around the Fast: 18:00 standard time (19:00 in summer), except
// that every sunset that begins or ends a day of ‘Alá is the real one, and
// so is each sunrise of ‘Alá. In 183 BE Ayyám-i-Há ends on 1 March 2027,
// ‘Alá runs 2–20 March, and Naw-Rúz 184 is 21 March (World Centre table);
// 182 BE has 5 days of Ayyám-i-Há, 25 February to 1 March 2026. The real
// sunrise in Europe/Helsinki on 10 March 2027 is 06:53 (US Naval Observatory,
// rounded to the minute).
#[test]
fn finland_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    assert_eq!(
        begins(helsinki.clone(), 2026, 6, 21),
        clock(helsinki.clone(), 2026, 6, 21, 19)
    );
    assert_eq!(
        begins(helsinki.clone(), 2026, 12, 21),
        clock(helsinki.clone(), 2026, 12, 21, 18)
    );
    // The 5th day of Ayyám-i-Há 182 begins at 18:00; the Fast at sunset.
    assert_eq!(
        begins(helsinki.clone(), 2026, 2, 28),
        clock(helsinki.clone(), 2026, 2, 28, 18)
    );
    assert!(is_real(begins(helsinki.clone(), 2026, 3, 1)));
    assert_eq!(
        begins(helsinki.clone(), 2027, 2, 28),
        clock(helsinki.clone(), 2027, 2, 28, 18)
    );
    for (m, d) in [(3, 1), (3, 2), (3, 20)] {
        assert!(is_real(begins(helsinki.clone(), 2027, m, d)), "{m}-{d}");
    }
    assert_eq!(
        begins(helsinki.clone(), 2027, 3, 21),
        clock(helsinki.clone(), 2027, 3, 21, 18)
    );
    let ala_9 = BadiDate::try_from(Date::from_ymd_opt(2027, 3, 10).unwrap()).unwrap();
    assert_eq!(ala_9.month(), BadiMonth::Ala);
    let sunrise = ala_9.sunrise(helsinki.clone()).unwrap().zoned().timestamp();
    let usno = jiff::tz::get!("Europe/Helsinki")
        .at_ymd_hms(2027, 3, 10, 6, 53, 0)
        .unwrap();
    assert!(
        (sunrise - usno).abs() <= SignedDuration::from_mins(1),
        "{sunrise}"
    );
}

// Finland's sunrise and noon around the Fast: the real ones on each day of
// ‘Alá only, not on the day before it, whose ending sunset is real, nor on
// Naw-Rúz, whose starting sunset is real. Otherwise 06:00 and 12:00 in
// winter time (the rule on `ClockRegion::Finland`). Days as in
// `finland_around_the_fast`.
#[test]
fn finland_sunrise_and_noon_around_the_fast() {
    let helsinki = location(60.1699, 24.9384, jiff::tz::get!("Europe/Helsinki"));
    let ending = |m, d| BadiDate::try_from(Date::from_ymd_opt(2027, m, d).unwrap()).unwrap();
    for (m, d) in [(3, 1), (3, 21)] {
        let date = ending(m, d);
        assert_ne!(date.month(), BadiMonth::Ala);
        assert_eq!(
            date.sunrise(helsinki.clone()).unwrap().zoned().timestamp(),
            clock(helsinki.clone(), 2027, m, d, 6)
        );
        assert_eq!(
            noon(helsinki.clone(), 2027, m, d),
            clock(helsinki.clone(), 2027, m, d, 12)
        );
    }
    for (m, d) in [(3, 2), (3, 20)] {
        let date = ending(m, d);
        assert_eq!(date.month(), BadiMonth::Ala);
        let sunrise = date.sunrise(helsinki.clone()).unwrap().zoned().timestamp();
        assert!(is_real(sunrise), "{sunrise}");
        assert!(is_real(noon(helsinki.clone(), 2027, m, d)), "{m}-{d}");
    }
}
