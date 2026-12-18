// Naw-Rúz 183 at places on very different clocks. The World Centre table
// gives Naw-Rúz 183 as 21 March 2026, so it begins at sunset on 20 March at
// each place. The sunsets are the US Naval Observatory's for 20 March 2026,
// rounded to the minute (aa.usno.navy.mil/api/rstt/oneday, with each
// place's coordinates and clock offset):
//
// | Place      | Clock offset | USNO sunset |
// |------------|--------------|-------------|
// | Ṭihrán     | +03:30       | 18:16       |
// | Littleton  | −06:00 (DST) | 19:12       |
// | Sydney     | +11:00 (DST) | 19:07       |
// | Quito      | −05:00       | 18:24       |
// | Kiritimati | +14:00       | 18:41       |

use badi_date::{BadiDateTime, BadiMonth, Location, NaiveBadiDate};
use chrono::{DateTime, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::{America, Asia, Australia, Pacific};

mod common;
use common::place;

fn naw_ruz() -> NaiveBadiDate {
    NaiveBadiDate::new(183, BadiMonth::Month(1), 1).unwrap()
}

fn ala_19() -> NaiveBadiDate {
    NaiveBadiDate::new(182, BadiMonth::Month(19), 19).unwrap()
}

fn places() -> [(&'static str, Location, &'static str); 5] {
    [
        ("Ṭihrán", place(35.6892, 51.389, Asia::Tehran), "18:16"),
        (
            "Littleton",
            place(39.613319, -105.016647, America::Denver),
            "19:12",
        ),
        (
            "Sydney",
            place(-33.8688, 151.2093, Australia::Sydney),
            "19:07",
        ),
        (
            "Quito",
            place(-0.1807, -78.4678, America::Guayaquil),
            "18:24",
        ),
        (
            "Kiritimati",
            place(1.8721, -157.4278, Pacific::Kiritimati),
            "18:41",
        ),
    ]
}

// Naw-Rúz begins at each place's own sunset on 20 March.
#[test]
fn naw_ruz_begins_at_each_places_sunset() {
    for (name, location, usno) in places() {
        let start = naw_ruz().start(&location).unwrap().datetime();
        assert_eq!(start.date_naive().to_string(), "2026-03-20", "{name}");
        let usno = start
            .date_naive()
            .and_time(NaiveTime::parse_from_str(usno, "%H:%M").unwrap());
        let off = (start.naive_local() - usno).abs();
        assert!(
            off <= TimeDelta::seconds(60),
            "{name}: {start}, USNO {usno}"
        );
    }
}

fn utc(d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, d, h, mi, 0).unwrap()
}

// One moment is Naw-Rúz where the sun has set and still 19 ‘Alá’ where it
// has not: worked out from each place's clock and the sunsets above.
#[test]
fn one_moment_at_five_places() {
    let at = |moment: DateTime<Utc>, location: &Location| {
        BadiDateTime::from_datetime(&moment, location)
            .unwrap()
            .date()
    };
    let [tehran, littleton, sydney, quito, kiritimati] = places().map(|(_, location, _)| location);

    // 05:00 UTC: 19:00 on 20 March in Kiritimati, after its sunset; 08:30
    // in Ṭihrán; 16:00 in Sydney; 23:00 the night before in Littleton and
    // Quito.
    let first = utc(20, 5, 0);
    assert_eq!(at(first, &kiritimati), naw_ruz());
    for location in [&tehran, &sydney, &littleton, &quito] {
        assert_eq!(at(first, location), ala_19(), "{location:?}");
    }

    // Around Ṭihrán's sunset: 18:15 is still 19 ‘Alá’, 18:17 Naw-Rúz.
    assert_eq!(at(utc(20, 14, 45), &tehran), ala_19());
    assert_eq!(at(utc(20, 14, 47), &tehran), naw_ruz());

    // 15:00 UTC: 18:30 in Ṭihrán, 02:00 on 21 March in Sydney, 05:00 on
    // 21 March in Kiritimati: Naw-Rúz. 09:00 in Littleton, 10:00 in Quito:
    // still 19 ‘Alá’.
    let second = utc(20, 15, 0);
    for location in [&tehran, &sydney, &kiritimati] {
        assert_eq!(at(second, location), naw_ruz(), "{location:?}");
    }
    for location in [&littleton, &quito] {
        assert_eq!(at(second, location), ala_19(), "{location:?}");
    }

    // 02:00 UTC on 21 March: 20:00 on 20 March in Littleton, 21:00 in
    // Quito, both after sunset: Naw-Rúz everywhere.
    let third = utc(21, 2, 0);
    for location in [&tehran, &sydney, &kiritimati, &littleton, &quito] {
        assert_eq!(at(third, location), naw_ruz(), "{location:?}");
    }
}
