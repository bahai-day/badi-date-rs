//! Regions where the Bahá’ís keep clock times instead of the sun, the
//! fallback beyond them, and the times each keeps ("Clock times in the far
//! north and south" in `docs/design.md`). `tools/clock-regions` writes
//! them all into `clock_regions.bin`, the regions' shapes from national
//! boundary data and the times from `docs/clock-regions.toml`; nothing about
//! a region is set here. [`Crossing::at`] turns the time kept for a
//! crossing into a moment.

use std::sync::LazyLock;

use chrono::{DateTime, NaiveDate, NaiveTime, TimeDelta};
use chrono_tz::{OffsetComponents, Tz};
use strum::VariantArray;

use crate::{
    BadiDateError, BadiDateLike, BadiMonth, Coordinates, Location, NaiveBadiDate, sun::Crossing,
};

#[cfg(test)]
mod tests;

/// One time a place keeps: the real sun, or a clock time; in standard
/// time, an hour later during daylight saving; with the real sun instead
/// during the Fast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kept {
    Sun,
    Clock {
        time: NaiveTime,
        standard_time: bool,
        sun_in_fast: bool,
    },
}

/// The times a place keeps, one for each [`Crossing`]: when the day begins
/// (at its sunset), its sunrise and its noon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Times {
    day_start: Kept,
    sunrise: Kept,
    noon: Kept,
}

/// The real sun for every time.
const SUN: Times = Times {
    day_start: Kept::Sun,
    sunrise: Kept::Sun,
    noon: Kept::Sun,
};

impl Times {
    /// The times kept at `coordinates`, in the order [`Crossing::at`] gives.
    pub(crate) fn at(coordinates: Coordinates) -> Times {
        if let Some(region) = Region::at(coordinates) {
            return region.times;
        }
        if coordinates.latitude().abs() > REGIONS.latitude {
            return REGIONS.fallback;
        }
        SUN
    }

    /// The time kept for `crossing`.
    pub(crate) fn kept(&self, crossing: Crossing) -> Kept {
        match crossing {
            Crossing::Sunset => self.day_start,
            Crossing::Sunrise => self.sunrise,
            Crossing::Noon => self.noon,
        }
    }
}

impl Crossing {
    /// This crossing at `location` on the Gregorian `day`, as the Bahá’ís
    /// there keep it: the sunrise in its morning, its solar noon, or the
    /// sunset in its evening, which ends the Badí‘ date that ends on `day`.
    /// The time kept there ([`Times::at`]) is its region's; outside every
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
        let in_fast = || in_ala(Some(day)) || self == Crossing::Sunset && in_ala(day.succ_opt());
        if let Kept::Clock {
            time,
            standard_time,
            sun_in_fast,
        } = Times::at(location.coordinates()).kept(self)
            && !(sun_in_fast && in_fast())
        {
            let moment = location.on_clock(day, time);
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
            Crossing::Sunrise => location.real_sunrise(day)?,
            Crossing::Sunset => location.real_sunset(day)?,
            Crossing::Noon => return location.real_solar_noon(day),
        };
        sun.ok_or_else(|| location.no_crossing(self, day))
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

/// A region whose National Spiritual Assembly sets times differently from
/// the crate's fallback (the fallback is in "Every country's rule" below),
/// or keeps the real sun where the fallback would not. Each region is the territory as
/// the civil government that defines it by law sets it, simplified only to
/// keep the crate small, at sea; each variant names its sources. More
/// regions may be added.
///
/// The shapes are lossy, simplified copies of the official ones, made only
/// for this crate. For the shapes themselves, use the cited sources. The
/// tool that downloads the sources and builds the shapes, and its method,
/// are published so anyone can rebuild them or report an error:
/// <https://github.com/bahai-day/badi-date-rs/tree/main/tools/clock-regions>.
///
/// ```
/// use badi_date::ClockRegion;
///
/// assert!(ClockRegion::ALL.contains(&ClockRegion::UnitedKingdom));
/// ```
///
/// # Every country's rule
///
/// Written by the tool from `docs/clock-regions.toml`.
///
#[doc = include_str!("clock_regions/docs/countries.md")]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, VariantArray)]
#[non_exhaustive]
pub enum ClockRegion {
    #[doc = include_str!("clock_regions/docs/alaska.md")]
    Alaska,

    #[doc = include_str!("clock_regions/docs/canada.md")]
    Canada,

    #[doc = include_str!("clock_regions/docs/finland.md")]
    Finland,

    #[doc = include_str!("clock_regions/docs/iceland.md")]
    Iceland,

    #[doc = include_str!("clock_regions/docs/norway.md")]
    Norway,

    #[doc = include_str!("clock_regions/docs/united_kingdom.md")]
    UnitedKingdom,
}

impl ClockRegion {
    /// Every region.
    pub const ALL: &'static [ClockRegion] = <Self as VariantArray>::VARIANTS;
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

/// A region, the times it keeps, its polygons and the bounds of all of
/// them.
struct Region {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "which region it is, checked by the tests")
    )]
    region: ClockRegion,
    times: Times,
    polygons: Vec<Polygon>,
    bounds: Bounds,
}

impl Region {
    /// The region the coordinates are in, if any. The regions do not overlap.
    fn at(coordinates: Coordinates) -> Option<&'static Region> {
        let latitude = coordinates.latitude();
        let longitude = coordinates.longitude();
        REGIONS
            .regions
            .iter()
            .filter(|region| region.bounds.contains(longitude, latitude))
            .find(|region| {
                region.polygons.iter().any(|polygon| {
                    polygon.bounds.contains(longitude, latitude)
                        && inside(longitude, latitude, &polygon.points)
                })
            })
    }
}

/// The fallback and the regions.
struct Regions {
    /// Outside every region beyond this latitude north or south, the
    /// fallback's times are kept.
    latitude: f64,
    fallback: Times,
    regions: Vec<Region>,
}

static REGIONS: LazyLock<Regions> = LazyLock::new(|| {
    unpack(include_bytes!("clock_regions.bin")).expect("embedded clock regions must be valid")
});

/// Reads `clock_regions.bin`, as `pack` in `tools/clock-regions/src/pack.rs`
/// writes it: the fallback's latitude, in 1/100,000 of a degree, and its
/// times; then for each region, its name's length and name, its times, its
/// number of polygons, and each polygon as its number of points and each
/// point as the step from the one before (from 0, 0) in longitude and
/// latitude, in 1/100,000 of a degree. Numbers are zigzag varints.
fn unpack(bytes: &[u8]) -> Result<Regions, String> {
    let mut reader = Reader { bytes, at: 0 };
    let latitude = reader.varint()? as f64 / 1e5;
    let fallback = reader.times()?;
    let mut regions = Vec::new();
    while reader.at < bytes.len() {
        let length = usize::from(reader.byte()?);
        let region = match reader.take(length)? {
            b"Alaska" => ClockRegion::Alaska,
            b"Canada" => ClockRegion::Canada,
            b"Finland" => ClockRegion::Finland,
            b"Iceland" => ClockRegion::Iceland,
            b"Norway" => ClockRegion::Norway,
            b"United Kingdom" => ClockRegion::UnitedKingdom,
            name => return Err(format!("unknown region {}", String::from_utf8_lossy(name))),
        };
        let times = reader.times()?;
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
            times,
            polygons,
            bounds,
        });
    }
    Ok(Regions {
        latitude,
        fallback,
        regions,
    })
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

    /// One time: a byte, 0 for the real sun, or 1 for a clock time, +2 in
    /// standard time, +4 for the real sun during the Fast; then the
    /// minutes from midnight.
    fn kept(&mut self) -> Result<Kept, String> {
        let kind = self.byte()?;
        if kind == 0 {
            return Ok(Kept::Sun);
        }
        if kind & 1 == 0 || kind > 7 {
            return Err(format!("a time of kind {kind} in the regions"));
        }
        let minutes = self.varint()?;
        let time = u32::try_from(minutes)
            .ok()
            .and_then(|minutes| minutes.checked_mul(60))
            .and_then(|seconds| NaiveTime::from_num_seconds_from_midnight_opt(seconds, 0))
            .ok_or_else(|| format!("a clock time of {minutes} minutes in the regions"))?;
        Ok(Kept::Clock {
            time,
            standard_time: kind & 2 != 0,
            sun_in_fast: kind & 4 != 0,
        })
    }

    /// When the day begins, sunrise and noon.
    fn times(&mut self) -> Result<Times, String> {
        Ok(Times {
            day_start: self.kept()?,
            sunrise: self.kept()?,
            noon: self.kept()?,
        })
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
