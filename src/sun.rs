//! Where the Sun is: its rising, setting, solar noon and solar midnight at a
//! point on Earth, and the mean solar noon, from `solar-positioning`.
//! [`Location`](crate::Location) decides which evening
//! or morning is wanted; this module finds the crossing in it.

use std::fmt::Display;

use jiff::{SignedDuration, Timestamp, ZonedDateTime};
use solar_positioning::{
    Horizon, Location as SolarLocation, SolarEvents, SolarPositions, delta_t, time::JulianDate,
};

use crate::{BadiDateError, Coordinates};

#[cfg(test)]
mod tests;

/// Seconds in a day.
const DAY_SECONDS: f64 = 86_400.0;

/// Julian day of the Unix epoch, 1970-01-01 00:00 UTC.
const UNIX_EPOCH_JULIAN_DAY: f64 = 2_440_587.5;

/// Julian day of J2000.0, 2000-01-01 12:00.
const J2000: f64 = 2_451_545.0;

/// How far from the textbook sunset the precise one may be: 20 minutes, as
/// a fraction of a day. The textbook sunset is within 3 minutes of the
/// precise one to 60° north and south, 2015 to 2800.
const GUESS_MARGIN: f64 = 20.0 / 1440.0;

/// The second point of the first straight line: 30 seconds after the
/// guess, as a fraction of a day.
const FIRST_STEP: f64 = 30.0 / DAY_SECONDS;

/// The search stops when a step is shorter than this: 0.01 seconds, as a
/// fraction of a day.
const STEP_PRECISION: f64 = 0.01 / DAY_SECONDS;

/// Straight lines before the search gives up.
const MAX_STEPS: usize = 8;

/// The textbook sunset is used this close to the equator; beyond it, the
/// full search alone.
const GUESS_LATITUDE: f64 = 60.0;

/// The moment as a Julian day, in UT (UTC standing in for UT1).
fn julian_day(timestamp: Timestamp) -> f64 {
    let seconds = timestamp.as_second() as f64 + f64::from(timestamp.subsec_nanosecond()) / 1e9;
    UNIX_EPOCH_JULIAN_DAY + seconds / DAY_SECONDS
}

/// The moment at a Julian day in UT.
fn from_julian_day(julian_day: f64) -> Result<Timestamp, BadiDateError> {
    if !julian_day.is_finite() {
        return Err(BadiDateError::CalculationFailed(format!(
            "Julian day {julian_day} is not a number"
        )));
    }
    let seconds = (julian_day - UNIX_EPOCH_JULIAN_DAY) * DAY_SECONDS;
    let whole = seconds.floor();
    let nanos = ((seconds - whole) * 1e9).clamp(0.0, 999_999_999.0) as i32;
    // Outside Jiff's range only for input outside the astronomy's own range:
    // ΔT is estimated only to the year 3000 (`delta_t_seconds`).
    Timestamp::new(whole as i64, nanos).map_err(BadiDateError::from_jiff_range)
}

/// ΔT (TT − UT) in seconds at a Julian day in UT, from `solar-positioning`.
/// [`BadiDateError::DateNotSupported`] before the year −500 and from the
/// start of the year 3000, where its estimate ends: its only errors.
fn delta_t_seconds(julian_day: f64) -> Result<f64, BadiDateError> {
    let decimal_year = 2000.0 + (julian_day - J2000) / 365.25;
    delta_t::estimate(decimal_year).map_err(|_| BadiDateError::DateNotSupported)
}

/// The coordinates as `solar-positioning` takes them. A function, not a
/// `From`, which would make its type part of the crate's public API.
fn solar_location(coordinates: Coordinates) -> SolarLocation {
    SolarLocation {
        latitude: coordinates.latitude(),
        longitude: coordinates.longitude(),
    }
}

/// The first moment `search` finds after `start`, up to and including `end`,
/// on `start`'s clock. `search` is one of `solar-positioning`'s, given the
/// start and end as Julian days and ΔT.
fn first_between<E: Display>(
    start: ZonedDateTime,
    end: ZonedDateTime,
    search: impl FnOnce(SolarEvents, f64, f64, f64) -> Result<Option<f64>, E>,
) -> Result<Option<ZonedDateTime>, BadiDateError> {
    let start_day = julian_day(start.timestamp());
    let end_day = julian_day(end.timestamp());
    let delta_t = delta_t_seconds(start_day)?;
    // Coordinates and ΔT are checked before this internal search; its
    // callers always pass a start before the end.
    // The search can still fail inside `solar-positioning` (a non-finite
    // position, its evaluation limit), which this crate cannot rule out.
    search(SolarEvents::new(), start_day, end_day, delta_t)
        .map_err(|error| BadiDateError::CalculationFailed(error.to_string()))?
        .map(|day| Ok(from_julian_day(day)?.to_zoned_datetime(start.time_zone().clone())))
        .transpose()
}

/// When the Sun crosses the meridian at `longitude` nearest `mean`, when the
/// mean Sun does. The Sun is always within 17 minutes of the mean one, so it
/// always crosses in the half hour on each side.
fn meridian_crossing_near(
    longitude: f64,
    mean: ZonedDateTime,
) -> Result<ZonedDateTime, BadiDateError> {
    let margin = SignedDuration::from_mins(30);
    let start = mean
        .checked_sub(margin)
        .map_err(BadiDateError::from_jiff_range)?;
    let end = mean
        .checked_add(margin)
        .map_err(BadiDateError::from_jiff_range)?;
    let crossing = first_between(start, end, |events, from, to, delta_t| {
        events.next_transit_from_julian(from, to, longitude, delta_t)
    })?;
    Ok(crossing.expect("the Sun crosses every meridian once a day"))
}

/// Which of the Sun's crossings of the horizon, the Sun's centre 50′ below a
/// sea-level horizon: rising or setting. The crate's one name for each, real
/// or kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SunEvent {
    Sunrise,
    Sunset,
}

impl SunEvent {
    /// The Sun's first crossing at `coordinates` after `start`, up to and
    /// including `end`, by `solar-positioning`'s search. On `start`'s clock.
    pub(crate) fn find(
        self,
        coordinates: Coordinates,
        start: ZonedDateTime,
        end: ZonedDateTime,
    ) -> Result<Option<ZonedDateTime>, BadiDateError> {
        let location = solar_location(coordinates);
        let horizon = Horizon::SunriseSunset;
        first_between(start, end, |events, from, to, delta_t| match self {
            SunEvent::Sunrise => events.next_rise_from_julian(from, to, location, delta_t, horizon),
            SunEvent::Sunset => events.next_set_from_julian(from, to, location, delta_t, horizon),
        })
    }
}

impl Coordinates {
    /// The solar noon here nearest `mean`, the mean one.
    pub(crate) fn solar_noon_near(
        self,
        mean: ZonedDateTime,
    ) -> Result<ZonedDateTime, BadiDateError> {
        meridian_crossing_near(self.longitude(), mean)
    }

    /// The solar midnight here nearest `mean`, the mean one: the solar noon
    /// half the world around.
    pub(crate) fn solar_midnight_near(
        self,
        mean: ZonedDateTime,
    ) -> Result<ZonedDateTime, BadiDateError> {
        let longitude = self.longitude();
        meridian_crossing_near(longitude - 180.0_f64.copysign(longitude), mean)
    }

    /// The Sun's first rise here after `start`, up to and including `end`.
    pub(crate) fn sunrise_between(
        self,
        start: ZonedDateTime,
        end: ZonedDateTime,
    ) -> Result<Option<ZonedDateTime>, BadiDateError> {
        SunEvent::Sunrise.find(self, start, end)
    }

    /// The Sun's first set here after `start`, up to and including `end`.
    /// To 60° north and south, from the textbook sunset
    /// (`estimated_sunset`) by `sunset_near`; if that finds none in the
    /// range, the whole range by the full search.
    pub(crate) fn sunset_between(
        self,
        start: ZonedDateTime,
        end: ZonedDateTime,
    ) -> Result<Option<ZonedDateTime>, BadiDateError> {
        let from = julian_day(start.timestamp());
        if self.latitude().abs() <= GUESS_LATITUDE
            && let Some(guess) = self.estimated_sunset(from - GUESS_MARGIN)
            && let Some(sunset) = self.sunset_near(guess, delta_t_seconds(from)?)
        {
            let sunset = from_julian_day(sunset)?.to_zoned_datetime(start.time_zone().clone());
            // Outside the range only when the caller's range excludes the
            // evening's sunset; the callers pass a whole evening.
            if start < sunset && sunset <= end {
                return Ok(Some(sunset));
            }
        }
        SunEvent::Sunset.find(self, start, end)
    }

    /// The mean solar noon here nearest to the moment `clock_noon`: when the
    /// mean Sun crosses the meridian, without the equation of time (within
    /// 17 minutes of the true one). Each evening's sunset is looked for from
    /// one to the next, as SunCalc counts a day's sunset from its solar
    /// noon; the clock only picks which day.
    pub(crate) fn mean_solar_noon(
        self,
        clock_noon: ZonedDateTime,
    ) -> Result<ZonedDateTime, BadiDateError> {
        // J2000 is noon at Greenwich; the meridian at `longitude` sees it
        // `longitude / 360` of a day earlier.
        let days = (julian_day(clock_noon.timestamp()) - J2000 + self.longitude() / 360.0).round();
        Ok(from_julian_day(J2000 + days - self.longitude() / 360.0)?
            .to_zoned_datetime(clock_noon.time_zone().clone()))
    }

    /// How far the Sun's centre is above the sunset horizon (50′ below a
    /// sea-level horizon), in degrees, here at Julian day `julian_day`
    /// (UT): SPA from `solar-positioning`, unrefracted and topocentric, as
    /// its sunset search uses.
    fn sun_above_horizon(self, julian_day: f64, delta_t: f64) -> f64 {
        let time = JulianDate::new(julian_day, delta_t)
            .expect("the solar search must use a valid Julian date and ΔT");
        let position = SolarPositions::new()
            .at_from_julian(time, solar_location(self), 0.0, None)
            .expect("the solar search must use valid coordinates and sea-level elevation");
        position.elevation_angle() - Horizon::SunriseSunset.elevation_angle()
    }

    /// The sunset within 20 minutes of `guess` (Julian day, UT): straight
    /// lines through the Sun's exact heights (`sun_above_horizon`), each
    /// from the last two points to where it crosses the horizon, until a
    /// step is under 0.01 seconds. Near sunset the Sun sinks at an almost
    /// steady rate, so a few heights are enough. `None` if the Sun is not
    /// setting there or the steps do not settle.
    fn sunset_near(self, guess: f64, delta_t: f64) -> Option<f64> {
        let (mut before, mut last) = (guess, guess + FIRST_STEP);
        let mut height_before = self.sun_above_horizon(before, delta_t);
        let mut height = self.sun_above_horizon(last, delta_t);
        // From the textbook guess every search settles in a few steps
        // (`sunsets_on_the_grid`); the bound and the two checks are for a
        // guess far from the sunset (`the_search_from_a_wrong_guess_gives_up`).
        for _ in 0..MAX_STEPS {
            // Setting: the height falls as time goes on.
            let slope = (height - height_before) / (last - before);
            if slope >= 0.0 || !slope.is_finite() {
                return None;
            }
            let next = last - height / slope;
            if (next - guess).abs() > GUESS_MARGIN {
                return None;
            }
            if (next - last).abs() < STEP_PRECISION {
                return Some(next);
            }
            (before, height_before) = (last, height);
            last = next;
            height = self.sun_above_horizon(last, delta_t);
        }
        None
    }

    /// The first sunset here from Julian day `from` (UT), by the sunrise
    /// equation as SunCalc 1.9.0 has it
    /// (<https://github.com/mourner/suncalc/blob/v1.9.0/suncalc.js>, from the
    /// formulas at <https://aa.quae.nl/en/reken/zonpositie.html>, both
    /// retrieved 2026-12-27), with the perihelion's drift against
    /// the equinox added: 1.71954° a century, the difference between the
    /// Sun's mean longitude and mean anomaly rates in Meeus, "Astronomical
    /// Algorithms", 2nd ed., chapter 25. `None` where the Sun does not set.
    fn estimated_sunset(self, from: f64) -> Option<f64> {
        let latitude = self.latitude();
        let longitude = self.longitude();
        let day = (from - J2000).floor();
        // Days in turn until one's sunset is at or after `from`: the first is
        // always before it and the fourth always after.
        (-1..=2)
            .find_map(|offset| {
                let j_star = day + f64::from(offset) - longitude / 360.0;
                let anomaly = (357.5291 + 0.985_600_28 * j_star).rem_euclid(360.0);
                let m = anomaly.to_radians();
                let centre = 1.9148 * m.sin() + 0.02 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin();
                let perihelion = 102.9372 + 1.719_54 / 36_525.0 * j_star;
                let ecliptic_longitude = (anomaly + centre + 180.0 + perihelion).to_radians();
                let transit =
                    J2000 + j_star + 0.0053 * m.sin() - 0.0069 * (2.0 * ecliptic_longitude).sin();
                let sin_declination = ecliptic_longitude.sin() * 23.4397_f64.to_radians().sin();
                let cos_declination = (1.0 - sin_declination * sin_declination).sqrt();
                let phi = latitude.to_radians();
                let cos_hour_angle = ((-0.833_f64).to_radians().sin()
                    - phi.sin() * sin_declination)
                    / (phi.cos() * cos_declination);
                if !(-1.0..=1.0).contains(&cos_hour_angle) {
                    return Some(None);
                }
                let sunset = transit + cos_hour_angle.acos().to_degrees() / 360.0;
                (sunset >= from).then_some(Some(sunset))
            })
            .flatten()
    }
}
