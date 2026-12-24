//! The places that test the regions (`tests/data/clock-region-places.tsv`):
//! GeoNames' populated places near the official borders, each with its
//! rule from the official, unsimplified outlines ("Checks" in README.md).

use std::path::Path;

use anyhow::{Context, Result};
use geo::Coord;
use rayon::prelude::*;

use crate::config::{By, Places, Region};
use crate::fetch;
use crate::project::Crs;
use crate::shape::Outline;

pub const HEADER: &str =
    "# Populated places near the clock regions' borders, from GeoNames (CC BY 4.0,
# https://www.geonames.org), each with its rule from the official borders; built by
# tools/clock-regions (README.md there).
name\tcountry\tlatitude\tlongitude\ttime_zone\trule
";

/// A GeoNames place.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub time_zone: String,
}

/// A region's official outline, in its metric CRS, for the places.
pub struct Official<'a> {
    pub region: &'a Region,
    pub outline: Outline,
    pub crs: Crs,
}

/// GeoNames' places in `places.countries`, downloaded into `folder` the
/// first time: populated places (feature class P) at or north of
/// `min_latitude`, with a time zone, only in `admin1` where it names one.
pub fn geonames(places: &Places, folder: &Path) -> Result<Vec<Place>> {
    let lists = places
        .countries
        .par_iter()
        .map(|code| {
            let path = folder.join(format!("{code}.txt"));
            if !path.exists() {
                fetch::download(
                    &format!("https://download.geonames.org/export/dump/{code}.zip"),
                    folder,
                    &format!("{code}.txt"),
                )?;
            }
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            Ok(parse(
                &text,
                places,
                places.admin1.get(code).map(String::as_str),
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(lists.into_iter().flatten().collect())
}

/// The places in one GeoNames country file.
pub fn parse(text: &str, places: &Places, admin1: Option<&str>) -> Vec<Place> {
    text.lines()
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            let latitude: f64 = c.get(4)?.parse().ok()?;
            let longitude: f64 = c.get(5)?.parse().ok()?;
            let time_zone = *c.get(17)?;
            if *c.get(6)? != "P"
                || latitude < places.min_latitude
                || time_zone.is_empty()
                || admin1.is_some_and(|a| c.get(10) != Some(&a))
            {
                return None;
            }
            Some(Place {
                name: c[1].to_string(),
                country: c[8].to_string(),
                latitude,
                longitude,
                time_zone: time_zone.to_string(),
            })
        })
        .collect()
}

/// The lines of the places file for `found`: each place near an official
/// border or in the latitude band, with its rule, in `regions`' order;
/// beyond `clock_latitude`, the fallback's.
pub fn lines(
    found: &[Place],
    places: &Places,
    clock_latitude: f64,
    regions: &[&Region],
    officials: &[Official],
) -> Result<Vec<String>> {
    let wgs84 = crate::region::wgs84();
    let lines = found
        .par_iter()
        .map(|place| {
            let at = Coord {
                x: place.longitude,
                y: place.latitude,
            };
            let mut distance = f64::INFINITY;
            let mut inside = Vec::with_capacity(officials.len());
            for official in officials {
                let c = wgs84.point(&official.crs, at)?;
                distance = distance.min(official.outline.distance(c));
                inside.push(official.outline.contains(c));
            }
            let [south, north] = places.band;
            if !(distance < places.within || (south..=north).contains(&place.latitude))
                || distance < places.too_close
            {
                return Ok(None);
            }
            // A place whose country disagrees with the official borders is
            // an error in the gazetteer, such as rounded coordinates.
            let disagrees = officials.iter().zip(&inside).any(|(official, &inside)| {
                let rule = official
                    .region
                    .places
                    .as_ref()
                    .expect("an official outline has places");
                let kept = official.region.clip.is_none_or(|[w, s, e, n]| {
                    (w..e).contains(&place.longitude) && (s..n).contains(&place.latitude)
                });
                inside != (rule.countries.contains(&place.country) && kept)
            });
            if disagrees {
                return Ok(None);
            }
            Ok(Some(format!(
                "{}\t{}\t{}\t{}\t{}\t{}",
                place.name,
                place.country,
                repr(place.latitude),
                repr(place.longitude),
                place.time_zone,
                rule(place, places, clock_latitude, regions, officials, &inside)
            )))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(lines.into_iter().flatten().collect())
}

/// The rule of the first region that holds the place and has one; else the
/// fallback by latitude.
fn rule<'a>(
    place: &Place,
    places: &'a Places,
    clock_latitude: f64,
    regions: &[&'a Region],
    officials: &[Official],
    inside: &[bool],
) -> &'a str {
    for region in regions {
        let Some(p) = &region.places else { continue };
        let Some(rule) = &p.rule else { continue };
        let holds = match p.by {
            By::Outline => officials
                .iter()
                .zip(inside)
                .any(|(o, &inside)| std::ptr::eq(o.region, *region) && inside),
            By::Country => {
                p.countries.contains(&place.country)
                    && p.from_latitude.is_none_or(|l| place.latitude >= l)
            }
        };
        if holds {
            return rule;
        }
    }
    if place.latitude > clock_latitude {
        &places.beyond_fallback_latitude
    } else {
        &places.within_fallback_latitude
    }
}

/// A number as Python writes it (`repr`): shortest round trip, always with
/// a decimal point, in exponent form below 1e-4 or from 1e16.
pub fn repr(x: f64) -> String {
    if x != 0.0 && !(1e-4..1e16).contains(&x.abs()) {
        let s = format!("{x:e}");
        let (mantissa, exponent) = s.split_once('e').expect("{:e} has an exponent");
        let (sign, digits) = exponent
            .strip_prefix('-')
            .map_or(("+", exponent), |d| ("-", d));
        return format!("{mantissa}e{sign}{digits:0>2}");
    }
    let s = format!("{x}");
    if s.contains('.') { s } else { format!("{s}.0") }
}
