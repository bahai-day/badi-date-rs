//! The packed file the crate reads (`unpack` in `src/clock_regions.rs`):
//! for each region, its name's length and name (UTF-8), its number of
//! polygons, and each polygon as its number of points and each point as the
//! step from the one before (from 0, 0) in longitude and latitude, in
//! 1/100,000 of a degree (about 1 m). Numbers are zigzag varints: 7 bits a
//! byte, low bits first.

use anyhow::{Context, Result, bail};
use geo::{Coord, LineString, MultiPolygon, Polygon};

/// `n` zigzag-encoded, 7 bits a byte, low bits first.
pub fn varint(n: i64, out: &mut Vec<u8>) {
    let mut n = ((n << 1) ^ (n >> 63)) as u64;
    while n >= 0x80 {
        out.push((n & 0x7F) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// The regions packed, outer rings only: a polygon with holes is an error.
pub fn pack(regions: &[(&str, &MultiPolygon)]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for (name, region) in regions {
        let polygons: Vec<&Polygon> = region.iter().filter(|p| p.exterior().0.len() > 1).collect();
        out.push(u8::try_from(name.len()).context("a region name over 255 bytes")?);
        out.extend_from_slice(name.as_bytes());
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
                let (x, y) = (
                    (c.x * 1e5).round_ties_even() as i64,
                    (c.y * 1e5).round_ties_even() as i64,
                );
                varint(x - x0, &mut out);
                varint(y - y0, &mut out);
                (x0, y0) = (x, y);
            }
        }
    }
    Ok(out)
}

/// The regions in a packed file, by name.
pub fn unpack(bytes: &[u8]) -> Result<Vec<(String, MultiPolygon)>> {
    let mut at = 0;
    let mut byte = || -> Result<u8> {
        let b = *bytes.get(at).context("the file ends too soon")?;
        at += 1;
        Ok(b)
    };
    let mut regions = Vec::new();
    loop {
        let length = match byte() {
            Ok(l) => l,
            Err(_) => break,
        };
        let name = (0..length).map(|_| byte()).collect::<Result<Vec<u8>>>()?;
        let mut varint = || -> Result<i64> {
            let mut value = 0_u64;
            for shift in (0..64).step_by(7) {
                let b = byte()?;
                value |= u64::from(b & 0x7F) << shift;
                if b < 0x80 {
                    return Ok((value >> 1) as i64 ^ -((value & 1) as i64));
                }
            }
            bail!("a number too long")
        };
        let mut polygons = Vec::new();
        for _ in 0..varint()? {
            let (mut x, mut y) = (0, 0);
            let mut ring = Vec::new();
            for _ in 0..varint()? {
                x += varint()?;
                y += varint()?;
                ring.push(Coord {
                    x: x as f64 / 1e5,
                    y: y as f64 / 1e5,
                });
            }
            polygons.push(Polygon::new(LineString(ring), vec![]));
        }
        regions.push((String::from_utf8(name)?, MultiPolygon(polygons)));
    }
    Ok(regions)
}
