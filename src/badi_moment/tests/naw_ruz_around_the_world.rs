use crate::test_support::{DateTestExt as _, TimeTestExt as _, TimeZoneTestExt as _};
use jiff::{SignedDuration, Timestamp, civil::Time};
// Naw-Rúz 183 at locations on very different clocks. The World Centre table
// gives Naw-Rúz 183 as 21 March 2026, so it begins at sunset on 20 March at
// each location. The sunsets are the US Naval Observatory's for 20 March 2026,
// rounded to the minute (aa.usno.navy.mil/api/rstt/oneday, with each
// location's coordinates and clock offset):
//
// | Location   | Clock offset | USNO sunset |
// |------------|--------------|-------------|
// | Ṭihrán     | +03:30       | 18:16       |
// | Littleton  | −06:00 (DST) | 19:12       |
// | Australia/Sydney     | +11:00 (DST) | 19:07       |
// | Quito      | −05:00       | 18:24       |
// | Kiritimati | +14:00       | 18:41       |

use crate::{BadiDate, BadiMoment, BadiMonth, Location};

use crate::test_support::location;

fn naw_ruz() -> BadiDate {
    BadiDate::new(183, BadiMonth::Baha, 1).unwrap()
}

fn ala_19() -> BadiDate {
    BadiDate::new(182, BadiMonth::Ala, 19).unwrap()
}

fn locations() -> [(&'static str, Location, &'static str); 5] {
    [
        (
            "Ṭihrán",
            location(35.6892, 51.389, jiff::tz::get!("Asia/Tehran")),
            "18:16",
        ),
        (
            "Littleton",
            location(39.613319, -105.016647, jiff::tz::get!("America/Denver")),
            "19:12",
        ),
        (
            "Sydney",
            location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney")),
            "19:07",
        ),
        (
            "Quito",
            location(-0.1807, -78.4678, jiff::tz::get!("America/Guayaquil")),
            "18:24",
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati")),
            "18:41",
        ),
    ]
}

// Naw-Rúz begins at each location's own sunset on 20 March.
#[test]
fn naw_ruz_begins_at_each_places_sunset() {
    for (name, location, usno) in locations() {
        let start = naw_ruz()
            .start(location.clone())
            .unwrap()
            .zoned()
            .timestamp();
        let zoned = start.to_zoned_datetime(location.time_zone().clone());
        assert_eq!(zoned.date().to_string(), "2026-03-20", "{name}");
        let usno = zoned
            .date()
            .and_time(Time::parse_from_str(usno, "%H:%M").unwrap());
        let off = zoned.datetime().duration_since(usno).abs();
        assert!(
            off <= SignedDuration::from_secs(60),
            "{name}: {start}, USNO {usno}"
        );
    }
}

fn utc(d: u32, h: u32, mi: u32) -> Timestamp {
    jiff::tz::TimeZone::UTC
        .at_ymd_hms(2026, 3, d, h, mi, 0)
        .unwrap()
}

// One moment is Naw-Rúz where the sun has set and still 19 ‘Alá’ where it
// has not: worked out from each location's clock and the sunsets above.
#[test]
fn one_moment_at_five_places() {
    let at = |moment: Timestamp, location: Location| {
        BadiMoment::at(moment, location.clone()).unwrap().date()
    };
    let [tehran, littleton, sydney, quito, kiritimati] =
        locations().map(|(_, location, _)| location);

    // 05:00 UTC: 19:00 on 20 March in Kiritimati, after its sunset; 08:30
    // in Ṭihrán; 16:00 in Australia/Sydney; 23:00 the night before in Littleton and
    // Quito.
    let first = utc(20, 5, 0);
    assert_eq!(at(first, kiritimati.clone()), naw_ruz());
    for location in [
        tehran.clone(),
        sydney.clone(),
        littleton.clone(),
        quito.clone(),
    ] {
        assert_eq!(at(first, location.clone()), ala_19(), "{location:?}");
    }

    // Around Ṭihrán's sunset: 18:15 is still 19 ‘Alá’, 18:17 Naw-Rúz.
    assert_eq!(at(utc(20, 14, 45), tehran.clone()), ala_19());
    assert_eq!(at(utc(20, 14, 47), tehran.clone()), naw_ruz());

    // 15:00 UTC: 18:30 in Ṭihrán, 02:00 on 21 March in Australia/Sydney, 05:00 on
    // 21 March in Kiritimati: Naw-Rúz. 09:00 in Littleton, 10:00 in Quito:
    // still 19 ‘Alá’.
    let second = utc(20, 15, 0);
    for location in [tehran.clone(), sydney.clone(), kiritimati.clone()] {
        assert_eq!(at(second, location.clone()), naw_ruz(), "{location:?}");
    }
    for location in [littleton.clone(), quito.clone()] {
        assert_eq!(at(second, location.clone()), ala_19(), "{location:?}");
    }

    // 02:00 UTC on 21 March: 20:00 on 20 March in Littleton, 21:00 in
    // Quito, both after sunset: Naw-Rúz everywhere.
    let third = utc(21, 2, 0);
    for location in [tehran, sydney, kiritimati, littleton, quito] {
        assert_eq!(at(third, location.clone()), naw_ruz(), "{location:?}");
    }
}
