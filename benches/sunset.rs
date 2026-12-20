//! Speed of the sunset search and the calls built on it: `cargo bench`.
//! Compare with an earlier run: `cargo bench -- --save-baseline before`,
//! then after a change `cargo bench -- --baseline before`.

use std::hint::black_box;

use badi_date::{BadiDateLike, BadiDateTime, Coordinates, Location, NaiveBadiDate, get_sunset};
use chrono::{NaiveDate, TimeDelta, TimeZone, Utc};
use chrono_tz::{America, Australia, Tz};
use criterion::{Criterion, criterion_group, criterion_main};

fn place(latitude: f64, longitude: f64, tz: Tz) -> Location {
    Location::new(Coordinates::new(latitude, longitude).unwrap(), tz)
}

/// Where the day begins at sunset: Ṭihrán, Littleton, Sydney, Quito.
fn places() -> [Location; 4] {
    [
        Location::TEHRAN,
        place(39.613319, -105.016647, America::Denver),
        place(-33.8688, 151.2093, Australia::Sydney),
        place(-0.1807, -78.4678, America::Guayaquil),
    ]
}

/// Every evening of 2026.
fn evenings() -> Vec<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    (0..365).map(|day| first + TimeDelta::days(day)).collect()
}

fn sunset(c: &mut Criterion) {
    let places = places();
    let evenings = evenings();
    let mut i = 0;
    c.bench_function("get_sunset", |b| {
        b.iter(|| {
            i += 1;
            let place = places[i % places.len()];
            black_box(get_sunset(place, evenings[i % evenings.len()]).unwrap())
        })
    });
}

/// Where the clock regions are looked up: Helsinki, Oslo, Anchorage,
/// Iqaluit, Tromsø (beyond 60°, no region) and Stockholm (sunset).
fn far_north(c: &mut Criterion) {
    let places = [
        place(60.1699, 24.9384, chrono_tz::Europe::Helsinki),
        place(59.9139, 10.7522, chrono_tz::Europe::Oslo),
        place(61.2181, -149.9003, America::Anchorage),
        place(63.7467, -68.517, America::Iqaluit),
        place(69.6492, 18.9553, chrono_tz::Europe::Oslo),
        place(59.3293, 18.0686, chrono_tz::Europe::Stockholm),
    ];
    let evenings = evenings();
    let mut i = 0;
    c.bench_function("get_sunset far north", |b| {
        b.iter(|| {
            i += 1;
            let place = places[i % places.len()];
            black_box(get_sunset(place, evenings[i % evenings.len()]).unwrap())
        })
    });
}

fn date_time_at(c: &mut Criterion) {
    let places = places();
    let first = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let mut i = 0;
    c.bench_function("BadiDateTime::at", |b| {
        b.iter(|| {
            i += 1;
            let moment = first + TimeDelta::minutes(1_013 * (i % 520) as i64);
            black_box(BadiDateTime::at(moment, places[i % places.len()]).unwrap())
        })
    });
}

fn sunrise_and_moves(c: &mut Criterion) {
    let places = places();
    let dates: Vec<NaiveBadiDate> = evenings()
        .into_iter()
        .map(|day| NaiveBadiDate::try_from(day).unwrap())
        .collect();
    let mut i = 0;
    c.bench_function("NaiveBadiDate::sunrise", |b| {
        b.iter(|| {
            i += 1;
            black_box(
                dates[i % dates.len()]
                    .sunrise(places[i % places.len()])
                    .unwrap(),
            )
        })
    });
    let moment = Utc.with_ymd_and_hms(2026, 3, 20, 20, 0, 0).unwrap();
    let from = BadiDateTime::at(moment, places[1]).unwrap();
    let mut days = 0;
    c.bench_function("BadiDateTime::add_days", |b| {
        b.iter(|| {
            days = (days + 1) % 400;
            black_box(from.add_days(days).unwrap())
        })
    });
}

criterion_group!(benches, sunset, far_north, date_time_at, sunrise_and_moves);
criterion_main!(benches);
