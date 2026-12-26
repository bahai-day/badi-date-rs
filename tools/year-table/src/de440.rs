//! Checks the astronomy against NASA JPL's DE440 ephemeris, and DE440 against
//! the World Centre table. The DE440 times are in `de440.tsv`, written by
//! `de440.py`.

use std::{fmt::Debug, thread};

use jiff::{Timestamp, ToSpan, civil::Date};

use crate::{
    astronomy::{delta_t_days, from_julian_day, julian_day, march_equinox, new_moon_after},
    tehran_badi_date, tehran_sunset,
};

const FIRST_YEAR: i32 = 1850;
const LAST_YEAR: i32 = 2149;

/// An equinox or new moon in DE440.
#[derive(Clone, Copy, Debug)]
struct Event {
    /// Julian day in TT.
    tt: f64,
    /// Skyfield's ΔT, in days.
    skyfield_delta_t: f64,
}

impl Event {
    /// The moment, with the crate's ΔT.
    fn moment(self) -> Timestamp {
        from_julian_day(self.tt - delta_t_days(self.tt).unwrap()).unwrap()
    }

    /// The moment, with Skyfield's ΔT.
    fn moment_by_skyfield(self) -> Timestamp {
        from_julian_day(self.tt - self.skyfield_delta_t).unwrap()
    }
}

/// The events of one kind, `equinox` or `newmoon`, in order.
fn events(kind: &str) -> Vec<Event> {
    include_str!("../de440.tsv")
        .lines()
        .filter_map(|line| line.strip_prefix(kind)?.strip_prefix('\t'))
        .map(|line| {
            let (tt, delta_t) = line.split_once('\t').unwrap();
            Event {
                tt: tt.parse().unwrap(),
                skyfield_delta_t: delta_t.parse::<f64>().unwrap() / 86_400.0,
            }
        })
        .collect()
}

/// Seconds from DE440's moment (a Julian day in TT) to ours, converted to TT
/// with the crate's ΔT.
pub(crate) fn seconds_from_de440(ours: Timestamp, de440_tt: f64) -> f64 {
    let ut = julian_day(&ours);
    (ut + delta_t_days(ut).unwrap() - de440_tt) * 86_400.0
}

/// Asserts that `seconds_off` is under `limit` for every item, on all cores.
fn assert_all_within<T: Sync + Debug>(
    limit: f64,
    items: &[T],
    seconds_off: impl Fn(&T) -> f64 + Sync,
) {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let seconds_off = &seconds_off;
    thread::scope(|scope| {
        for chunk in items.chunks(items.len().div_ceil(cores)) {
            scope.spawn(move || {
                for item in chunk {
                    let off = seconds_off(item);
                    assert!(off.abs() < limit, "{off} s: {item:?}");
                }
            });
        }
    });
}

#[test]
fn march_equinoxes_match_de440() {
    let years: Vec<_> = (FIRST_YEAR..=LAST_YEAR).zip(events("equinox")).collect();
    assert_eq!(years.len(), 300);
    assert_all_within(0.14, &years, |(year, de440)| {
        seconds_from_de440(march_equinox(*year).unwrap(), de440.tt)
    });
}

// The first new moon after each of DE440's is DE440's next one, so none is
// missing and none is extra.
#[test]
fn new_moons_match_de440() {
    let moons = events("newmoon");
    assert_eq!(moons.len(), 3711);
    let pairs: Vec<_> = moons.array_windows::<2>().collect();
    assert_all_within(0.07, &pairs, |[previous, next]| {
        seconds_from_de440(new_moon_after(previous.moment(), 1).unwrap(), next.tt)
    });
}

/// Naw-Rúz, the Birth of the Báb and the Birth of Bahá’u’lláh from DE440's
/// times, against the World Centre table, 172–221 BE.
fn assert_de440_gives_world_centre_dates(moment: fn(Event) -> Timestamp) {
    let equinoxes = events("equinox");
    let new_moons: Vec<_> = events("newmoon").into_iter().map(moment).collect();
    let mut years = 0;
    let mut mismatches = Vec::new();
    for line in include_str!("../../../docs/sources/bahai-org-dates-172-221.tsv")
        .lines()
        .skip(1)
    {
        let mut fields = line.split('\t');
        let year = fields.next().unwrap();
        let official: Vec<Date> = fields.take(3).map(|date| date.parse().unwrap()).collect();

        let equinox = equinoxes[(i32::from(official[0].year()) - FIRST_YEAR) as usize];
        let naw_ruz = tehran_badi_date(moment(equinox)).unwrap();
        let end = tehran_sunset(naw_ruz).unwrap();
        let eighth = new_moons.iter().filter(|moon| **moon > end).nth(7).unwrap();
        let new_moon_day = tehran_badi_date(*eighth).unwrap();
        let got = [naw_ruz, new_moon_day + 1.day(), new_moon_day + 2.days()];
        if got[..] != official {
            mismatches.push(format!("{year}: {got:?}, World Centre {official:?}"));
        }
        years += 1;
    }
    assert_eq!(years, 50);
    assert!(mismatches.is_empty(), "\n{}", mismatches.join("\n"));
}

#[test]
fn de440_gives_world_centre_dates() {
    assert_de440_gives_world_centre_dates(Event::moment);
}

#[test]
fn de440_with_skyfield_delta_t_gives_world_centre_dates() {
    assert_de440_gives_world_centre_dates(Event::moment_by_skyfield);
}
