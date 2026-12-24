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
        .expect("clock times are built as the crate compiles, so a bad one stops the build")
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
        let mut spans: Vec<[i32; 2]> = region
            .polygons
            .iter()
            .map(|polygon| [polygon.bounds[0], polygon.bounds[2]])
            .collect();
        spans.sort_unstable();
        let mut joined: Vec<[i32; 2]> = Vec::new();
        for [west, east] in spans {
            match joined.last_mut() {
                Some(last) if west <= last[1] => last[1] = last[1].max(east),
                _ => joined.push([west, east]),
            }
        }
        // The bounds leave out the widest stretch of longitude with no
        // polygon: the one across the 180th meridian, unless one between
        // two polygons is wider.
        let (Some(first), Some(last)) = (joined.first(), joined.last()) else {
            unreachable!("every region has a polygon, checked as the crate compiles")
        };
        let (mut west, mut east) = (first[0], last[1]);
        let mut widest = FULL_CIRCLE - (east - west);
        for pair in joined.windows(2) {
            let stretch = pair[1][0] - pair[0][1];
            if stretch > widest {
                (widest, west, east) = (stretch, pair[1][0], pair[0][1]);
            }
        }
        [point(west, south), point(east, north)]
    }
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

/// Checks the generated region data while the crate compiles, so a mistake
/// in it stops the build instead of panicking in a program that uses the
/// crate.
///
/// Rust works out the value of every constant as it compiles. This one has
/// no name (`_`) and no value (`()`): it exists only so the compiler runs
/// this block, and nothing of it is in the compiled crate. A failed
/// `assert!` here is a compile error carrying its message, so `cargo
/// check`, `cargo test` and `cargo publish` all stop.
///
/// It proves what the `expect` and `unreachable!` calls in this module rely
/// on:
/// - every [`ClockRegion`] has an entry in `REGIONS`, which `Region::of`
///   finds;
/// - every entry has at least one polygon, which [`ClockRegion::bounds`]
///   needs;
/// - every point and bound is within ±180° longitude and ±90° latitude, so
///   `point` can make each one into [`Coordinates`].
///
/// Code run at compile time cannot use `for` or `==` on the enum, as both
/// call trait methods, so it loops with `while` and compares each variant
/// by its number (`as u8`).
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
    /// `region`'s entry.
    fn of(region: ClockRegion) -> &'static Region {
        REGIONS
            .iter()
            .find(|entry| entry.region == region)
            .expect("every ClockRegion has an entry, checked as the crate compiles")
    }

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
