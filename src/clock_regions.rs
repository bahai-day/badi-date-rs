//! Regions where the Bahá’ís keep clock times instead of the sun, the
//! fallback beyond them, and the times each keeps; the rules and why the
//! fallback starts at 60° are in "Clock times in the far north and south" in
//! `docs/clock-regions.md`. `tools/clock-regions` writes them all
//! into `generated.rs`: the enum [`ClockRegion`] with its docs and list,
//! the regions' shapes from national boundary data and the times from
//! `docs/clock-regions.toml`; nothing about a region is set here. Which
//! times a place keeps, and how they become a moment: [`SunEvent::at`].

use jiff::{
    ZonedDateTime,
    civil::{Date, Time},
};

use crate::{BadiDate, BadiDateLike, BadiMonth, Coordinates, Error, Location, sun::SunEvent};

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
        time: Time,
        standard_time: bool,
        sun_in_fast: bool,
    },
}

/// The clock time `hours:minutes`, as the generated file writes each time.
pub(crate) const fn clock(hours: u32, minutes: u32) -> Time {
    Time::constant(hours as i8, minutes as i8, 0, 0)
}

/// The times a place keeps: its sunset, when the day begins, and its
/// sunrise. Noon goes with the sunrise ([`SunEvent::by_clock`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SunTimes {
    sunset: Rule,
    sunrise: Rule,
}

/// The clock time the day begins at where there is no place to give the
/// sunset ([`BadiDateTime`](crate::BadiDateTime)): the fallback's.
pub(crate) const DEFAULT_SUNSET: Time = match FALLBACK.sunset {
    Rule::Clock { time, .. } => time,
    Rule::Sun => panic!("the fallback's sunset must be a clock time"),
};

/// The real sun for every time.
const SUN: SunTimes = SunTimes {
    sunset: Rule::Sun,
    sunrise: Rule::Sun,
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
        }
    }
}

impl SunEvent {
    /// This event at `location` on the Gregorian `day`, as the Bahá’ís there
    /// keep it: the sunrise in its morning, or the sunset in its evening,
    /// which ends the Badí‘ date that ends on `day`. The time kept there
    /// ([`SunTimes::at`]) is its region's; outside every region beyond the
    /// fallback's latitude north or south, the fallback's; elsewhere the real
    /// Sun. A clock time is that time on `day`'s clock, unless it is kept
    /// "with the real sun in the Fast": then the real Sun on each day of
    /// ‘Alá’, and for the sunset also on the evening before the first, so the
    /// sunsets that begin and end each day of ‘Alá’ are real. The real Sun is
    /// [`Location::real_sunrise`] or [`Location::real_sunset`].
    pub(crate) fn at(self, location: &Location, day: Date) -> Result<ZonedDateTime, Error> {
        if let Some((time, standard_time)) = self.by_clock(location, day) {
            let moment = location.on_clock(day, time)?;
            return if standard_time {
                location.in_standard_time(moment, time)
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
        };
        sun.ok_or_else(|| location.no_sun_event(self, day))
    }

    /// The clock time this event goes by at `location` on the Gregorian `day`,
    /// and whether it is in standard time; `None` when it goes by the real Sun.
    /// Noon goes with the sunrise ([`Location::noon`]).
    pub(crate) fn by_clock(self, location: &Location, day: Date) -> Option<(Time, bool)> {
        match SunTimes::at(location.coordinates()).rule(self) {
            Rule::Clock {
                time,
                standard_time,
                sun_in_fast,
            } if !(sun_in_fast && self.in_fast(day)) => Some((time, standard_time)),
            _ => None,
        }
    }

    /// Whether this event on the Gregorian `day` begins or falls in the Fast:
    /// the sunrise on each day of ‘Alá’, or the sunsets that begin and end
    /// each. A day outside the supported range is in no month.
    fn in_fast(self, day: Date) -> bool {
        let in_ala =
            |day: Date| BadiDate::try_from(day).is_ok_and(|date| date.month() == BadiMonth::Ala);
        match self {
            SunEvent::Sunrise => in_ala(day),
            SunEvent::Sunset => in_ala(day) || day.tomorrow().is_ok_and(in_ala),
        }
    }
}

impl ClockRegion {
    /// The region `coordinates` are in, if any.
    pub(crate) fn at(coordinates: Coordinates) -> Option<ClockRegion> {
        Region::at(coordinates).map(|region| region.region)
    }

    /// The region's polygons, each a closed ring of points, the last
    /// repeating the first. The regions' polygons have no holes. Each call
    /// builds a new list. `examples/clock_regions_geojson.rs` writes every
    /// region as GeoJSON, to draw on a map.
    pub fn polygons(self) -> Vec<Vec<Coordinates>> {
        Region::of(self)
            .polygons
            .iter()
            .map(|polygon| {
                polygon
                    .points
                    .iter()
                    .chain(polygon.points.first())
                    .map(|&[x, y]| point(x, y))
                    .collect()
            })
            .collect()
    }

    /// The region's bounds: its south-west and north-east corners. A region
    /// that crosses the 180th meridian, such as Alaska, has its south-west
    /// corner east of its north-east one.
    pub fn bounds(self) -> [Coordinates; 2] {
        let region = Region::of(self);
        let [_, south, _, north] = region.bounds;
        // Each polygon's longitudes, west to east, joined where they overlap.
        let mut spans: Vec<Longitudes> = region
            .polygons
            .iter()
            .map(|polygon| {
                let [west, _, east, _] = polygon.bounds;
                Longitudes { west, east }
            })
            .collect();
        spans.sort_unstable();
        let mut joined: Vec<Longitudes> = Vec::new();
        for span in spans {
            match joined.last_mut() {
                Some(last) if span.west <= last.east => last.east = last.east.max(span.east),
                _ => joined.push(span),
            }
        }
        // The bounds leave out the widest stretch of longitude with no
        // polygon: the one across the 180th meridian, unless one between
        // two polygons is wider.
        let (Some(first), Some(last)) = (joined.first(), joined.last()) else {
            unreachable!("every region has a polygon, checked as the crate compiles")
        };
        let (mut west, mut east) = (first.west, last.east);
        let mut widest = FULL_CIRCLE - (east - west);
        for (before, after) in joined.iter().zip(joined.iter().skip(1)) {
            let stretch = after.west - before.east;
            if stretch > widest {
                (widest, west, east) = (stretch, after.west, before.east);
            }
        }
        [point(west, south), point(east, north)]
    }
}

/// A stretch of longitude, in 1/100,000 of a degree. Sorts from west to east.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Longitudes {
    west: i32,
    east: i32,
}

/// 360°, in 1/100,000 of a degree.
const FULL_CIRCLE: i32 = 36_000_000;

/// The point at longitude `x` and latitude `y`, stored in 1/100,000 of a
/// degree.
fn point(x: i32, y: i32) -> Coordinates {
    Coordinates::new(f64::from(y) / 1e5, f64::from(x) / 1e5).expect(
        "every stored point and bound is within ±90° and ±180°, checked as the crate compiles",
    )
}

/// Whether a longitude `x` and latitude `y`, in 1/100,000 of a degree, are
/// within ±180° and ±90°, as [`Coordinates::new`] accepts them.
const fn in_range(x: i32, y: i32) -> bool {
    x.abs() <= FULL_CIRCLE / 2 && y.abs() <= FULL_CIRCLE / 4
}

/// Checks the generated region data as the crate compiles, so a mistake in
/// it stops the build instead of panicking in a program that uses the crate.
/// The `expect` and `unreachable!` calls in this module rely on what it
/// checks:
/// - every [`ClockRegion`] has an entry in `REGIONS`, which `Region::of`
///   finds;
/// - every entry has at least one polygon, which [`ClockRegion::bounds`]
///   needs;
/// - every point and bound is within ±180° longitude and ±90° latitude, so
///   `point` can make each one into [`Coordinates`].
///
/// Code run at compile time cannot use `for`, or `==` on the enum.
const _: () = {
    // Every ClockRegion has an entry in REGIONS.
    let mut v = 0;
    while v < ClockRegion::ALL.len() {
        let mut found = false;
        let mut r = 0;
        while r < REGIONS.len() {
            if REGIONS[r].region as u8 == ClockRegion::ALL[v] as u8 {
                found = true;
            }
            r += 1;
        }
        assert!(found, "a ClockRegion with no entry in REGIONS");
        v += 1;
    }
    // Every entry has a polygon, and its bounds, each polygon's bounds and
    // every point are in range.
    let mut r = 0;
    while r < REGIONS.len() {
        let region = &REGIONS[r];
        assert!(!region.polygons.is_empty(), "a region with no polygons");
        let [west, south, east, north] = region.bounds;
        assert!(
            in_range(west, south) && in_range(east, north),
            "bounds out of range"
        );
        let mut p = 0;
        while p < region.polygons.len() {
            let polygon = &region.polygons[p];
            let [west, south, east, north] = polygon.bounds;
            assert!(
                in_range(west, south) && in_range(east, north),
                "bounds out of range"
            );
            let mut i = 0;
            while i < polygon.points.len() {
                let [x, y] = polygon.points[i];
                assert!(in_range(x, y), "a point out of range");
                i += 1;
            }
            p += 1;
        }
        r += 1;
    }
};

/// The coordinates as the regions' points are stored: [longitude, latitude],
/// in 1/100,000 of a degree, which [`Coordinates::new`] rounds to.
fn stored(coordinates: Coordinates) -> [i32; 2] {
    [coordinates.longitude(), coordinates.latitude()].map(|degrees| (degrees * 1e5).round() as i32)
}

/// Whether the point is within `bounds`: west, south, east and north.
fn within([x, y]: [i32; 2], [west, south, east, north]: [i32; 4]) -> bool {
    (west..=east).contains(&x) && (south..=north).contains(&y)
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
    /// `region`'s entry.
    fn of(region: ClockRegion) -> &'static Region {
        REGIONS
            .iter()
            .find(|entry| entry.region == region)
            .expect("every ClockRegion has an entry, checked as the crate compiles")
    }

    /// The region the coordinates are in, if any. The regions do not overlap.
    fn at(coordinates: Coordinates) -> Option<&'static Region> {
        let point = stored(coordinates);
        REGIONS
            .iter()
            .filter(|region| within(point, region.bounds))
            .find(|region| {
                region
                    .polygons
                    .iter()
                    .any(|polygon| within(point, polygon.bounds) && inside(point, polygon.points))
            })
    }
}

/// Whether the point is inside the polygon, by the even-odd rule.
fn inside([x, y]: [i32; 2], polygon: &[[i32; 2]]) -> bool {
    let Some(&[mut xj, mut yj]) = polygon.last() else {
        return false;
    };
    // Each edge runs from the point before, j, to this one, i.
    let mut inside = false;
    for &[xi, yi] in polygon {
        if (yi < y) != (yj < y) && (xi <= x || xj <= x) {
            // The edge is west of the point, at the point's latitude, if
            // (xj − xi) × (y − yi) ÷ (yj − yi) is less than x − xi:
            // multiplied out, to stay in whole numbers.
            let edge = i64::from(y - yi) * i64::from(xj - xi);
            let point = i64::from(x - xi) * i64::from(yj - yi);
            let west = if yi < yj { edge < point } else { edge > point };
            inside ^= west;
        }
        (xj, yj) = (xi, yi);
    }
    inside
}
