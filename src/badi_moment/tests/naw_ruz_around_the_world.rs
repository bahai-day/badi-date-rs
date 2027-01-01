//! Naw-Rúz 183 at locations on very different clocks. The World Centre table
//! gives Naw-Rúz 183 as 21 March 2026, so it begins at sunset on 20 March at
//! each location.

use crate::{
    BadiDate, BadiMoment, BadiMonth, Location,
    test_support::{location, moment, near_usno},
};

fn naw_ruz() -> BadiDate {
    BadiDate::new(183, BadiMonth::Baha, 1).unwrap()
}

fn ala_19() -> BadiDate {
    BadiDate::new(182, BadiMonth::Ala, 19).unwrap()
}

/// Each location, and the US Naval Observatory's sunset there on 20 March
/// 2026, on its clock.
fn locations() -> [(&'static str, Location, &'static str); 5] {
    [
        (
            "Ṭihrán",
            location(35.6892, 51.389, jiff::tz::get!("Asia/Tehran")),
            "2026-03-20T18:16+03:30",
        ),
        (
            "Littleton",
            location(39.613319, -105.016647, jiff::tz::get!("America/Denver")),
            "2026-03-20T19:12-06:00",
        ),
        (
            "Sydney",
            location(-33.8688, 151.2093, jiff::tz::get!("Australia/Sydney")),
            "2026-03-20T19:07+11:00",
        ),
        (
            "Quito",
            location(-0.1807, -78.4678, jiff::tz::get!("America/Guayaquil")),
            "2026-03-20T18:24-05:00",
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, jiff::tz::get!("Pacific/Kiritimati")),
            "2026-03-20T18:41+14:00",
        ),
    ]
}

// Naw-Rúz begins at each location's own sunset on 20 March.
#[test]
fn naw_ruz_begins_at_each_places_sunset() {
    for (name, location, usno) in locations() {
        let start = naw_ruz().start(&location);
        assert_eq!(
            start.zoned_date_time().date().to_string(),
            "2026-03-20",
            "{name}"
        );
        near_usno(start.zoned_date_time().timestamp(), usno);
    }
}

// One moment is Naw-Rúz where the sun has set and still 19 ‘Alá’ where it
// has not: worked out from each location's clock and the sunsets above.
#[test]
fn one_moment_at_five_places() {
    let check = |text: &str, places: &[&Location], expected: BadiDate| {
        for place in places {
            let found = BadiMoment::at(moment(text), place).unwrap();
            assert_eq!(found.badi_date(), expected, "{text} {place:?}");
        }
    };
    let [tehran, littleton, sydney, quito, kiritimati] =
        &locations().map(|(_, location, _)| location);

    // 05:00 UTC: 19:00 on 20 March in Kiritimati, after its sunset; 08:30
    // in Ṭihrán; 16:00 in Sydney; 23:00 the night before in Littleton and
    // midnight in Quito.
    let first = "2026-03-20T05:00:00Z";
    check(first, &[kiritimati], naw_ruz());
    check(first, &[tehran, sydney, littleton, quito], ala_19());

    // Around Ṭihrán's sunset: 18:15 is still 19 ‘Alá’, 18:17 Naw-Rúz.
    check("2026-03-20T14:45:00Z", &[tehran], ala_19());
    check("2026-03-20T14:47:00Z", &[tehran], naw_ruz());

    // 15:00 UTC: 18:30 in Ṭihrán, 02:00 on 21 March in Sydney, 05:00 on
    // 21 March in Kiritimati: Naw-Rúz. 09:00 in Littleton, 10:00 in Quito:
    // still 19 ‘Alá’.
    let second = "2026-03-20T15:00:00Z";
    check(second, &[tehran, sydney, kiritimati], naw_ruz());
    check(second, &[littleton, quito], ala_19());

    // 02:00 UTC on 21 March: 20:00 on 20 March in Littleton, 21:00 in
    // Quito, both after sunset: Naw-Rúz everywhere.
    check(
        "2026-03-21T02:00:00Z",
        &[tehran, sydney, kiritimati, littleton, quito],
        naw_ruz(),
    );
}
