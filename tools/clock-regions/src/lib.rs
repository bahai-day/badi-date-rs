//! Builds badi-date's clock regions (`src/clock_regions.bin`) from national
//! boundary data, and the places that test them
//! (`tests/data/clock-region-places.tsv`). Sources and regions:
//! `clock-regions.toml`; the method: `README.md`.

pub mod config;
pub mod docs;
pub mod fetch;
pub mod pack;
pub mod places;
pub mod project;
pub mod read;
pub mod region;
pub mod shape;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use geo::{Area, BooleanOps, MultiPolygon};
use rayon::prelude::*;

use crate::config::{By, Config};
use crate::places::Official;
use crate::project::Crs;
use crate::region::Built;
use crate::shape::Outline;

/// Builds the regions into `output`, the test places into `places`, and
/// the crate's docs on the regions into `docs_dir`.
pub fn run(
    config: &Path,
    data: &Path,
    output: &Path,
    places_path: &Path,
    docs_dir: &Path,
) -> Result<()> {
    let config = Config::read(config)?;
    std::fs::create_dir_all(docs_dir)
        .with_context(|| format!("creating {}", docs_dir.display()))?;
    for (name, text) in docs::all(&config) {
        let path = docs_dir.join(name);
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    eprintln!("wrote the docs in {}", docs_dir.display());
    let (built, found) = rayon::join(
        || build_all(&config, data),
        || places::geonames(&config.places, &data.join("geonames")),
    );
    let built = built?;
    let packed = config
        .regions
        .iter()
        .map(|r| {
            Ok((
                r.name.as_str(),
                config.times(&r.name)?,
                &built[r.name.as_str()].degrees,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let bytes = pack::pack(&config.fallback, &packed)?;
    std::fs::write(output, &bytes).with_context(|| format!("writing {}", output.display()))?;
    eprintln!("wrote {} {} KB", output.display(), bytes.len() / 1000);

    let officials = config
        .regions
        .iter()
        .filter(|r| r.places.as_ref().is_some_and(|p| p.by == By::Outline))
        .map(|r| {
            let official = built[r.name.as_str()]
                .official
                .as_ref()
                .context("by outline needs an official outline")?;
            Ok(Official {
                region: r,
                outline: Outline::new(official),
                crs: region::crs(&config, &r.metric)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let regions: Vec<_> = config.regions.iter().collect();
    let lines = places::lines(
        &found?,
        &config.places,
        config.fallback.latitude,
        &regions,
        &officials,
    )?;
    let mut text = places::HEADER.to_string();
    text.push_str(&lines.join("\n"));
    text.push('\n');
    std::fs::write(places_path, text)
        .with_context(|| format!("writing {}", places_path.display()))?;
    eprintln!("wrote {} {} places", places_path.display(), lines.len());
    Ok(())
}

/// Every region, those that need no other region at once, then the rest
/// as the regions they need are built.
fn build_all<'a>(config: &'a Config, data: &Path) -> Result<BTreeMap<&'a str, Built>> {
    let mut built: BTreeMap<&str, Built> = BTreeMap::new();
    while built.len() < config.regions.len() {
        let ready: Vec<_> = config
            .regions
            .iter()
            .filter(|r| !built.contains_key(r.name.as_str()))
            .filter(|r| {
                r.without
                    .iter()
                    .filter_map(|w| w.region.as_deref())
                    .all(|n| built.contains_key(n))
            })
            .collect();
        anyhow::ensure!(!ready.is_empty(), "regions that need each other");
        let before: Vec<(&str, &Built)> = built.iter().map(|(n, b)| (*n, b)).collect();
        let new = ready
            .par_iter()
            .map(|r| {
                region::build(config, r, data, &before)
                    .with_context(|| r.name.clone())
                    .map(|b| (r.name.as_str(), b))
            })
            .collect::<Result<Vec<_>>>()?;
        built.extend(new);
    }
    Ok(built)
}

/// For each region in either packed file: its points in each, and how far
/// apart they are (metres) and how much area is in one only (km²), in a
/// Lambert equal-area projection centred on the region.
pub fn compare(a: &Path, b: &Path) -> Result<()> {
    let shapes = |path: &Path| -> Result<Vec<(String, MultiPolygon)>> {
        let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
        let (_, regions) = pack::unpack(&bytes)?;
        Ok(regions
            .into_iter()
            .map(|(name, _, polygons)| (name, polygons))
            .collect())
    };
    let (a, b) = (shapes(a)?, shapes(b)?);
    let wgs84 = region::wgs84();
    let mut names: Vec<&str> = a.iter().chain(&b).map(|(n, _)| n.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let empty = MultiPolygon(vec![]);
    for name in names {
        let find = |list: &'_ [(String, MultiPolygon)]| {
            list.iter().find(|(n, _)| n == name).map(|(_, p)| p.clone())
        };
        let (pa, pb) = (
            find(&a).unwrap_or_else(|| empty.clone()),
            find(&b).unwrap_or_else(|| empty.clone()),
        );
        let both = MultiPolygon(pa.0.iter().chain(&pb.0).cloned().collect());
        let Some([w, s, e, n]) = shape::bounds(&both) else {
            continue;
        };
        let laea = Crs::new(&format!(
            "+proj=laea +lat_0={} +lon_0={} +ellps=WGS84",
            (s + n) / 2.0,
            (w + e) / 2.0
        ))?;
        let (ma, mb) = (wgs84.polygons(&laea, &pa)?, wgs84.polygons(&laea, &pb)?);
        let apart = shape::farthest(&ma, &Outline::new(&mb), |_| true).max(shape::farthest(
            &mb,
            &Outline::new(&ma),
            |_| true,
        ));
        let only = ma.xor(&mb).unsigned_area() / 1e6;
        println!(
            "{name}: {} / {} points, {:.0} / {:.0} km²; {apart:.0} m apart at most, {only:.1} km² in one only",
            shape::points(&pa),
            shape::points(&pb),
            ma.unsigned_area() / 1e6,
            mb.unsigned_area() / 1e6,
        );
    }
    Ok(())
}
