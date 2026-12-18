//! Locations, seasons and minutes around sunset shared by the sweep tests
//! ("Sweep tests" in docs/design.md).

#![allow(dead_code)]

use badi_date::{BadiDateError, BadiDateTime, Coordinates, Location, NaiveBadiDate};
use chrono::{DateTime, NaiveDate, TimeDelta, Timelike};
use chrono_tz::Tz;

/// One year of the World Centre table (`docs/README.md`): the Gregorian
/// days on which each date ends.
pub struct OfficialYear {
    pub year: u16,
    pub naw_ruz: NaiveDate,
    pub birth_bab: NaiveDate,
    pub birth_bahaullah: NaiveDate,
    pub ayyamiha_start: NaiveDate,
    pub ayyamiha_end: NaiveDate,
}

/// The World Centre table for 172–221 BE.
pub fn official_years() -> Vec<OfficialYear> {
    let mut lines = include_str!("../../docs/bahai-org-dates-172-221.tsv").lines();
    assert_eq!(
        lines.next(),
        Some("year\tnaw_ruz\tbirth_bab\tbirth_bahaullah\tayyamiha_start\tayyamiha_end")
    );
    lines
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let date = |col: usize| cols[col].parse::<NaiveDate>().unwrap();
            OfficialYear {
                year: cols[0].parse().unwrap(),
                naw_ruz: date(1),
                birth_bab: date(2),
                birth_bahaullah: date(3),
                ayyamiha_start: date(4),
                ayyamiha_end: date(5),
            }
        })
        .collect()
}

pub fn location(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Locations and the Gregorian days whose Badí‘ dates are swept.
pub fn cases() -> Vec<(&'static str, Location, &'static str)> {
    use chrono_tz::{America, Asia, Australia, Europe, Pacific};
    let littleton = location(39.613319, -105.016647, America::Denver);
    let sydney = location(-33.8688, 151.2093, Australia::Sydney);
    let ship = location(-55.0, -100.0, chrono_tz::Etc::GMTPlus2);
    let fairbanks = location(64.8378, -147.7164, America::Anchorage);
    let helsinki = location(60.1699, 24.9384, Europe::Helsinki);
    let murmansk = location(68.9585, 33.0827, Europe::Moscow);
    let tromso = location(69.6492, 18.9553, Europe::Oslo);
    let apia = location(-13.8333, -171.7667, Pacific::Apia);
    let santiago = location(-33.4489, -70.6693, America::Santiago);
    let lord_howe = location(-31.5553, 159.0821, Australia::Lord_Howe);
    let troll = location(-72.0117, 2.5350, chrono_tz::Antarctica::Troll);
    let mcmurdo = location(-77.8463, 166.6682, chrono_tz::Antarctica::McMurdo);
    let far_from_zone = location(51.5074, -0.1278, America::Chicago);
    vec![
        // Sunsets getting later, and earlier (the design's examples).
        ("Littleton", littleton, "2026-04-28"),
        ("Littleton", littleton, "2026-09-27"),
        // Daylight saving begins (02:00 skipped) and ends (01:00 repeated).
        ("Littleton", littleton, "2026-03-08"),
        ("Littleton", littleton, "2026-11-01"),
        ("Littleton", littleton, "2026-12-21"),
        ("Ṭihrán", Location::TEHRAN, "2026-03-21"),
        // Southern hemisphere, with its daylight-saving changes.
        ("Sydney", sydney, "2026-04-05"),
        ("Sydney", sydney, "2026-10-04"),
        ("Sydney", sydney, "2026-12-21"),
        (
            "Quito",
            location(-0.1807, -78.4678, America::Guayaquil),
            "2026-06-21",
        ),
        // The sun sets after midnight on the clock: a ship keeping UTC−2.
        ("Ship", ship, "2026-12-21"),
        ("Ship", ship, "2026-12-22"),
        // Clock regions: Alaska at 19:00 in summer, 18:00 in winter;
        // Finland the same, but sunset around ‘Alá (2–20 March 2027);
        // Norway at 18:00.
        ("Fairbanks", fairbanks, "2026-06-22"),
        ("Fairbanks", fairbanks, "2026-12-21"),
        ("Helsinki", helsinki, "2026-06-21"),
        ("Helsinki", helsinki, "2027-03-02"),
        ("Helsinki", helsinki, "2027-03-21"),
        ("Tromsø", tromso, "2026-06-21"),
        ("Tromsø", tromso, "2026-03-20"),
        // Outside the regions beyond 60°: 18:00, with and without a sunset.
        ("Murmansk", murmansk, "2026-03-20"),
        ("Murmansk", murmansk, "2026-06-21"),
        // Far from the zone's meridian: solar noon near 15:00 on the clock;
        // and a zone at UTC+14.
        (
            "Kashgar",
            location(39.4704, 75.9898, Asia::Shanghai),
            "2026-06-21",
        ),
        (
            "Kiritimati",
            location(1.8721, -157.4278, Pacific::Kiritimati),
            "2026-03-20",
        ),
        // Samoa skipped 30 December 2011, going from UTC−10 to UTC+14.
        ("Apia", apia, "2011-12-29"),
        ("Apia", apia, "2011-12-30"),
        ("Apia", apia, "2011-12-31"),
        // Ṭihrán's clocks skipped midnight the night after Naw-Rúz 177.
        ("Ṭihrán", Location::TEHRAN, "2020-03-20"),
        ("Ṭihrán", Location::TEHRAN, "2020-03-21"),
        // Daylight saving at midnight (Santiago), of 30 minutes (Lord Howe
        // Island), and of two hours beyond 60° S (Troll); NZ time beyond
        // 60° S (McMurdo).
        ("Santiago", santiago, "2026-04-05"),
        ("Santiago", santiago, "2026-09-06"),
        ("Lord Howe", lord_howe, "2026-04-05"),
        ("Lord Howe", lord_howe, "2026-10-04"),
        ("Troll", troll, "2026-03-29"),
        ("Troll", troll, "2026-10-25"),
        ("McMurdo", mcmurdo, "2026-04-05"),
        ("McMurdo", mcmurdo, "2026-09-27"),
        // Clock regions where the day begins at 18:00 standard time and
        // 19:00 in daylight saving, on the days the clocks change.
        ("Fairbanks", fairbanks, "2026-03-08"),
        ("Fairbanks", fairbanks, "2026-11-01"),
        ("Helsinki", helsinki, "2026-03-29"),
        ("Helsinki", helsinki, "2026-10-25"),
        // The open Arctic Ocean, on UTC.
        (
            "Arctic Ocean",
            location(85.0, 0.0, chrono_tz::UTC),
            "2026-06-21",
        ),
        (
            "Arctic Ocean",
            location(85.0, 0.0, chrono_tz::UTC),
            "2026-12-21",
        ),
        // A location far from its zone: London on Chicago's clock, where the
        // winter sunset falls before noon on the clock.
        ("London on Chicago time", far_from_zone, "2026-06-21"),
        ("London on Chicago time", far_from_zone, "2026-12-21"),
    ]
}

/// The Badí‘ date that ends on `day`, and its start and end at `location`.
pub fn day_at(location: Location, day: &str) -> (NaiveBadiDate, DateTime<Tz>, DateTime<Tz>) {
    let date = NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let start = date.start(location).unwrap().datetime();
    let end = date.end(location).unwrap().datetime();
    (date, start, end)
}

/// A move of `from` gave `moved` ("Arithmetic" in docs/design.md): on
/// `date`, between its sunsets, as far through it as `from` is through its
/// own date (rounded down to the nanosecond), at the same location.
pub fn assert_moved(
    context: &str,
    from: &BadiDateTime,
    moved: Result<BadiDateTime, BadiDateError>,
    date: &NaiveBadiDate,
) {
    let moved = moved.unwrap_or_else(|error| panic!("{context}: {error}"));
    let location = from.location();
    let start = date.start(location).unwrap().datetime();
    let end = date.end(location).unwrap().datetime();
    assert_eq!(moved.date(), *date, "{context}");
    assert!(
        start <= moved.datetime() && moved.datetime() < end,
        "{context}: {} outside {start} to {end}",
        moved.datetime()
    );
    // The share as fractions of each day, in floating point, not the
    // library's whole-nanosecond arithmetic. Rounded down to the
    // nanosecond, the moment is at most one nanosecond before the exact
    // share, never after it (with a hundredth of a nanosecond for
    // floating-point rounding).
    let nanoseconds = |delta: TimeDelta| delta.num_nanoseconds().unwrap() as f64;
    let from_start = from.date().start(location).unwrap().datetime();
    let from_end = from.date().end(location).unwrap().datetime();
    let share = nanoseconds(from.datetime() - from_start) / nanoseconds(from_end - from_start);
    let exact = share * nanoseconds(end - start);
    let landed = nanoseconds(moved.datetime() - start);
    assert!(
        exact - 1.01 <= landed && landed <= exact + 0.01,
        "{context}: landed {landed} ns into the date, the share is {exact}"
    );
    assert_eq!(moved.location(), location, "{context}");
}

/// Whole minutes from three hours before `around` to three hours after.
pub fn minutes_around(around: DateTime<Tz>) -> impl Iterator<Item = DateTime<Tz>> {
    let first = around - TimeDelta::hours(3);
    let first = first
        - TimeDelta::seconds(i64::from(first.second()))
        - TimeDelta::nanoseconds(i64::from(first.nanosecond()));
    (0..=360).map(move |minute| first + TimeDelta::minutes(minute))
}
