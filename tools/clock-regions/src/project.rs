//! Moving outlines between coordinate systems, with proj4rs.

use anyhow::{Result, anyhow};
use geo::{Coord, LineString, MultiPolygon, Polygon};
use proj4rs::Proj;
use rayon::prelude::*;

/// WGS 84, in degrees: GeoNames', Natural Earth's and the crate's.
pub const WGS84: &str = "+proj=longlat +datum=WGS84";

/// A coordinate system: degrees (longitude, latitude) or metres.
pub struct Crs {
    proj: Proj,
    geographic: bool,
}

impl Crs {
    pub fn new(definition: &str) -> Result<Self> {
        let proj = Proj::from_proj_string(definition).map_err(|e| anyhow!("{definition}: {e}"))?;
        Ok(Self {
            geographic: proj.is_latlong(),
            proj,
        })
    }

    /// A point from `self` in `to`.
    pub fn point(&self, to: &Crs, c: Coord) -> Result<Coord> {
        let (mut x, mut y) = (c.x, c.y);
        if self.geographic {
            (x, y) = (x.to_radians(), y.to_radians());
        }
        let mut p = (x, y, 0.0);
        proj4rs::transform::transform(&self.proj, &to.proj, &mut p)
            .map_err(|e| anyhow!("{e} at {c:?}"))?;
        let (x, y) = if to.geographic {
            (p.0.to_degrees(), p.1.to_degrees())
        } else {
            (p.0, p.1)
        };
        if !x.is_finite() || !y.is_finite() {
            return Err(anyhow!("no projection for {c:?}"));
        }
        Ok(Coord { x, y })
    }

    pub fn ring(&self, to: &Crs, ring: &LineString) -> Result<LineString> {
        ring.0
            .par_iter()
            .map(|&c| self.point(to, c))
            .collect::<Result<Vec<_>>>()
            .map(LineString)
    }

    pub fn polygons(&self, to: &Crs, polygons: &MultiPolygon) -> Result<MultiPolygon> {
        polygons
            .0
            .par_iter()
            .map(|p| {
                Ok(Polygon::new(
                    self.ring(to, p.exterior())?,
                    p.interiors()
                        .iter()
                        .map(|r| self.ring(to, r))
                        .collect::<Result<_>>()?,
                ))
            })
            .collect::<Result<Vec<_>>>()
            .map(MultiPolygon)
    }
}
