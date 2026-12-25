use crate::test_support::{
    DateTestExt as _, LocalMomentsTestExt as _, TimeTestExt as _, TimeZoneTestExt as _,
};
use jiff::{
    SignedDuration, Timestamp,
    civil::{Date, Time},
};
// Sunrise and sunset against the US Naval Observatory's published times, in
// 68 cities: the large US cities, the capitals and large cities of other
// countries, and places with odd clocks (St. John's, Kathmandu, Chatham,
// Kiritimati), on days of the Fast (2015, 2026, 2045, 2064), the solstices,
// and the days US clocks change in 2026. The day begins at sunset there,
// and the Fast is kept from sunrise to sunset ("When a day begins" in
// docs/design.md). USNO rounds to the minute, so each time is within half
// a minute of it, and a few seconds. Data: tests/data/usno-sun-times.tsv.

use crate::BadiDate;

use crate::test_support::location;

struct Row {
    city: String,
    latitude: f64,
    longitude: f64,
    time_zone: jiff::tz::TimeZone,
    offset: jiff::tz::TimeZone,
    date: Date,
    sunrise: Time,
    sunset: Time,
}

fn rows() -> Vec<Row> {
    include_str!("../../../tests/data/usno-sun-times.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("city\t"))
        .map(|line| {
            let cols: Vec<&str> = line.split('\t').collect();
            let hours: f64 = cols[4].parse().unwrap();
            let time = |col: usize| Time::parse_from_str(cols[col], "%H:%M").unwrap();
            Row {
                city: cols[0].to_string(),
                latitude: cols[1].parse().unwrap(),
                longitude: cols[2].parse().unwrap(),
                time_zone: jiff::tz::TimeZone::get(cols[3]).unwrap(),
                offset: jiff::tz::TimeZone::fixed(
                    jiff::tz::Offset::from_seconds((hours * 3600.0) as i32).unwrap(),
                ),
                date: cols[5].parse().unwrap(),
                sunrise: time(6),
                sunset: time(7),
            }
        })
        .collect()
}

/// USNO's rounding (up to 30 seconds), and a few seconds more.
fn allowed() -> SignedDuration {
    SignedDuration::from_secs(40)
}

/// How far `moment` is from the USNO time `time` on `date`, on the city's
/// standard time.
fn gap(moment: Timestamp, row: &Row, time: Time) -> SignedDuration {
    let published = row.offset.resolve_local(&row.date.and_time(time)).unwrap();
    (moment - published).abs()
}

#[test]
fn sunsets_match_the_naval_observatory() {
    let rows = rows();
    assert_eq!(rows.len(), 68 * 9);
    let mut worst = SignedDuration::ZERO;
    for row in &rows {
        let place = location(row.latitude, row.longitude, row.time_zone.clone());
        let sunset = place.sunset(row.date).unwrap();
        let off = gap(sunset.timestamp(), row, row.sunset);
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
    let mut worst = SignedDuration::ZERO;
    for row in &rows() {
        let place = location(row.latitude, row.longitude, row.time_zone.clone());
        let date = BadiDate::try_from(row.date).unwrap();
        let sunrise = date.sunrise(place.clone()).unwrap().zoned().timestamp();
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
