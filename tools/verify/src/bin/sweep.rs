//! Every March equinox and new moon in a range of years, in TT, from the
//! formulas (VSOP2013 + ELP/MPP02 + SOFA). No Delta T, no sunsets.
//!
//! Usage: cargo run --bin sweep -- <first year> <last year> <out.tsv>
//! Output columns: kind (equinox | newmoon), tt_jd.

use std::fmt::Write as _;
use std::fs;

use verify::{Eph, R, find_root};

/// Mean synodic month, days. The true gap between new moons differs from it
/// by well under a day, so one day either side of the estimate brackets it.
const SYNODIC_MONTH: f64 = 29.530589;

fn jd(y: i32, m: i32, d: i32) -> R<f64> {
    let (a, b) = sofars::cal::cal2jd(y, m, d).map_err(|e| format!("cal2jd {y}-{m}-{d}: {e}"))?;
    Ok(a + b)
}

fn main() -> R<()> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: sweep <first year> <last year> <out.tsv>";
    let first: i32 = args.next().ok_or(usage)?.parse()?;
    let last: i32 = args.next().ok_or(usage)?.parse()?;
    let out = args.next().ok_or(usage)?;

    // One block of years per CPU core, each with its own copy of the formulas.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as i32;
    let per = ((last - first + 1) + cores - 1) / cores;
    let blocks: Vec<(i32, i32)> = (first..=last)
        .step_by(per.max(1) as usize)
        .map(|a| (a, (a + per - 1).min(last)))
        .collect();
    let parts: Vec<R<String>> = std::thread::scope(|s| {
        let handles: Vec<_> = blocks
            .iter()
            .map(|&(a, b)| s.spawn(move || block(a, b).map_err(|e| e.to_string())))
            .collect();
        handles
            .into_iter()
            .map(|h| match h.join() {
                Ok(r) => r.map_err(Into::into),
                Err(_) => Err("a worker thread panicked".into()),
            })
            .collect()
    });
    let mut s = String::from("kind\ttt_jd\n");
    for p in parts {
        s.push_str(&p?);
    }
    fs::write(out, s)?;
    Ok(())
}

/// Equinoxes of years `first..=last`, and new moons from 1 January of `first`
/// to 1 January after `last`.
fn block(first: i32, last: i32) -> R<String> {
    let eph = Eph::new();
    let mut s = String::new();

    for y in first..=last {
        let t = jd(y, 3, 17)?;
        writeln!(
            s,
            "equinox\t{:.9}",
            find_root(t, t + 6.0, |x| eph.sun_longitude(x))?
        )?;
    }

    // New moons: the Moon-minus-Sun longitude crosses from - to +.
    // Find the first one by stepping a day at a time, then jump a month at a time.
    let start = jd(first, 1, 1)?;
    let end = jd(last + 1, 1, 1)?;
    let mut t = start;
    let mut prev = eph.elongation(t)?;
    let mut m = loop {
        let cur = eph.elongation(t + 1.0)?;
        if prev < 0.0 && cur >= 0.0 && cur - prev < 1.0 {
            break find_root(t, t + 1.0, |x| eph.elongation(x))?;
        }
        if t > start + 31.0 {
            return Err("no new moon in the first month".into());
        }
        prev = cur;
        t += 1.0;
    };
    while m < end {
        writeln!(s, "newmoon\t{m:.9}")?;
        let est = m + SYNODIC_MONTH;
        m = find_root(est - 1.0, est + 1.0, |x| eph.elongation(x))?;
    }
    Ok(s)
}
