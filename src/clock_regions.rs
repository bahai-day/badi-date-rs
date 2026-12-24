//! Regions where the Bahá’ís keep clock times instead of the sun, the
//! fallback beyond them, and the times each keeps ("Clock times in the far
//! north and south" in `docs/design.md`). `tools/clock-regions` writes
//! them all into `generated.rs`, the enum [`ClockRegion`] with its docs,
//! the regions' shapes from national boundary data and the times from
//! `docs/clock-regions.toml`; nothing about a region is set here. Which
//! times a place keeps, and how they become a moment: [`SunEvent::at`].

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use chrono_tz::{OffsetComponents, Tz};
use strum::VariantArray;

use crate::{
    BadiDateError, BadiDateLike, BadiMonth, Coordinates, Location, NaiveBadiDate, sun::SunEvent,
};

mod generated;

pub use generated::ClockRegion;
use generated::{FALLBACK, FALLBACK_LATITUDE, REGIONS};

#[cfg(test)]
mod tests;

/// One time a place keeps: the real sun, or a clock time; in standard
/// time, an hour later during daylight saving; with the real sun instead
/// during the Fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rule {
    Sun,
    Clock {
        time: NaiveTime,
        standard_time: bool,
        sun_in_fast: bool,
    },
}

/// The clock time `hours:minutes`, as the generated file writes each time.
pub(crate) const fn clock(hours: u32, minutes: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hours, minutes, 0)
        .expect("the tool writes clock times from 00:00 to 23:59")
}

/// The times a place keeps, one for each [`SunEvent`]: its sunset, when
/// the day begins; its sunrise; and its noon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SunTimes {
    sunset: Rule,
    sunrise: Rule,
    noon: Rule,
}

/// The real sun for every time.
const SUN: SunTimes = SunTimes {
    sunset: Rule::Sun,
    sunrise: Rule::Sun,
    noon: Rule::Sun,
};

impl SunTimes {
    /// The times kept at `coordinates`, in the order [`SunEvent::at`] gives.
    pub(crate) fn at(coordinates: Coordinates) -> SunTimes {
        if let Some(region) = Region::at(coordinates) {
            return region.times;
        }
        if coordinates.latitude().abs() > FALLBACK_LATITUDE {
            return FALLBACK;
        }
        SUN
    }

    /// The rule for `event`.
    pub(crate) fn rule(&self, event: SunEvent) -> Rule {
        match event {
            SunEvent::Sunset => self.sunset,
            SunEvent::Sunrise => self.sunrise,
            SunEvent::Noon => self.noon,
        }
    }
}

impl SunEvent {
    /// This event at `location` on the Gregorian `day`, as the Bahá’ís
    /// there keep it: the sunrise in its morning, its solar noon, or the
    /// sunset in its evening, which ends the Badí‘ date that ends on `day`.
    /// The time kept there ([`SunTimes::at`]) is its region's; outside every
    /// region beyond the fallback's latitude north or south, the
    /// fallback's; elsewhere the real Sun. A clock time is that time on `day`'s clock, unless it is
    /// kept "with the real sun in the Fast": then the real Sun on each day
    /// of ‘Alá, and for the sunset also on the evening before the first, so
    /// the sunsets that begin and end each day of ‘Alá are real. The real
    /// Sun is [`Location::real_sunrise`], [`Location::real_solar_noon`] or
    /// [`Location::real_sunset`].
    pub(crate) fn at(
        self,
        location: Location,
        day: NaiveDate,
    ) -> Result<DateTime<Tz>, BadiDateError> {
        // A day outside the supported range is in no month.
        let in_ala = |day: Option<NaiveDate>| {
            day.and_then(|day| NaiveBadiDate::try_from(day).ok())
                .is_some_and(|date| date.month() == BadiMonth::Ala)
        };
        let in_fast = || in_ala(Some(day)) || self == SunEvent::Sunset && in_ala(day.succ_opt());
        if let Rule::Clock {
            time,
            standard_time,
            sun_in_fast,
        } = SunTimes::at(location.coordinates()).rule(self)
            && !(sun_in_fast && in_fast())
        {
            let moment = location.on_clock(day, time)?;
            return if standard_time {
                in_standard_time(moment)
            } else {
                Ok(moment)
            };
        }
        // No sunrise or sunset is not expected here: the real Sun is kept
        // only where it rises and sets every day (within the fallback's
        // latitude, or a region's rule). An error, not a panic, as the
        // regions and fallback that make it so can change.
        let sun = match self {
            SunEvent::Sunrise => location.real_sunrise(day)?,
            SunEvent::Sunset => location.real_sunset(day)?,
            SunEvent::Noon => return location.real_solar_noon(day),
        };
        sun.ok_or_else(|| location.no_sun_event(self, day))
    }
}

/// The clock time of `moment` read as standard time: an hour later during
/// daylight saving.
fn in_standard_time(moment: DateTime<Tz>) -> Result<DateTime<Tz>, BadiDateError> {
    if moment.offset().dst_offset() == TimeDelta::zero() {
        return Ok(moment);
    }
    moment
        .checked_add_signed(TimeDelta::hours(1))
        .ok_or(BadiDateError::DateNotSupported)
}

impl ClockRegion {
    /// Every region.
    pub const ALL: &'static [ClockRegion] = <Self as VariantArray>::VARIANTS;

    /// The region `coordinates` are in, if any.
    pub(crate) fn at(coordinates: Coordinates) -> Option<ClockRegion> {
        Region::at(coordinates).map(|region| region.region)
    }
}

/// A point, longitude `x` then latitude `y`, in 1/100,000 of a degree, as
/// the regions' points are, and the whole numbers just below and above
/// each. A whole number is at or below `x` exactly when it is at or below
/// `x_down`, and at or above it exactly when it is at or above `x_up`; so
/// for `y`. They fit in an `i32`, as any longitude or latitude in these
/// units does.
#[derive(Clone, Copy, Debug)]
struct Point {
    x: f64,
    y: f64,
    x_down: i32,
    x_up: i32,
    y_down: i32,
    y_up: i32,
}

impl Point {
    fn of(coordinates: Coordinates) -> Self {
        let x = coordinates.longitude() * 1e5;
        let y = coordinates.latitude() * 1e5;
        Self {
            x,
            y,
            x_down: x.floor() as i32,
            x_up: x.ceil() as i32,
            y_down: y.floor() as i32,
            y_up: y.ceil() as i32,
        }
    }

    /// Whether the point is within `bounds`: west, south, east and north.
    fn within(self, [west, south, east, north]: [i32; 4]) -> bool {
        west <= self.x_down && self.x_up <= east && south <= self.y_down && self.y_up <= north
    }
}

/// A polygon's bounds (west, south, east, north) and points, [longitude,
/// latitude], in 1/100,000 of a degree.
struct Polygon {
    bounds: [i32; 4],
    points: &'static [[i32; 2]],
}

/// A region, the times it keeps, the bounds of all its polygons, and its
/// polygons.
struct Region {
    region: ClockRegion,
    times: SunTimes,
    bounds: [i32; 4],
    polygons: &'static [Polygon],
}

impl Region {
    /// The region the coordinates are in, if any. The regions do not overlap.
    fn at(coordinates: Coordinates) -> Option<&'static Region> {
        let point = Point::of(coordinates);
        REGIONS
            .iter()
            .filter(|region| point.within(region.bounds))
            .find(|region| {
                region
                    .polygons
                    .iter()
                    .any(|polygon| point.within(polygon.bounds) && inside(point, polygon.points))
            })
    }
}

/// Whether the point is inside the polygon, by the even-odd rule.
fn inside(point: Point, polygon: &[[i32; 2]]) -> bool {
    let Point {
        x, y, x_down, y_up, ..
    } = point;
    let Some(&[mut xj, mut yj]) = polygon.last() else {
        return false;
    };
    // Each edge runs from the point before, j, to this one, i.
    let mut inside = false;
    for &[xi, yi] in polygon {
        if (yi < y_up) != (yj < y_up)
            && (xi <= x_down || xj <= x_down)
            && f64::from(xi) + (y - f64::from(yi)) * f64::from(xj - xi) / f64::from(yj - yi) < x
        {
            inside = !inside;
        }
        (xj, yj) = (xi, yi);
    }
    inside
}
