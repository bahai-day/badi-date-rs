//! Speed of the sunset search and the calls built on it: `cargo bench`.
//! Compare with an earlier run: `cargo bench --bench sunset -- --save-baseline before`,
//! then after a change `cargo bench --bench sunset -- --baseline before`.

use std::hint::black_box;

use badi_date::{BadiDate, BadiDateLike, BadiMoment, Coordinates, Location};
use criterion::{Criterion, criterion_group, criterion_main};
use jiff::{
    SignedDuration, Timestamp,
    civil::Date,
    tz::{self, TimeZone},
};

fn place(latitude: f64, longitude: f64, tz: TimeZone) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Where the day begins at sunset: Ṭihrán, Littleton, Sydney, Quito.
fn places() -> [Location; 4] {
    [
        Location::TEHRAN,
        place(39.613319, -105.016647, tz::get!("America/Denver")),
        place(-33.8688, 151.2093, tz::get!("Australia/Sydney")),
        place(-0.1807, -78.4678, tz::get!("America/Guayaquil")),
    ]
}

/// Every evening of 2026.
fn evenings() -> Vec<Date> {
    let first = Date::new(2026, 1, 1).unwrap();
    (0..365)
        .map(|day| first + SignedDuration::from_hours(24 * day))
        .collect()
}

fn sunset(c: &mut Criterion) {
    let places = places();
    let evenings = evenings();
    let mut i = 0;
    c.bench_function("Location::sunset", |b| {
        b.iter(|| {
            i += 1;
            let place = &places[i % places.len()];
            black_box(place.sunset(evenings[i % evenings.len()]).unwrap())
        })
    });
}

/// Where the clock regions are looked up: Helsinki, Oslo, Anchorage,
/// Iqaluit, Tromsø (beyond 60°, no region) and Stockholm (sunset).
fn far_north(c: &mut Criterion) {
    let places = [
        place(60.1699, 24.9384, tz::get!("Europe/Helsinki")),
        place(59.9139, 10.7522, tz::get!("Europe/Oslo")),
        place(61.2181, -149.9003, tz::get!("America/Anchorage")),
        place(63.7467, -68.517, tz::get!("America/Iqaluit")),
        place(69.6492, 18.9553, tz::get!("Europe/Oslo")),
        place(59.3293, 18.0686, tz::get!("Europe/Stockholm")),
    ];
    let evenings = evenings();
    let mut i = 0;
    c.bench_function("Location::sunset far north", |b| {
        b.iter(|| {
            i += 1;
            let place = &places[i % places.len()];
            black_box(place.sunset(evenings[i % evenings.len()]).unwrap())
        })
    });
}

fn date_time_at(c: &mut Criterion) {
    let places = places();
    let first = Date::new(2026, 1, 1).unwrap().at(0, 0, 0, 0);
    let first = TimeZone::UTC.to_timestamp(first).unwrap();
    let mut i = 0;
    c.bench_function("BadiMoment::at", |b| {
        b.iter(|| {
            i += 1;
            let moment = first + SignedDuration::from_mins(1_013 * (i % 520) as i64);
            black_box(BadiMoment::at(moment, places[i % places.len()].clone()).unwrap())
        })
    });
}

fn sunrise_and_moves(c: &mut Criterion) {
    let places = places();
    let dates: Vec<BadiDate> = evenings()
        .into_iter()
        .map(|day| BadiDate::try_from(day).unwrap())
        .collect();
    let mut i = 0;
    c.bench_function("BadiDate::sunrise", |b| {
        b.iter(|| {
            i += 1;
            black_box(
                dates[i % dates.len()]
                    .sunrise(places[i % places.len()].clone())
                    .unwrap(),
            )
        })
    });
    let moment: Timestamp = "2026-03-20T20:00:00Z".parse().unwrap();
    let from = BadiMoment::at(moment, places[1].clone()).unwrap();
    let mut days = 0;
    c.bench_function("BadiMoment::add_days", |b| {
        b.iter(|| {
            days = (days + 1) % 400;
            black_box(from.add_days(days).unwrap())
        })
    });
}

criterion_group!(benches, sunset, far_north, date_time_at, sunrise_and_moves);
criterion_main!(benches);
