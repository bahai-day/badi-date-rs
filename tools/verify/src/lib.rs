//! Shared astronomy for the formula checks: VSOP2013 + ELP/MPP02
//! (celestial-ephemeris) with the apparent location from SOFA (sofars).
//! All astronomy is crate calls; only vector sums and bisection are ours.

use std::error::Error;

use celestial_core::matrix::Vector3;
use celestial_ephemeris::earth::Vsop2013Earth;
use celestial_ephemeris::moon::ElpMpp02Moon;
use celestial_time::julian::JulianDate;
use celestial_time::scales::tdb::TDB;
use sofars::astro::{ab, ld};
use sofars::consts::{DAYSEC, DC};
use sofars::pnp::pn06a;
use sofars::ts::dtdb;
use sofars::vm::{anp, c2s, pn, rx, rxp};

pub type R<T> = Result<T, Box<dyn Error>>;

pub struct Eph {
    earth: Vsop2013Earth,
    moon: ElpMpp02Moon,
}

fn tdb(tt: f64) -> TDB {
    let d = dtdb(tt, 0.0, 0.0, 0.0, 0.0, 0.0);
    TDB::from_julian_date(JulianDate::new(tt, d / DAYSEC))
}

fn arr(v: Vector3) -> [f64; 3] {
    v.to_array()
}

/// Aberration with velocity `v` in au/day, Sun-observer distance `em` au.
fn aberrate(u: &[f64; 3], v: [f64; 3], em: f64) -> [f64; 3] {
    let vc = [v[0] / DC, v[1] / DC, v[2] / DC];
    let v2 = vc[0] * vc[0] + vc[1] * vc[1] + vc[2] * vc[2];
    ab(u, &vc, em, (1.0 - v2).sqrt())
}

/// Rotation from GCRS to the true ecliptic and equinox of date (IAU 2006
/// precession, IAU 2000A nutation), from one call to SOFA's `pn06a`.
fn true_ecliptic(tt: f64) -> [[f64; 3]; 3] {
    let (_, deps, epsa, _, _, _, _, mut r) = pn06a(tt, 0.0);
    rx(epsa + deps, &mut r);
    r
}

/// Longitude of GCRS unit vector `u` in the frame `r`.
fn lon(r: &[[f64; 3]; 3], u: &[f64; 3]) -> f64 {
    let mut p = [0.0; 3];
    rxp(r, u, &mut p);
    anp(c2s(&p).0)
}

impl Eph {
    pub fn new() -> Self {
        Eph { earth: Vsop2013Earth::new(), moon: ElpMpp02Moon::new() }
    }

    /// Apparent direction of the Sun (heliocentric frame: no light-time shift, Earth's heliocentric velocity).
    fn sun_dir(ep: Vector3, ev: Vector3) -> [f64; 3] {
        let (em, u) = pn(&arr(-ep));
        aberrate(&u, arr(ev), em)
    }

    /// Apparent direction of the Moon; `ep`, `ev` are the Earth's heliocentric state at `tt`.
    fn moon_dir(&self, tt: f64, ep: Vector3, ev: Vector3) -> R<[f64; 3]> {
        let mut tau = 0.0;
        let mut p = [0.0; 3];
        let mut q = [0.0; 3];
        // Two passes: light time from the Moon (about 1.3 s) is then exact to well under a microsecond.
        for _ in 0..2 {
            let t2 = tdb(tt - tau);
            let m = self.moon.geocentric_position(&t2)?;
            let e2 = self.earth.heliocentric_position(&t2)?;
            p = arr(m + e2 - ep);
            q = arr(m + e2);
            tau = pn(&p).0 / DC;
        }
        let (_, pu) = pn(&p);
        let (_, qu) = pn(&q);
        let (em, eu) = pn(&arr(ep));
        let dlim = 1e-6 / (em * em).max(1.0); // as SOFA ldsun
        let pd = ld(1.0, pu, qu, eu, em, dlim);
        Ok(aberrate(&pd, arr(ev), em))
    }

    /// Apparent longitude of the Sun, wrapped to (-pi, pi].
    pub fn sun_lon(&self, tt: f64) -> R<f64> {
        let (ep, ev) = self.earth.heliocentric_state(&tdb(tt))?;
        Ok(wrap(lon(&true_ecliptic(tt), &Self::sun_dir(ep, ev))))
    }

    /// Moon minus Sun apparent longitude, wrapped to (-pi, pi].
    /// The Earth's state and the precession-nutation matrix are computed once.
    pub fn elong(&self, tt: f64) -> R<f64> {
        let (ep, ev) = self.earth.heliocentric_state(&tdb(tt))?;
        let r = true_ecliptic(tt);
        let moon = lon(&r, &self.moon_dir(tt, ep, ev)?);
        let sun = lon(&r, &Self::sun_dir(ep, ev));
        Ok(wrap(moon - sun))
    }
}

impl Default for Eph {
    fn default() -> Self {
        Self::new()
    }
}

fn wrap(a: f64) -> f64 {
    let w = anp(a);
    if w > std::f64::consts::PI { w - std::f64::consts::TAU } else { w }
}

/// Root of an increasing function in [lo, hi] by the Illinois method (a
/// bracketed secant method): converges in a few steps and never leaves the
/// bracket. Stops when an estimate moves less than 1e-9 day (0.09 ms).
pub fn find_root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> R<f64>) -> R<f64> {
    let (mut flo, mut fhi) = (f(lo)?, f(hi)?);
    if !(flo < 0.0 && fhi >= 0.0) {
        return Err(format!("no bracket at {lo}").into());
    }
    let mut prev = f64::NAN;
    let mut side = 0;
    for _ in 0..200 {
        let c = (lo * fhi - hi * flo) / (fhi - flo);
        let fc = f(c)?;
        if fc == 0.0 || (c - prev).abs() < 1e-9 {
            return Ok(c);
        }
        prev = c;
        if fc > 0.0 {
            hi = c;
            fhi = fc;
            if side == 1 {
                flo /= 2.0;
            }
            side = 1;
        } else {
            lo = c;
            flo = fc;
            if side == -1 {
                fhi /= 2.0;
            }
            side = -1;
        }
    }
    Err(format!("no convergence near {lo}").into())
}

/// Root of an increasing function in [lo, hi], to 1e-8 day (0.9 ms).
pub fn bisect(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> R<f64>) -> R<f64> {
    if !(f(lo)? < 0.0 && f(hi)? >= 0.0) {
        return Err(format!("no bracket at {lo}").into());
    }
    while hi - lo > 1e-8 {
        let mid = 0.5 * (lo + hi);
        if f(mid)? < 0.0 { lo = mid } else { hi = mid }
    }
    Ok(0.5 * (lo + hi))
}
