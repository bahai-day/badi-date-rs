//! The March equinox and new moons ("How the crate computes them" in
//! `docs/design.md`): VSOP2013 and ELP/MPP02 from `celestial-ephemeris`, with
//! the apparent place from SOFA (`sofars`). Ported from `tools/verify/src/lib.rs`.
//! All astronomy is crate calls; only vector sums and root finding are ours.

use std::fmt::Display;

use celestial_core::matrix::Vector3;
use celestial_ephemeris::{earth::Vsop2013Earth, moon::ElpMpp02Moon};
use celestial_time::{julian::JulianDate, scales::tdb::TDB};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use sofars::{
    astro::{ab, ld},
    consts::{DAYSEC, DC},
    pnp::pn06a,
    ts::dtdb,
    vm::{anp, c2s, pn, rx, rxp},
};
use solar_positioning::delta_t;

use crate::BadiDateError;

type Result<T> = std::result::Result<T, BadiDateError>;

fn failed(error: impl Display) -> BadiDateError {
    BadiDateError::CalculationFailed(error.to_string())
}

/// Julian day of the Unix epoch, 1970-01-01 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

/// Julian day of J2000.0, 2000-01-01 12:00.
const J2000: f64 = 2_451_545.0;

/// The moment as a Julian day, in UT (UTC standing in for UT1).
pub(crate) fn julian_day<T: TimeZone>(moment: &DateTime<T>) -> f64 {
    let seconds = moment.timestamp() as f64 + f64::from(moment.timestamp_subsec_nanos()) / 1e9;
    UNIX_EPOCH_JULIAN_DAY + seconds / DAYSEC
}

/// The moment at a Julian day in UT.
pub(crate) fn from_julian_day(julian_day: f64) -> Result<DateTime<Utc>> {
    let seconds = (julian_day - UNIX_EPOCH_JULIAN_DAY) * DAYSEC;
    let whole = seconds.floor();
    let nanos = ((seconds - whole) * 1e9).clamp(0.0, 999_999_999.0) as u32;
    DateTime::from_timestamp(whole as i64, nanos)
        .ok_or_else(|| failed(format!("Julian day {julian_day} is out of range")))
}

/// ΔT (TT − UT) in days at a Julian day in UT, from `solar-positioning`.
/// An error from the start of the year 3000, where its estimate ends.
pub(crate) fn delta_t_days(julian_day: f64) -> Result<f64> {
    let decimal_year = 2000.0 + (julian_day - J2000) / 365.25;
    Ok(delta_t::estimate(decimal_year).map_err(failed)? / DAYSEC)
}

/// The March equinox of a Gregorian year: the moment the Sun's apparent
/// longitude is 0.
pub(crate) fn march_equinox(gregorian_year: i32) -> Result<DateTime<Utc>> {
    let march_17 = NaiveDate::from_ymd_opt(gregorian_year, 3, 17)
        .ok_or_else(|| failed(format!("no 17 March in {gregorian_year}")))?;
    let start = julian_day(&march_17.and_time(chrono::NaiveTime::MIN).and_utc());
    let delta_t = delta_t_days(start)?;
    let eph = Eph::new();
    let tt = start + delta_t;
    let equinox = find_root(tt, tt + 6.0, |tt| eph.sun_longitude(tt))?;
    from_julian_day(equinox - delta_t)
}

/// The first new moon more than a second after `start`: the moment the
/// Moon's apparent longitude passes the Sun's. The second keeps a search
/// that starts at a new moon, rounded a hair early, from finding it again.
pub(crate) fn next_new_moon(start: DateTime<Utc>) -> Result<DateTime<Utc>> {
    let ut = julian_day(&start) + 1.0 / DAYSEC;
    let delta_t = delta_t_days(ut)?;
    let eph = Eph::new();
    let mut tt = ut + delta_t;
    let mut previous = eph.elongation(tt)?;
    // New moons are at most 30 days apart, so one day at a time finds the
    // next one within 31 steps. Elongation is in (−π, π]; a jump of more
    // than 1 radian is the wrap at full moon, not a new moon.
    for _ in 0..31 {
        let next = eph.elongation(tt + 1.0)?;
        if previous < 0.0 && next >= 0.0 && next - previous < 1.0 {
            let new_moon = find_root(tt, tt + 1.0, |tt| eph.elongation(tt))?;
            return from_julian_day(new_moon - delta_t);
        }
        previous = next;
        tt += 1.0;
    }
    Err(failed(format!("no new moon within 31 days after {start}")))
}

struct Eph {
    earth: Vsop2013Earth,
    moon: ElpMpp02Moon,
}

fn tdb(tt: f64) -> TDB {
    let offset = dtdb(tt, 0.0, 0.0, 0.0, 0.0, 0.0);
    TDB::from_julian_date(JulianDate::new(tt, offset / DAYSEC))
}

fn array(vector: Vector3) -> [f64; 3] {
    vector.to_array()
}

/// Aberration with velocity `velocity` in au/day, Sun–observer distance
/// `distance` in au.
fn aberrate(direction: &[f64; 3], velocity: [f64; 3], distance: f64) -> [f64; 3] {
    let v = [velocity[0] / DC, velocity[1] / DC, velocity[2] / DC];
    let v2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    ab(direction, &v, distance, (1.0 - v2).sqrt())
}

/// Rotation from GCRS to the true ecliptic and equinox of date (IAU 2006
/// precession, IAU 2000A nutation), from one call to SOFA's `pn06a`.
fn true_ecliptic(tt: f64) -> [[f64; 3]; 3] {
    let (_, nutation_in_obliquity, mean_obliquity, _, _, _, _, mut rotation) = pn06a(tt, 0.0);
    rx(mean_obliquity + nutation_in_obliquity, &mut rotation);
    rotation
}

/// Longitude of GCRS unit vector `direction` in the frame `rotation`.
fn longitude(rotation: &[[f64; 3]; 3], direction: &[f64; 3]) -> f64 {
    let mut rotated = [0.0; 3];
    rxp(rotation, direction, &mut rotated);
    anp(c2s(&rotated).0)
}

/// An angle wrapped to (−π, π].
fn wrap(angle: f64) -> f64 {
    let wrapped = anp(angle);
    if wrapped > std::f64::consts::PI {
        wrapped - std::f64::consts::TAU
    } else {
        wrapped
    }
}

impl Eph {
    fn new() -> Self {
        Eph {
            earth: Vsop2013Earth::new(),
            moon: ElpMpp02Moon::new(),
        }
    }

    /// Apparent direction of the Sun (heliocentric frame: no light-time
    /// shift, Earth's heliocentric velocity).
    fn sun_direction(earth_position: Vector3, earth_velocity: Vector3) -> [f64; 3] {
        let (distance, direction) = pn(&array(-earth_position));
        aberrate(&direction, array(earth_velocity), distance)
    }

    /// Apparent direction of the Moon; `earth_position`, `earth_velocity`
    /// are the Earth's heliocentric state at `tt`.
    fn moon_direction(
        &self,
        tt: f64,
        earth_position: Vector3,
        earth_velocity: Vector3,
    ) -> Result<[f64; 3]> {
        let mut light_time = 0.0;
        let mut from_earth = [0.0; 3];
        let mut from_sun = [0.0; 3];
        // Two passes: light time from the Moon (about 1.3 s) is then exact
        // to well under a microsecond.
        for _ in 0..2 {
            let then = tdb(tt - light_time);
            let moon = self.moon.geocentric_position(&then).map_err(failed)?;
            let earth = self.earth.heliocentric_position(&then).map_err(failed)?;
            from_earth = array(moon + earth - earth_position);
            from_sun = array(moon + earth);
            light_time = pn(&from_earth).0 / DC;
        }
        let (_, from_earth) = pn(&from_earth);
        let (_, from_sun) = pn(&from_sun);
        let (distance, earth_direction) = pn(&array(earth_position));
        let limit = 1e-6 / (distance * distance).max(1.0); // as SOFA ldsun
        let deflected = ld(1.0, from_earth, from_sun, earth_direction, distance, limit);
        Ok(aberrate(&deflected, array(earth_velocity), distance))
    }

    /// Apparent longitude of the Sun, wrapped to (−π, π].
    fn sun_longitude(&self, tt: f64) -> Result<f64> {
        let (position, velocity) = self.earth.heliocentric_state(&tdb(tt)).map_err(failed)?;
        let sun = Self::sun_direction(position, velocity);
        Ok(wrap(longitude(&true_ecliptic(tt), &sun)))
    }

    /// Moon minus Sun apparent longitude, wrapped to (−π, π].
    fn elongation(&self, tt: f64) -> Result<f64> {
        let (position, velocity) = self.earth.heliocentric_state(&tdb(tt)).map_err(failed)?;
        let rotation = true_ecliptic(tt);
        let moon = longitude(&rotation, &self.moon_direction(tt, position, velocity)?);
        let sun = longitude(&rotation, &Self::sun_direction(position, velocity));
        Ok(wrap(moon - sun))
    }
}

/// Root of an increasing function in [low, high] by the Illinois method (a
/// bracketed secant method): converges in a few steps and never leaves the
/// bracket. Stops when an estimate moves less than 1e-9 day (0.09 ms).
fn find_root(mut low: f64, mut high: f64, f: impl Fn(f64) -> Result<f64>) -> Result<f64> {
    let (mut f_low, mut f_high) = (f(low)?, f(high)?);
    if !(f_low < 0.0 && f_high >= 0.0) {
        return Err(failed(format!(
            "no root between Julian days {low} and {high}"
        )));
    }
    let mut previous = f64::NAN;
    let mut side = 0;
    for _ in 0..200 {
        let estimate = (low * f_high - high * f_low) / (f_high - f_low);
        let f_estimate = f(estimate)?;
        if f_estimate == 0.0 || (estimate - previous).abs() < 1e-9 {
            return Ok(estimate);
        }
        previous = estimate;
        if f_estimate > 0.0 {
            high = estimate;
            f_high = f_estimate;
            if side == 1 {
                f_low /= 2.0;
            }
            side = 1;
        } else {
            low = estimate;
            f_low = f_estimate;
            if side == -1 {
                f_high /= 2.0;
            }
            side = -1;
        }
    }
    Err(failed(format!("no convergence near Julian day {low}")))
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, TimeZone, Utc};

    use super::{delta_t_days, julian_day, march_equinox, next_new_moon};

    fn within_second(got: DateTime<Utc>, second: DateTime<Utc>) {
        assert!(
            second <= got && got < second + TimeDelta::seconds(1),
            "{got}, expected {second}"
        );
    }

    // "The rule" in docs/design.md: in 2026 the equinox is at 14:45:57 UT on
    // 20 March.
    #[test]
    fn march_equinox_2026() {
        let second = Utc.with_ymd_and_hms(2026, 3, 20, 14, 45, 57).unwrap();
        within_second(march_equinox(2026).unwrap(), second);
    }

    /// Seconds from JPL DE440's moment (a Julian day in TT, from
    /// `tools/verify/`) to ours, converted to TT with the crate's ΔT.
    fn seconds_from_de440(ours: DateTime<Utc>, de440_tt: f64) -> f64 {
        let ut = julian_day(&ours);
        (ut + delta_t_days(ut).unwrap() - de440_tt) * 86_400.0
    }

    // "How it was checked" in docs/design.md: within 0.14 s of DE440.
    #[test]
    fn march_equinox_2026_matches_de440() {
        let off = seconds_from_de440(march_equinox(2026).unwrap(), 2_461_120.116_048_968);
        assert!(off.abs() < 0.2, "{off} s");
    }

    // "The rule" in docs/design.md: a new moon at 10:15 UT on 20 March 2034
    // (rounded to the minute). "How it was checked": within 0.06 s of DE440.
    #[test]
    fn new_moon_20_march_2034() {
        let start = Utc.with_ymd_and_hms(2034, 3, 19, 0, 0, 0).unwrap();
        let moon = next_new_moon(start).unwrap();
        assert_eq!(moon.format("%Y-%m-%d %H").to_string(), "2034-03-20 10");
        let off = seconds_from_de440(moon, 2_464_041.927_608_359);
        assert!(off.abs() < 0.1, "{off} s");
    }

    // The next new moon is strictly after the start, about a month later
    // when the start is just after one.
    #[test]
    fn next_new_moon_is_after_start() {
        let start = Utc.with_ymd_and_hms(2034, 3, 20, 11, 0, 0).unwrap();
        let moon = next_new_moon(start).unwrap();
        let days = (moon - start).num_days();
        assert!((28..=30).contains(&days), "{moon}");
    }

    // Starting at a new moon finds the next one, not the same one again,
    // across years where rounding falls either way.
    #[test]
    fn next_new_moon_from_a_new_moon_is_the_next_one() {
        for year in 2015..2066 {
            let start = Utc.with_ymd_and_hms(year, 4, 1, 0, 0, 0).unwrap();
            let moon = next_new_moon(start).unwrap();
            let next = next_new_moon(moon).unwrap();
            let days = (next - moon).num_days();
            assert!((29..=30).contains(&days), "{moon} then {next}");
        }
    }

    // "Supported range" in docs/design.md: the astronomy stops at the start
    // of the year 3000.
    #[test]
    fn equinox_in_3000_is_err() {
        assert!(march_equinox(2999).is_ok());
        assert!(march_equinox(3000).is_err());
    }
}
