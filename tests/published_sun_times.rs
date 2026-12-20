// Sunrise and sunset against the US Naval Observatory's published times, in
// 68 cities: the large US cities, the capitals and large cities of other
// countries, and places with odd clocks (St. John's, Kathmandu, Chatham,
// Kiritimati), on days of the Fast (2015, 2026, 2045, 2064), the solstices,
// and the days US clocks change in 2026. The day begins at sunset there,
// and the Fast is kept from sunrise to sunset ("When a day begins" in
// docs/design.md). USNO rounds to the minute, so each time is within half
// a minute of it, and a few seconds. Data: tests/data/usno-sun-times.tsv.

use badi_date::{NaiveBadiDate, get_sunset};
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, TimeDelta, TimeZone};
use chrono_tz::Tz;

mod common;
use common::location;

struct Row {
    city: String,
    latitude: f64,
    longitude: f64,
    time_zone: Tz,
    offset: FixedOffset,
    date: NaiveDate,
    sunrise: NaiveTime,
    sunset: NaiveTime,
}

fn rows() -> Vec<Row> {
    include_str!("data/usno-sun-times.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("city\t"))
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let hours: f64 = cols[4].parse().unwrap();
            let time = |col: usize| NaiveTime::parse_from_str(cols[col], "%H:%M").unwrap();
            Row {
                city: cols[0].to_string(),
                latitude: cols[1].parse().unwrap(),
                longitude: cols[2].parse().unwrap(),
                time_zone: cols[3].parse().unwrap(),
                offset: FixedOffset::east_opt((hours * 3600.0) as i32).unwrap(),
                date: cols[5].parse().unwrap(),
                sunrise: time(6),
                sunset: time(7),
            }
        })
        .collect()
}

/// USNO's rounding (up to 30 seconds), and a few seconds more.
fn allowed() -> TimeDelta {
    TimeDelta::seconds(40)
}

/// How far `moment` is from the USNO time `time` on `date`, on the city's
/// standard time.
fn gap(moment: DateTime<Tz>, row: &Row, time: NaiveTime) -> TimeDelta {
    let published = row
        .offset
        .from_local_datetime(&row.date.and_time(time))
        .unwrap();
    (moment.fixed_offset() - published).abs()
}

#[test]
fn sunsets_match_the_naval_observatory() {
    let rows = rows();
    assert_eq!(rows.len(), 68 * 9);
    let mut worst = TimeDelta::zero();
    for row in &rows {
        let place = location(row.latitude, row.longitude, row.time_zone);
        let sunset = get_sunset(place, row.date).unwrap();
        let off = gap(sunset, row, row.sunset);
        worst = worst.max(off);
        assert!(
            off <= allowed(),
            "{} {}: {sunset}, {off}",
            row.city,
            row.date
        );
    }
    println!("largest gap: {worst}");
}

#[test]
fn sunrises_match_the_naval_observatory() {
    let mut worst = TimeDelta::zero();
    for row in &rows() {
        let place = location(row.latitude, row.longitude, row.time_zone);
        let date = NaiveBadiDate::try_from(row.date).unwrap();
        let sunrise = date.sunrise(place).unwrap().datetime();
        let off = gap(sunrise, row, row.sunrise);
        worst = worst.max(off);
        assert!(
            off <= allowed(),
            "{} {}: {sunrise}, {off}",
            row.city,
            row.date
        );
    }
    println!("largest gap: {worst}");
}
