//! The packed file the crate reads (`unpack` in `src/clock_regions.rs`):
//! first the fallback, its latitude in 1/100,000 of a degree and its
//! times; then for each region, its name's length and name (UTF-8), its
//! times, its number of polygons, and each polygon as its number of points
//! and each point as the step from the one before (from 0, 0) in longitude
//! and latitude, in 1/100,000 of a degree (about 1 m). Times are the day's
//! start, sunrise and noon, each a byte, 0 for the real sun, or 1 for a
//! clock time, +2 in standard time, +4 for the real sun during the Fast,
//! then the minutes from midnight. Numbers are zigzag varints: 7 bits a
//! byte, low bits first.

use anyhow::{Context, Result, bail};
use geo::{Coord, LineString, MultiPolygon, Polygon};

use crate::config::{Clock, Fallback, Kept, Minutes, SunWord, Times};

/// A clock time, not the real sun.
const CLOCK: u8 = 1;
/// In standard time.
const STANDARD_TIME: u8 = 2;
/// The real sun during the Fast.
const SUN_IN_FAST: u8 = 4;

/// `n` zigzag-encoded, 7 bits a byte, low bits first.
pub fn varint(n: i64, out: &mut Vec<u8>) {
    let mut n = ((n << 1) ^ (n >> 63)) as u64;
    while n >= 0x80 {
        out.push((n & 0x7F) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// In 1/100,000 of a degree.
fn degrees(x: f64) -> i64 {
    (x * 1e5).round_ties_even() as i64
}

fn pack_times(times: &Times, out: &mut Vec<u8>) {
    for kept in [times.day_start, times.sunrise, times.noon] {
        match kept {
            Kept::Sun(_) => out.push(0),
            Kept::Clock(clock) => {
                let mut kind = CLOCK;
                if clock.standard_time {
                    kind |= STANDARD_TIME;
                }
                if clock.sun_in_fast {
                    kind |= SUN_IN_FAST;
                }
                out.push(kind);
                varint(i64::from(clock.clock.0), out);
            }
        }
    }
}

/// The fallback and the regions packed, outer rings only: a polygon with
/// holes is an error.
pub fn pack(fallback: &Fallback, regions: &[(&str, &Times, &MultiPolygon)]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    varint(degrees(fallback.latitude), &mut out);
    pack_times(&fallback.times, &mut out);
    for (name, times, region) in regions {
        let polygons: Vec<&Polygon> = region.iter().filter(|p| p.exterior().0.len() > 1).collect();
        out.push(u8::try_from(name.len()).context("a region name over 255 bytes")?);
        out.extend_from_slice(name.as_bytes());
        pack_times(times, &mut out);
        varint(polygons.len() as i64, &mut out);
        for polygon in polygons {
            if !polygon.interiors().is_empty() {
                bail!(
                    "{name}: a polygon with holes at {:?}",
                    polygon.exterior().0[0]
                );
            }
            let points = &polygon.exterior().0[..polygon.exterior().0.len() - 1];
            varint(points.len() as i64, &mut out);
            let (mut x0, mut y0) = (0, 0);
            for c in points {
                let (x, y) = (degrees(c.x), degrees(c.y));
                varint(x - x0, &mut out);
                varint(y - y0, &mut out);
                (x0, y0) = (x, y);
            }
        }
    }
    Ok(out)
}

/// Reads a packed file from the start.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8> {
        let b = *self.bytes.get(self.at).context("the file ends too soon")?;
        self.at += 1;
        Ok(b)
    }

    fn varint(&mut self) -> Result<i64> {
        let mut value = 0_u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            value |= u64::from(b & 0x7F) << shift;
            if b < 0x80 {
                return Ok((value >> 1) as i64 ^ -((value & 1) as i64));
            }
        }
        bail!("a number too long")
    }

    fn kept(&mut self) -> Result<Kept> {
        let kind = self.byte()?;
        if kind == 0 {
            return Ok(Kept::Sun(SunWord::Sun));
        }
        if kind & CLOCK == 0 || kind > CLOCK | STANDARD_TIME | SUN_IN_FAST {
            bail!("a time of kind {kind}");
        }
        let minutes = u16::try_from(self.varint()?).context("a clock time out of range")?;
        Ok(Kept::Clock(Clock {
            clock: Minutes(minutes),
            standard_time: kind & STANDARD_TIME != 0,
            sun_in_fast: kind & SUN_IN_FAST != 0,
        }))
    }

    fn times(&mut self) -> Result<Times> {
        Ok(Times {
            day_start: self.kept()?,
            sunrise: self.kept()?,
            noon: self.kept()?,
        })
    }
}

/// A region as packed: its name, times and outline.
pub type Packed = (String, Times, MultiPolygon);

/// The fallback and the regions in a packed file, by name.
pub fn unpack(bytes: &[u8]) -> Result<(Fallback, Vec<Packed>)> {
    let mut reader = Reader { bytes, at: 0 };
    let fallback = Fallback {
        latitude: reader.varint()? as f64 / 1e5,
        times: reader.times()?,
    };
    let mut regions = Vec::new();
    while reader.at < bytes.len() {
        let length = reader.byte()?;
        let name = (0..length)
            .map(|_| reader.byte())
            .collect::<Result<Vec<u8>>>()?;
        let times = reader.times()?;
        let mut polygons = Vec::new();
        for _ in 0..reader.varint()? {
            let (mut x, mut y) = (0, 0);
            let mut ring = Vec::new();
            for _ in 0..reader.varint()? {
                x += reader.varint()?;
                y += reader.varint()?;
                ring.push(Coord {
                    x: x as f64 / 1e5,
                    y: y as f64 / 1e5,
                });
            }
            polygons.push(Polygon::new(LineString(ring), vec![]));
        }
        regions.push((String::from_utf8(name)?, times, MultiPolygon(polygons)));
    }
    Ok((fallback, regions))
}
