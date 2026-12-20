//! Regions where the Badí‘ day begins at a clock time instead of sunset,
//! and the times, as badiDate gives them ("When a day begins" in
//! `docs/design.md`). The regions' shapes are built from national boundary
//! data by `tools/clock-regions` into `clock_regions.bin`; the times follow
//! badiDate's `localBadiDate.ts`.

use std::sync::LazyLock;

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use chrono_tz::{OffsetComponents, Tz};

use crate::{BadiDateError, BadiDateLike, BadiMonth, Coordinates, Location, NaiveBadiDate};

#[cfg(test)]
mod tests;

/// Start of the day (local time) where the day begins at a clock time.
pub(crate) const START_OF_DAY_FALLBACK: NaiveTime = match NaiveTime::from_hms_opt(18, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

/// Sunrise (local time) where the day begins at a clock time.
pub(crate) const SUNRISE_FALLBACK: NaiveTime = match NaiveTime::from_hms_opt(6, 0, 0) {
    Some(time) => time,
    None => NaiveTime::MIN,
};

/// Beyond this latitude, north or south, and outside the clock regions,
/// the day begins at 18:00 ("Clock times in the far north and south" in
/// `docs/design.md`).
pub(crate) const CLOCK_LATITUDE: f64 = 60.0;

/// A region whose national rule sets a clock time. Norway's shape covers
/// only its part south of 60.1° N; Iceland has none. Beyond 60° their 18:00
/// is the same as the fallback's ("Clock times in the far north and south"
/// in `docs/design.md`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClockRegion {
    Canada,
    Finland,
    Norway,
}

/// The westernmost, southernmost, easternmost and northernmost longitude
/// and latitude of some points.
#[derive(Clone, Copy, Debug)]
struct Bounds([f64; 4]);

impl Bounds {
    fn of<'a>(points: impl IntoIterator<Item = &'a [f64; 2]>) -> Self {
        let mut bounds = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        for &[x, y] in points {
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
            ];
        }
        Self(bounds)
    }

    fn contains(&self, longitude: f64, latitude: f64) -> bool {
        let [west, south, east, north] = self.0;
        (west..=east).contains(&longitude) && (south..=north).contains(&latitude)
    }
}

/// A polygon's points, as [longitude, latitude], and its bounds.
struct Polygon {
    points: Vec<[f64; 2]>,
    bounds: Bounds,
}

/// A region, its polygons and the bounds of all of them.
struct Region {
    region: ClockRegion,
    polygons: Vec<Polygon>,
    bounds: Bounds,
}

static REGIONS: LazyLock<Result<Vec<Region>, BadiDateError>> = LazyLock::new(|| {
    unpack(include_bytes!("clock_regions.bin")).map_err(BadiDateError::CalculationFailed)
});

/// Reads `clock_regions.bin`, as `pack` in `tools/clock-regions/build.py`
/// writes it: for each region, its name's length and name, its number of
/// polygons, and each polygon as its number of points and each point as the
/// step from the one before (from 0, 0) in longitude and latitude, in
/// 1/100,000 of a degree. Numbers are zigzag varints.
fn unpack(bytes: &[u8]) -> Result<Vec<Region>, String> {
    let mut reader = Reader { bytes, at: 0 };
    let mut regions = Vec::new();
    while reader.at < bytes.len() {
        let length = usize::from(reader.byte()?);
        let region = match reader.take(length)? {
            b"Canada" => ClockRegion::Canada,
            b"Finland" => ClockRegion::Finland,
            b"Norway" => ClockRegion::Norway,
            name => return Err(format!("unknown region {}", String::from_utf8_lossy(name))),
        };
        let mut polygons = Vec::new();
        for _ in 0..reader.count()? {
            let (mut x, mut y) = (0_i64, 0_i64);
            let mut points = Vec::new();
            for _ in 0..reader.count()? {
                x += reader.varint()?;
                y += reader.varint()?;
                points.push([x as f64 / 1e5, y as f64 / 1e5]);
            }
            let bounds = Bounds::of(&points);
            polygons.push(Polygon { points, bounds });
        }
        let bounds = Bounds::of(polygons.iter().flat_map(|polygon| &polygon.points));
        regions.push(Region {
            region,
            polygons,
            bounds,
        });
    }
    Ok(regions)
}

/// Reads `clock_regions.bin` from the start.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        let byte = *self.bytes.get(self.at).ok_or("the regions end too soon")?;
        self.at += 1;
        Ok(byte)
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], String> {
        let taken = self
            .bytes
            .get(self.at..self.at + length)
            .ok_or("the regions end too soon")?;
        self.at += length;
        Ok(taken)
    }

    /// A zigzag varint: 7 bits a byte, low bits first.
    fn varint(&mut self) -> Result<i64, String> {
        let mut value: u64 = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7F) << shift;
            if byte < 0x80 {
                return Ok((value >> 1) as i64 ^ -((value & 1) as i64));
            }
        }
        Err("a number in the regions is too long".to_string())
    }

    fn count(&mut self) -> Result<i64, String> {
        let count = self.varint()?;
        if count < 0 {
            return Err(format!("a count of {count} in the regions"));
        }
        Ok(count)
    }
}

/// Whether the point is inside the polygon, by the even-odd rule.
fn inside(longitude: f64, latitude: f64, polygon: &[[f64; 2]]) -> bool {
    let (x, y) = (longitude, latitude);
    let mut inside = false;
    let mut j = polygon.len().wrapping_sub(1);
    for (i, &[xi, yi]) in polygon.iter().enumerate() {
        if let Some(&[xj, yj]) = polygon.get(j)
            && (yi < y) != (yj < y)
            && (xi <= x || xj <= x)
            && xi + (y - yi) * (xj - xi) / (yj - yi) < x
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

impl ClockRegion {
    /// The region the coordinates are in, if any. The regions do not overlap.
    pub(crate) fn at(coordinates: Coordinates) -> Result<Option<Self>, BadiDateError> {
        let Coordinates {
            latitude,
            longitude,
        } = coordinates;
        let regions = REGIONS.as_ref().map_err(Clone::clone)?;
        Ok(regions
            .iter()
            .filter(|region| region.bounds.contains(longitude, latitude))
            .find(|region| {
                region.polygons.iter().any(|polygon| {
                    polygon.bounds.contains(longitude, latitude)
                        && inside(longitude, latitude, &polygon.points)
                })
            })
            .map(|region| region.region))
    }

    /// Whether the region keeps a clock time in the evening of `date`. In
    /// Finland, every sunset that begins or ends a day of ‘Alá is the real
    /// one: the evenings that end the last day of Ayyám-i-Há and each day of
    /// ‘Alá.
    pub(crate) fn uses_clock(self, date: NaiveDate) -> bool {
        if self != ClockRegion::Finland {
            return true;
        }
        let Ok(ending) = NaiveBadiDate::try_from(date) else {
            return true;
        };
        let last_of_ayyamiha = ending.month() == BadiMonth::AyyamIHa
            && BadiMonth::AyyamIHa.number_of_days(ending.year()).ok() == Some(ending.day());
        !(ending.month() == BadiMonth::Ala || last_of_ayyamiha)
    }

    /// The clock time at which the day changes in the evening of `date`:
    /// 18:00; in Finland 18:00 standard time, so 19:00 during daylight
    /// saving.
    pub(crate) fn day_change(
        self,
        location: Location,
        date: NaiveDate,
    ) -> Result<DateTime<Tz>, BadiDateError> {
        self.at_time(location, date, START_OF_DAY_FALLBACK)
    }

    /// The sunrise during `date`, which ends in the evening of `ending_on`,
    /// by the national rules: 06:00; in Canada 06:30; in Finland 06:00
    /// standard time, so 07:00 during daylight saving. `None` in Finland
    /// during ‘Alá, where the sunrise is the real one.
    pub(crate) fn sunrise(
        self,
        location: Location,
        date: &NaiveBadiDate,
        ending_on: NaiveDate,
    ) -> Result<Option<DateTime<Tz>>, BadiDateError> {
        let time = match self {
            ClockRegion::Finland if date.month() == BadiMonth::Ala => return Ok(None),
            ClockRegion::Canada => SUNRISE_FALLBACK + TimeDelta::minutes(30),
            _ => SUNRISE_FALLBACK,
        };
        self.at_time(location, ending_on, time).map(Some)
    }

    /// `time` on `date` on the region's clock; in Finland in standard time,
    /// so an hour later during daylight saving.
    fn at_time(
        self,
        location: Location,
        date: NaiveDate,
        time: NaiveTime,
    ) -> Result<DateTime<Tz>, BadiDateError> {
        let moment = location.on_clock(date, time);
        if self == ClockRegion::Finland && moment.offset().dst_offset() != TimeDelta::zero() {
            return moment
                .checked_add_signed(TimeDelta::hours(1))
                .ok_or(BadiDateError::DateNotSupported);
        }
        Ok(moment)
    }
}
