//! Write a Delta T table from solar-positioning's estimate, on the same TT
//! days as an existing one, so the 50-year test can rerun with the crate's
//! own Delta T instead of Skyfield's.
//!
//! Usage: cargo run --bin deltat_sp -- <in deltat.tsv> <out deltat.tsv>

use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: deltat_sp <in deltat.tsv> <out deltat.tsv>";
    let input = args.next().ok_or(usage)?;
    let output = args.next().ok_or(usage)?;
    let mut s = String::from("tt_jd\tdelta_t_s\n");
    for line in fs::read_to_string(input)?.lines().skip(1) {
        let jd: f64 = line.split('\t').next().ok_or("empty line")?.parse()?;
        let year = 2000.0 + (jd - 2451545.0) / 365.25;
        writeln!(
            s,
            "{jd:.1}\t{:.6}",
            solar_positioning::delta_t::estimate(year)?
        )?;
    }
    fs::write(output, s)?;
    Ok(())
}
