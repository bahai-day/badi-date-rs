//! March equinoxes and new moons 2015-2064 from VSOP2013 + ELP/MPP02
//! (celestial-ephemeris) with the apparent location from SOFA (sofars), plus
//! Ṭihrán sunsets from solar-positioning. All astronomy is crate calls; only
//! vector sums and root finding are ours.
//!
//! Usage: cargo run --bin table -- <out dir>
//! Reads <out dir>/deltat.tsv (from python/de440_extra.py or the deltat_sp
//! binary); writes equinox_ce.tsv, newmoon_ce.tsv and sunset_sp.tsv there.

use std::fmt::Write as _;
use std::fs;

use solar_positioning::{Horizon, Location, SolarEvents};
use verify::{Eph, R, find_root};

fn main() -> R<()> {
    let out = std::env::args().nth(1).ok_or("usage: table <out dir>")?;
    let eph = Eph::new();

    // Shared Delta T (Skyfield), daily at 0h TT, 2015-01-01 .. 2065-01-31.
    let dt: Vec<(f64, f64)> = fs::read_to_string(format!("{out}/deltat.tsv"))?
        .lines()
        .skip(1)
        .map(|l| {
            let mut it = l.split('\t').map(|x| x.parse::<f64>());
            Ok((it.next().ok_or("col")??, it.next().ok_or("col")??))
        })
        .filter(|r: &R<(f64, f64)>| {
            r.as_ref()
                .map_or(true, |r| r.0 >= 2457023.5 && r.0 <= 2475317.5)
        })
        .collect::<R<_>>()?;

    let mut eq = String::from("year\ttt\n");
    let mut nm = String::from("tt\n");
    let mut ss = String::from("date\tut_jd\n");
    let ev = SolarEvents::new();
    let loc = Location {
        latitude: 35.6892,
        longitude: 51.3890,
    };
    let mut prev = eph.elongation(dt[0].0)?;
    for (i, row) in dt.iter().enumerate() {
        let t = row.0;
        let (y, m, d, _) = sofars::cal::jd2cal(t, 0.0).map_err(|e| format!("jd2cal {e}"))?;
        // Equinox: bracket 17-23 March.
        if m == 3 && d == 17 {
            writeln!(
                eq,
                "{y}\t{:.9}",
                find_root(t, t + 6.0, |x| eph.sun_longitude(x))?
            )?;
        }
        // New moon: elongation crosses - to + during the next day.
        if i + 1 < dt.len() {
            let cur = eph.elongation(t + 1.0)?;
            if prev < 0.0 && cur >= 0.0 && cur - prev < 1.0 {
                writeln!(nm, "{:.9}", find_root(t, t + 1.0, |x| eph.elongation(x))?)?;
            }
            prev = cur;
        }
        // Ṭihrán sunset (SPA, standard -50' horizon, sea level), shared Delta T.
        let set = ev.next_set_from_julian(t + 0.25, t + 0.9, loc, row.1, Horizon::SunriseSunset)?;
        let ut = set.ok_or_else(|| format!("no sunset {t}"))?;
        writeln!(ss, "{y:04}-{m:02}-{d:02}\t{ut:.10}")?;
    }
    fs::write(format!("{out}/equinox_ce.tsv"), eq)?;
    fs::write(format!("{out}/newmoon_ce.tsv"), nm)?;
    fs::write(format!("{out}/sunset_sp.tsv"), ss)?;
    Ok(())
}
