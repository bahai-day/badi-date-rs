//! Builds one region from its entry in `clock-regions.toml`.

use std::path::Path;

use anyhow::{Context, Result};
use geo::{Area, BooleanOps, Centroid, MultiPolygon};

use crate::config::{Config, Region};
use crate::fetch::fetch;
use crate::project::Crs;
use crate::read::{features, read};
use crate::shape::{self, Outline};

/// A region as built: its outline in degrees, and its official outline in
/// its metric CRS where it is simplified from one.
pub struct Built {
    pub degrees: MultiPolygon,
    pub official: Option<MultiPolygon>,
}

pub fn wgs84() -> Crs {
    Crs::new(crate::project::WGS84).expect("WGS84 is a valid PROJ string")
}

pub fn crs(config: &Config, name: &str) -> Result<Crs> {
    Crs::new(config.proj(name)?)
}

/// Builds `region`, given the regions built before it.
pub fn build(
    config: &Config,
    region: &Region,
    data: &Path,
    built: &[(&str, &Built)],
) -> Result<Built> {
    let start = std::time::Instant::now();
    let source = &config.sources[&region.source];
    let path = fetch(source, &data.join(&region.source))?;
    let from = crs(config, &source.crs)?;
    let metric = crs(config, &region.metric)?;
    let wgs84 = wgs84();
    let land = shape::join(read(&path, &region.select, &source.crs)?);
    // Valid already: repaired as read, or joined by the overlay, whose
    // output is valid.
    let land = from.polygons(&metric, &land)?;
    let (metric_out, official) = if let Some(near) = &region.near {
        let degrees = wgs84_bounds(&metric, &wgs84, &land)?;
        let foreign = Outline::new(&neighbours(config, data, near, degrees, &metric)?);
        let simple = shape::simplify(&land, &foreign, &config.tolerance)?;
        // The packed file holds no holes (`pack`); name each one found.
        for hole in land.iter().flat_map(|p| p.interiors()) {
            let ring = geo::Polygon::new(hole.clone(), vec![]);
            let at = metric.point(&wgs84, ring.centroid().context("an empty hole")?.0)?;
            eprintln!(
                "{}: a hole of {:.3} km² at {:.4}° N, {:.4}° E",
                region.name,
                ring.unsigned_area() / 1e6,
                at.y,
                at.x
            );
        }
        let (border, anywhere) = shape::check(&land, &simple, &foreign, config.tolerance.near);
        eprintln!(
            "{}: {} points; within {border:.0} m along land borders, {anywhere:.0} m anywhere ({:.1} s)",
            region.name,
            shape::points(&simple),
            start.elapsed().as_secs_f64()
        );
        (simple, Some(land))
    } else {
        let sea = region.sea.context("a region needs near or sea")?;
        let tolerance = region.sea_tolerance.context("sea needs sea_tolerance")?;
        let mut out = shape::with_sea(&land, sea, tolerance);
        for w in &region.without {
            let other = match (&w.source, &w.region) {
                (Some(s), _) => {
                    let s = &config.sources[s];
                    let path = fetch(s, &data.join(w.source.as_deref().unwrap_or_default()))?;
                    let wanted = |v: Option<&str>| w.select.is.as_deref() == v;
                    let found = features(&path, &w.select, &s.crs, &wanted)?;
                    crs(config, &s.crs)?.polygons(&metric, &shape::join(found))?
                }
                (None, Some(name)) => {
                    let (_, other) = built
                        .iter()
                        .find(|(n, _)| n == name)
                        .with_context(|| format!("no region {name}"))?;
                    let other = match w.clip {
                        Some(b) => shape::clip(&other.degrees, b),
                        None => other.degrees.clone(),
                    };
                    wgs84.polygons(&metric, &other)?
                }
                (None, None) => anyhow::bail!("{}: a `without` with nothing", region.name),
            };
            out = out.difference(&other);
        }
        (out, None)
    };
    let mut degrees = shape::on_one_side(&metric.polygons(&wgs84, &metric_out)?)?;
    if let Some(b) = region.clip {
        degrees = shape::clip(&degrees, b);
    }
    if region.near.is_none() {
        eprintln!(
            "{}: {} points ({:.1} s)",
            region.name,
            shape::points(&degrees),
            start.elapsed().as_secs_f64()
        );
    }
    Ok(Built { degrees, official })
}

/// The outline's bounds in degrees, from its outer rings; all longitudes
/// where it crosses the 180th meridian.
fn wgs84_bounds(metric: &Crs, wgs84: &Crs, land: &MultiPolygon) -> Result<[f64; 4]> {
    let outer = MultiPolygon(
        land.iter()
            .map(|p| geo::Polygon::new(p.exterior().clone(), vec![]))
            .collect(),
    );
    let [w, s, e, n] =
        shape::bounds(&metric.polygons(wgs84, &outer)?).context("an empty outline")?;
    Ok(if e - w > 180.0 {
        [-180.0, s, 180.0, n]
    } else {
        [w, s, e, n]
    })
}

/// The neighbours' land (Natural Earth's countries `codes`), within 2° of
/// `degrees` (enough for the 3 km that matters), in `metric`.
fn neighbours(
    config: &Config,
    data: &Path,
    codes: &[String],
    degrees: [f64; 4],
    metric: &Crs,
) -> Result<MultiPolygon> {
    let n = &config.neighbours;
    let source = &config.sources[&n.source];
    let path = fetch(source, &data.join(&n.source))?;
    let select = crate::config::Select {
        field: Some(n.field.clone()),
        ..Default::default()
    };
    let wanted = |v: Option<&str>| v.is_some_and(|v| codes.iter().any(|c| c == v));
    let land = MultiPolygon(
        features(&path, &select, &source.crs, &wanted)?
            .into_iter()
            .flatten()
            .collect(),
    );
    let [w, s, e, n] = degrees;
    let land = shape::clip(
        &land,
        [
            (w - 2.0).max(-180.0),
            (s - 2.0).max(-90.0),
            (e + 2.0).min(180.0),
            (n + 2.0).min(90.0),
        ],
    );
    crs(config, &source.crs)?.polygons(metric, &land)
}
