//! Builds one region from its entry in `clock-regions.toml`.

use std::path::Path;

use anyhow::{Context, Result};
use geo::{Area, BooleanOps, Centroid, MultiPolygon};

use crate::config::{Config, Region, Without};
use crate::fetch;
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

/// Builds `region`, given the regions built before it. Every region goes
/// through the same steps, each on where its field is set ("Method" in
/// tools/clock-regions/README.md): read and join; add `sea`; simplify, against `near`
/// or to `sea_tolerance`; take out each `without`; cut to `clip`.
pub fn build(
    config: &Config,
    region: &Region,
    data: &Path,
    built: &[(&str, &Built)],
) -> Result<Built> {
    let start = std::time::Instant::now();
    let source = &config.sources[&region.source];
    let path = fetch::path(&data.join(&region.source), &source.file)?;
    let from = crs(config, &source.crs)?;
    let projection = crs(config, &region.projection)?;
    let wgs84 = wgs84();
    // Valid already: repaired as read, or joined by the overlay, whose
    // output is valid.
    let land = shape::join(read(&path, &region.select, &source.crs)?);
    let land = from.polygons(&projection, &land)?;
    let outline = match region.sea {
        Some(sea) => shape::with_sea(&land, sea),
        None => land,
    };
    // The generated file holds no holes (`generate::generate`); name each
    // one found.
    for hole in outline.iter().flat_map(|p| p.interiors()) {
        let ring = geo::Polygon::new(hole.clone(), vec![]);
        let at = projection.point(&wgs84, ring.centroid().context("an empty hole")?.0)?;
        eprintln!(
            "{}: a hole of {:.3} km² at {:.4}° N, {:.4}° E",
            region.name,
            ring.unsigned_area() / 1e6,
            at.y,
            at.x
        );
    }
    let (mut out, official) = match (&region.near, region.sea_tolerance) {
        (Some(near), _) => {
            let degrees = wgs84_bounds(&projection, &wgs84, &outline)?;
            let foreign = Outline::new(&neighbours(config, data, near, degrees, &projection)?);
            let simple = shape::simplify(&outline, &foreign, &config.tolerance)?;
            let (border, anywhere) =
                shape::check(&outline, &simple, &foreign, config.tolerance.near);
            eprintln!(
                "{}: within {border:.0} m along land borders, {anywhere:.0} m anywhere",
                region.name
            );
            (simple, Some(outline))
        }
        (None, Some(tolerance)) => (shape::simplify_to(&outline, tolerance), None),
        (None, None) => (outline, None),
    };
    for w in &region.without {
        out = out.difference(&without(config, data, built, w, &projection)?);
    }
    let mut degrees = shape::on_one_side(&projection.polygons(&wgs84, &out)?)?;
    if let Some(b) = region.clip {
        degrees = shape::clip(&degrees, b);
    }
    eprintln!(
        "{}: {} points ({:.1} s)",
        region.name,
        shape::points(&degrees),
        start.elapsed().as_secs_f64()
    );
    Ok(Built { degrees, official })
}

/// The land a `without` takes out, in `projection`: a source's features, or
/// another region's outline as built, the part in its `clip`.
fn without(
    config: &Config,
    data: &Path,
    built: &[(&str, &Built)],
    w: &Without,
    projection: &Crs,
) -> Result<MultiPolygon> {
    match (&w.source, &w.region) {
        (Some(name), _) => {
            let s = &config.sources[name];
            let path = fetch::path(&data.join(name), &s.file)?;
            let wanted = |v: Option<&str>| w.select.is.as_deref() == v;
            let found = features(&path, &w.select, &s.crs, &wanted)?;
            crs(config, &s.crs)?.polygons(projection, &shape::join(found))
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
            wgs84().polygons(projection, &other)
        }
        (None, None) => anyhow::bail!("a `without` with nothing"),
    }
}

/// The outline's bounds in degrees, from its outer rings; all longitudes
/// where it crosses the 180th meridian.
fn wgs84_bounds(projection: &Crs, wgs84: &Crs, land: &MultiPolygon) -> Result<[f64; 4]> {
    let outer = MultiPolygon(
        land.iter()
            .map(|p| geo::Polygon::new(p.exterior().clone(), vec![]))
            .collect(),
    );
    let [w, s, e, n] =
        shape::bounds(&projection.polygons(wgs84, &outer)?).context("an empty outline")?;
    Ok(if e - w > 180.0 {
        [-180.0, s, 180.0, n]
    } else {
        [w, s, e, n]
    })
}

/// The neighbours' land (Natural Earth's countries `codes`), within 2° of
/// `degrees` (enough for the 3 km that matters), in `projection`.
fn neighbours(
    config: &Config,
    data: &Path,
    codes: &[String],
    degrees: [f64; 4],
    projection: &Crs,
) -> Result<MultiPolygon> {
    let n = &config.neighbours;
    let source = &config.sources[&n.source];
    let path = fetch::path(&data.join(&n.source), &source.file)?;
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
    crs(config, &source.crs)?.polygons(projection, &land)
}
