// "When a day begins" in docs/design.md: where a national rule sets a clock
// time, the Badí‘ day begins at it; elsewhere beyond 60° north or south at
// 18:00 on the clock; closer to the equator at sunset.

use badi_date::{Coordinates, Location, get_sunset};
use chrono::{DateTime, NaiveDate, TimeZone, Timelike};
use chrono_tz::{America, Arctic, Atlantic, Europe, Tz};

fn location(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// When the next Badí‘ day begins in the evening of `y-m-d` at `location`.
fn begins(location: Location, y: i32, m: u32, d: u32) -> DateTime<Tz> {
    get_sunset(location, NaiveDate::from_ymd_opt(y, m, d).unwrap()).unwrap()
}

/// `hour`:00 on the clock at `location` on `y-m-d`.
fn clock(location: Location, y: i32, m: u32, d: u32, hour: u32) -> DateTime<Tz> {
    location
        .time_zone()
        .with_ymd_and_hms(y, m, d, hour, 0, 0)
        .unwrap()
}

/// A real sunset: never exactly on the hour.
fn is_sunset(moment: DateTime<Tz>) -> bool {
    moment.minute() != 0 || moment.second() != 0 || moment.nanosecond() != 0
}

// Alaska has no ruling found: beyond 60° 18:00 on the clock, summer and
// winter; Juneau, below 60°, at sunset.
#[test]
fn alaska() {
    let fairbanks = location(64.8378, -147.7164, America::Anchorage);
    let anchorage = location(61.2181, -149.9003, America::Anchorage);
    let juneau = location(58.3019, -134.4197, America::Juneau);
    assert_eq!(
        begins(fairbanks, 2026, 6, 21),
        clock(fairbanks, 2026, 6, 21, 18)
    );
    assert_eq!(
        begins(fairbanks, 2026, 12, 21),
        clock(fairbanks, 2026, 12, 21, 18)
    );
    assert_eq!(
        begins(anchorage, 2026, 6, 21),
        clock(anchorage, 2026, 6, 21, 18)
    );
    assert!(is_sunset(begins(juneau, 2026, 6, 21)));
    assert!(is_sunset(begins(juneau, 2026, 12, 21)));
}

// Canada north of 60°: 18:00 on the clock.
#[test]
fn canada() {
    let whitehorse = location(60.7212, -135.0568, America::Whitehorse);
    let yellowknife = location(62.4540, -114.3718, America::Yellowknife);
    let edmonton = location(53.5461, -113.4938, America::Edmonton);
    assert_eq!(
        begins(whitehorse, 2026, 6, 21),
        clock(whitehorse, 2026, 6, 21, 18)
    );
    assert_eq!(
        begins(yellowknife, 2026, 6, 21),
        clock(yellowknife, 2026, 6, 21, 18)
    );
    assert!(is_sunset(begins(edmonton, 2026, 6, 21)));
}

#[test]
fn iceland() {
    let reykjavik = location(64.1466, -21.9426, Atlantic::Reykjavik);
    assert_eq!(
        begins(reykjavik, 2026, 6, 21),
        clock(reykjavik, 2026, 6, 21, 18)
    );
    assert_eq!(
        begins(reykjavik, 2026, 12, 21),
        clock(reykjavik, 2026, 12, 21, 18)
    );
}

// Norway, Svalbard included: 18:00 on the clock, summer and winter.
#[test]
fn norway() {
    let oslo = location(59.9139, 10.7522, Europe::Oslo);
    let tromso = location(69.6492, 18.9553, Europe::Oslo);
    let longyearbyen = location(78.2232, 15.6267, Arctic::Longyearbyen);
    assert_eq!(begins(oslo, 2026, 6, 21), clock(oslo, 2026, 6, 21, 18));
    assert_eq!(begins(oslo, 2026, 12, 21), clock(oslo, 2026, 12, 21, 18));
    assert_eq!(begins(tromso, 2026, 6, 21), clock(tromso, 2026, 6, 21, 18));
    assert_eq!(
        begins(longyearbyen, 2026, 6, 21),
        clock(longyearbyen, 2026, 6, 21, 18)
    );
}

// Sweden: 18:00 in Norrland only.
#[test]
fn sweden() {
    let umea = location(63.8258, 20.2630, Europe::Stockholm);
    let stockholm = location(59.3293, 18.0686, Europe::Stockholm);
    assert_eq!(begins(umea, 2026, 6, 21), clock(umea, 2026, 6, 21, 18));
    assert!(is_sunset(begins(stockholm, 2026, 6, 21)));
}

// Finland: 18:00 standard time, so 19:00 in summer, except that every
// sunset that begins or ends a day of ‘Alá is the real one. In 183 BE
// Ayyám-i-Há ends on 1 March 2027, ‘Alá runs 2–20 March, and Naw-Rúz 184
// is 21 March (World Centre table).
#[test]
fn finland() {
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    assert_eq!(
        begins(helsinki, 2026, 6, 21),
        clock(helsinki, 2026, 6, 21, 19)
    );
    assert_eq!(
        begins(helsinki, 2026, 12, 21),
        clock(helsinki, 2026, 12, 21, 18)
    );
    assert_eq!(
        begins(helsinki, 2027, 2, 28),
        clock(helsinki, 2027, 2, 28, 18)
    );
    // 182 BE has 5 days of Ayyám-i-Há, 25 February to 1 March 2026
    // (World Centre table): the 5th begins at 18:00, the Fast at sunset.
    assert_eq!(
        begins(helsinki, 2026, 2, 28),
        clock(helsinki, 2026, 2, 28, 18)
    );
    assert!(is_sunset(begins(helsinki, 2026, 3, 1)));
    assert!(is_sunset(begins(helsinki, 2027, 3, 1)));
    assert!(is_sunset(begins(helsinki, 2027, 3, 2)));
    assert!(is_sunset(begins(helsinki, 2027, 3, 20)));
    assert_eq!(
        begins(helsinki, 2027, 3, 21),
        clock(helsinki, 2027, 3, 21, 18)
    );
}

// Outside the regions, beyond 60° north or south: 18:00 on the clock,
// every day, whether or not the sun sets.
#[test]
fn elsewhere_beyond_60_degrees() {
    let murmansk = location(68.9585, 33.0827, Europe::Moscow);
    let antarctic_coast = location(-67.0, 14.0, Tz::UTC);
    for (m, d) in [(3, 20), (6, 21)] {
        assert_eq!(
            begins(murmansk, 2026, m, d),
            clock(murmansk, 2026, m, d, 18)
        );
        assert_eq!(
            begins(antarctic_coast, 2026, m, d),
            clock(antarctic_coast, 2026, m, d, 18)
        );
    }
}

// The South Pole (Amundsen–Scott station keeps New Zealand time): 18:00
// in the polar day and the polar night.
#[test]
fn south_pole() {
    let pole = location(-90.0, 0.0, chrono_tz::Antarctica::McMurdo);
    for (m, d) in [(3, 20), (6, 21), (12, 21)] {
        assert_eq!(begins(pole, 2026, m, d), clock(pole, 2026, m, d, 18));
    }
}

// 60° itself, and anything closer to the equator, uses sunset. Off
// southern Greenland, outside the regions, and in the Southern Ocean.
#[test]
fn line_at_60_degrees() {
    let north = |latitude| location(latitude, -45.0, America::Nuuk);
    let south = |latitude| location(latitude, -45.0, Tz::UTC);
    assert!(is_sunset(begins(north(60.0), 2026, 3, 20)));
    assert!(is_sunset(begins(south(-60.0), 2026, 3, 20)));
    let beyond_north = north(60.01);
    assert_eq!(
        begins(beyond_north, 2026, 3, 20),
        clock(beyond_north, 2026, 3, 20, 18)
    );
    let beyond_south = south(-60.01);
    assert_eq!(
        begins(beyond_south, 2026, 3, 20),
        clock(beyond_south, 2026, 3, 20, 18)
    );
}
