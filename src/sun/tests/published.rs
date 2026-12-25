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

use crate::{BadiDate, BadiMoment, LocalMoments};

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

/// The moment of the USNO time `time` on the row's date, on the city's
/// standard time.
fn published(row: &Row, time: Time) -> Timestamp {
    row.offset.resolve_local(&row.date.and_time(time)).unwrap()
}

/// How far `moment` is from the USNO time `time` ([`published`]).
fn gap(moment: Timestamp, row: &Row, time: Time) -> SignedDuration {
    (moment - published(row, time)).abs()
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

// The Badí‘ date that ends on the day is in progress two minutes before the
// published sunset, and the next one two minutes after it.
#[test]
fn the_date_changes_at_the_published_sunset() {
    let margin = SignedDuration::from_mins(2);
    for row in &rows() {
        let place = location(row.latitude, row.longitude, row.time_zone.clone());
        let ends = BadiDate::try_from(row.date).unwrap();
        let begins = BadiDate::try_from(row.date.tomorrow().unwrap()).unwrap();
        let sunset = published(row, row.sunset);
        for (moment, expected) in [(sunset - margin, ends), (sunset + margin, begins)] {
            let badi = BadiMoment::at(moment, place.clone()).unwrap();
            assert_eq!(badi.date(), expected, "{} {moment}", row.city);
        }
    }
}

// The clock time two hours before the published sunset comes once on the
// date that ends then, and the clock time two hours after it once on the
// next: two, so an hour's clock change cannot bring it twice.
#[test]
fn clock_times_two_hours_from_the_published_sunset_come_once() {
    let hours = SignedDuration::from_hours(2);
    for row in &rows() {
        let place = location(row.latitude, row.longitude, row.time_zone.clone());
        let ends = BadiDate::try_from(row.date).unwrap();
        let begins = BadiDate::try_from(row.date.tomorrow().unwrap()).unwrap();
        let sunset = published(row, row.sunset);
        for (moment, date) in [(sunset - hours, ends), (sunset + hours, begins)] {
            let clock = moment.to_zoned_datetime(row.time_zone.clone()).time();
            let found = date.and_time(clock).and_location(place.clone()).unwrap();
            let found = found.map(|badi| badi.zoned().timestamp());
            assert_eq!(found, LocalMoments::One(moment), "{} {date}", row.city);
        }
    }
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
