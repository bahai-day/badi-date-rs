//! Places, seasons and minutes around sunset shared by the sweep tests
//! ("Sweep tests" in docs/design.md).

#![allow(dead_code)]

use badi_date::{Coordinates, Location, NaiveBadiDate};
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

pub fn place(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Places and the Gregorian days whose Badí‘ dates are swept.
pub fn cases() -> Vec<(&'static str, Location, &'static str)> {
    use chrono_tz::{America, Asia, Australia, Europe, Pacific};
    let littleton = place(39.613319, -105.016647, America::Denver);
    let sydney = place(-33.8688, 151.2093, Australia::Sydney);
    let ship = place(-55.0, -100.0, chrono_tz::Etc::GMTPlus2);
    let fairbanks = place(64.8378, -147.7164, America::Anchorage);
    let helsinki = place(60.1699, 24.9384, Europe::Helsinki);
    let murmansk = place(68.9585, 33.0827, Europe::Moscow);
    let tromso = place(69.6492, 18.9553, Europe::Oslo);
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
            place(-0.1807, -78.4678, America::Guayaquil),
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
            place(39.4704, 75.9898, Asia::Shanghai),
            "2026-06-21",
        ),
        (
            "Kiritimati",
            place(1.8721, -157.4278, Pacific::Kiritimati),
            "2026-03-20",
        ),
    ]
}

/// The Badí‘ date that ends on `day`, and its start and end at `location`.
pub fn day_at(location: &Location, day: &str) -> (NaiveBadiDate, DateTime<Tz>, DateTime<Tz>) {
    let date = NaiveBadiDate::try_from(day.parse::<NaiveDate>().unwrap()).unwrap();
    let start = date.start(location).unwrap().datetime();
    let end = date.end(location).unwrap().datetime();
    (date, start, end)
}

/// Whole minutes from three hours before `around` to three hours after.
pub fn minutes_around(around: DateTime<Tz>) -> impl Iterator<Item = DateTime<Tz>> {
    let first = around - TimeDelta::hours(3);
    let first = first
        - TimeDelta::seconds(i64::from(first.second()))
        - TimeDelta::nanoseconds(i64::from(first.nanosecond()));
    (0..=360).map(move |minute| first + TimeDelta::minutes(minute))
}
