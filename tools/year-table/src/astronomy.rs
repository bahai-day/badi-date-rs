//! The March equinox and new moons:
//! VSOP2013 and ELP/MPP02 from `celestial-ephemeris`, with
//! the apparent location from SOFA (`sofars`). `tools/verify` checks it.
//! All astronomy is crate calls; only vector sums and root finding are ours.

use std::{f64::consts::TAU, fmt::Display};

use celestial_core::{constants::MOON_EMB_MASS_RATIO, matrix::Vector3};
use celestial_ephemeris::{moon::ElpMpp02Moon, planets::Vsop2013Emb};
use celestial_time::{julian::JulianDate, scales::tdb::TDB};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use sofars::{
    astro::{ab, ld},
    consts::{DAYSEC, DC},
    pnp::pn06a,
    ts::dtdb,
    vm::{anp, c2s, pn, rx, rxp},
};
use solar_positioning::delta_t;

use crate::Result;

fn failed(error: impl Display) -> String {
    error.to_string()
}

/// Julian day of the Unix epoch, 1970-01-01 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

/// Julian day of J2000.0, 2000-01-01 12:00.
const J2000: f64 = 2_451_545.0;

/// The moment as a Julian day, in UT (UTC standing in for UT1).
pub(crate) fn julian_day<T: Into<Timestamp> + Clone>(moment: &T) -> f64 {
    let timestamp = moment.clone().into();
    let seconds = timestamp.as_second() as f64 + f64::from(timestamp.subsec_nanosecond()) / 1e9;
    UNIX_EPOCH_JULIAN_DAY + seconds / DAYSEC
}

/// The moment at a Julian day in UT.
pub(crate) fn from_julian_day(julian_day: f64) -> Result<Timestamp> {
    let seconds = (julian_day - UNIX_EPOCH_JULIAN_DAY) * DAYSEC;
    let whole = seconds.floor();
    let nanos = ((seconds - whole) * 1e9).clamp(0.0, 999_999_999.0) as i32;
    Timestamp::new(whole as i64, nanos)
        .map_err(|_| failed(format!("Julian day {julian_day} is out of range")))
}

/// ΔT (TT − UT) in days at a Julian day in UT, from `solar-positioning`.
/// An error from the start of the year 3000, where its estimate ends.
pub(crate) fn delta_t_days(julian_day: f64) -> Result<f64> {
    let decimal_year = 2000.0 + (julian_day - J2000) / 365.25;
    Ok(delta_t::estimate(decimal_year).map_err(failed)? / DAYSEC)
}

/// The March equinox of a Gregorian year: the moment the Sun's apparent
/// longitude is 0.
pub(crate) fn march_equinox(gregorian_year: i32) -> Result<Timestamp> {
    let march_17 = Date::new(gregorian_year as i16, 3, 17)
        .map_err(|_| failed(format!("no 17 March in {gregorian_year}")))?;
    let start = julian_day(
        &TimeZone::UTC
            .to_timestamp(march_17.at(0, 0, 0, 0))
            .map_err(|_| failed(format!("no midnight UTC on {march_17}")))?,
    );
    let delta_t = delta_t_days(start)?;
    let eph = Eph::new();
    let tt = start + delta_t;
    let equinox = find_root(tt, tt + 6.0, |tt| eph.sun_longitude(tt))?;
    from_julian_day(equinox - delta_t)
}

/// Mean synodic month in days, from Meeus, *Astronomical Algorithms*, 2nd
/// ed., eq. 49.1. Only predicts where to search.
const SYNODIC_MONTH: f64 = 29.530_588_861;

/// Days either side of the predicted new moon to search. The prediction
/// was off by at most 1.23 days for starts in every March 2015–2999; a new
/// moon outside the bracket is an error, never a wrong answer.
const NEW_MOON_BRACKET: f64 = 3.0;

/// The `count`-th new moon more than a second after `start`: the moment
/// the Moon's apparent longitude passes the Sun's. The second keeps a
/// search that starts at a new moon, rounded a hair early, from finding it
/// again. The elongation now and the mean month predict the moment; one
/// root search finds it.
pub(crate) fn new_moon_after(start: Timestamp, count: u32) -> Result<Timestamp> {
    let ut = julian_day(&start) + 1.0 / DAYSEC;
    let delta_t = delta_t_days(ut)?;
    let eph = Eph::new();
    let tt = ut + delta_t;
    // Elongation still to go, in [0, 2π) to the first new moon, then a
    // whole turn for each one after it. It always increases, and stays
    // within (−π, π] across the bracket.
    let to_go = f64::from(count) * TAU - anp(eph.elongation(tt)?);
    let predicted = tt + to_go / TAU * SYNODIC_MONTH;
    let new_moon = find_root(
        (predicted - NEW_MOON_BRACKET).max(tt),
        predicted + NEW_MOON_BRACKET,
        |tt| eph.elongation(tt),
    )?;
    // Back to UT with ΔT at the new moon, months after `start`.
    from_julian_day(new_moon - delta_t_days(new_moon - delta_t)?)
}

/// The Sun's and Moon's positions, from the published formulas.
pub struct Eph {
    moon: ElpMpp02Moon,
}

impl Default for Eph {
    fn default() -> Self {
        Self::new()
    }
}

/// The Earth's heliocentric position and velocity, as
/// `Vsop2013Earth::heliocentric_state` computes them (the Earth–Moon
/// barycentre less the Moon's share), and the Moon's geocentric position,
/// with each series run once.
struct EarthState {
    position: Vector3,
    velocity: Vector3,
    moon: Vector3,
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
    pub fn new() -> Self {
        Eph {
            moon: ElpMpp02Moon::new(),
        }
    }

    fn earth_state(&self, tdb: &TDB) -> Result<EarthState> {
        let (emb_position, emb_velocity) = Vsop2013Emb.heliocentric_state(tdb).map_err(failed)?;
        let (moon, moon_velocity) = self.moon.geocentric_state(tdb).map_err(failed)?;
        Ok(EarthState {
            position: emb_position - moon * MOON_EMB_MASS_RATIO,
            velocity: emb_velocity - moon_velocity * MOON_EMB_MASS_RATIO,
            moon,
        })
    }

    /// Apparent direction of the Sun (heliocentric frame: no light-time
    /// shift, Earth's heliocentric velocity).
    fn sun_direction(earth_position: Vector3, earth_velocity: Vector3) -> [f64; 3] {
        let (distance, direction) = pn(&array(-earth_position));
        aberrate(&direction, array(earth_velocity), distance)
    }

    /// Apparent direction of the Moon; `earth` is the state at `tt`.
    fn moon_direction(&self, tt: f64, earth: &EarthState) -> Result<[f64; 3]> {
        // Light time from the Moon (about 1.3 s) in two passes, then exact
        // to well under a microsecond. The first pass, at `tt`, is the
        // Moon's distance in `earth`.
        let light_time = pn(&array(earth.moon)).0 / DC;
        let then = tdb(tt - light_time);
        let moon = self.moon.geocentric_position(&then).map_err(failed)?;
        let earth_then =
            Vsop2013Emb.heliocentric_position(&then).map_err(failed)? - moon * MOON_EMB_MASS_RATIO;
        let (_, from_earth) = pn(&array(moon + earth_then - earth.position));
        let (_, from_sun) = pn(&array(moon + earth_then));
        let (distance, earth_direction) = pn(&array(earth.position));
        let limit = 1e-6 / (distance * distance).max(1.0); // as SOFA ldsun
        let deflected = ld(1.0, from_earth, from_sun, earth_direction, distance, limit);
        Ok(aberrate(&deflected, array(earth.velocity), distance))
    }

    /// Apparent longitude of the Sun, wrapped to (−π, π].
    pub fn sun_longitude(&self, tt: f64) -> Result<f64> {
        let earth = self.earth_state(&tdb(tt))?;
        let sun = Self::sun_direction(earth.position, earth.velocity);
        Ok(wrap(longitude(&true_ecliptic(tt), &sun)))
    }

    /// Moon minus Sun apparent longitude, wrapped to (−π, π].
    pub fn elongation(&self, tt: f64) -> Result<f64> {
        let earth = self.earth_state(&tdb(tt))?;
        let rotation = true_ecliptic(tt);
        let moon = longitude(&rotation, &self.moon_direction(tt, &earth)?);
        let sun = longitude(
            &rotation,
            &Self::sun_direction(earth.position, earth.velocity),
        );
        Ok(wrap(moon - sun))
    }
}

/// Root of an increasing function in [low, high] by the Illinois method (a
/// bracketed secant method): converges in a few steps and never leaves the
/// bracket. Stops when an estimate moves less than 1e-9 day (0.09 ms).
pub fn find_root(mut low: f64, mut high: f64, f: impl Fn(f64) -> Result<f64>) -> Result<f64> {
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
    use std::assert_matches;

    use jiff::{SignedDuration, Timestamp, civil::Date, tz::TimeZone};

    use super::{delta_t_days, julian_day, march_equinox, new_moon_after};

    fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Timestamp {
        let civil = Date::new(year as i16, month as i8, day as i8).unwrap().at(
            hour as i8,
            minute as i8,
            second as i8,
            0,
        );
        TimeZone::UTC.to_timestamp(civil).unwrap()
    }

    fn within_second(got: Timestamp, second: Timestamp) {
        assert!(
            second <= got && got < second + SignedDuration::from_secs(1),
            "{got}, expected {second}"
        );
    }

    // In 2026 the equinox is at 14:45:57 UT on
    // 20 March.
    #[test]
    fn march_equinox_2026() {
        let second = utc(2026, 3, 20, 14, 45, 57);
        within_second(march_equinox(2026).unwrap(), second);
    }

    /// Seconds from JPL DE440's moment (a Julian day in TT, from
    /// `tools/verify/`) to ours, converted to TT with the crate's ΔT.
    fn seconds_from_de440(ours: Timestamp, de440_tt: f64) -> f64 {
        let ut = julian_day(&ours);
        (ut + delta_t_days(ut).unwrap() - de440_tt) * 86_400.0
    }

    // Within 0.14 s of DE440.
    #[test]
    fn march_equinox_2026_matches_de440() {
        let off = seconds_from_de440(march_equinox(2026).unwrap(), 2_461_120.116_048_968);
        assert!(off.abs() < 0.2, "{off} s");
    }

    // A new moon at 10:15 UT on 20 March 2034
    // (rounded to the minute), within 0.06 s of DE440.
    #[test]
    fn new_moon_20_march_2034() {
        let start = utc(2034, 3, 19, 0, 0, 0);
        let moon = new_moon_after(start, 1).unwrap();
        assert_eq!(
            moon.to_zoned_datetime(TimeZone::UTC)
                .strftime("%Y-%m-%d %H")
                .to_string(),
            "2034-03-20 10"
        );
        let off = seconds_from_de440(moon, 2_464_041.927_608_359);
        assert!(off.abs() < 0.1, "{off} s");
    }

    // The eighth new moon after Naw-Rúz 191 ends (sunset in Ṭihrán about
    // 14:52 UT, 20 March 2034) is the one before the Birth of the Báb on
    // 12 November in the World Centre table: 11 November 2034, 01:16 UT in
    // DE440 (`tools/verify/`).
    #[test]
    fn eighth_new_moon_after_naw_ruz_191() {
        let start = utc(2034, 3, 20, 15, 0, 0);
        let moon = new_moon_after(start, 8).unwrap();
        let off = seconds_from_de440(moon, 2_464_277.553_764_109);
        assert!(off.abs() < 0.1, "{off} s");
    }

    // The next new moon is strictly after the start, about a month later
    // when the start is just after one.
    #[test]
    fn next_new_moon_is_after_start() {
        let start = utc(2034, 3, 20, 11, 0, 0);
        let moon = new_moon_after(start, 1).unwrap();
        let days = (moon - start).as_secs() / 86_400;
        assert!((28..=30).contains(&days), "{moon}");
    }

    // Starting at a new moon finds the next one, not the same one again,
    // across years where rounding falls either way.
    #[test]
    fn next_new_moon_from_a_new_moon_is_the_next_one() {
        for year in 2015..2066 {
            let start = utc(year, 4, 1, 0, 0, 0);
            let moon = new_moon_after(start, 1).unwrap();
            let next = new_moon_after(moon, 1).unwrap();
            let days = (next - moon).as_secs() / 86_400;
            assert!((29..=30).contains(&days), "{moon} then {next}");
        }
    }

    // The astronomy stops at the start
    // of the year 3000.
    #[test]
    fn equinox_in_3000_is_err() {
        assert_matches!(march_equinox(2999), Ok(_));
        assert_matches!(march_equinox(3000), Err(_));
    }
}
