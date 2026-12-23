//! `clock-regions.toml`: the sources, regions and rules, as data.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// West, south, east and north, in degrees.
pub type Bounds = [f64; 4];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub tolerance: Tolerance,
    pub crs: BTreeMap<String, String>,
    pub sources: BTreeMap<String, Source>,
    pub neighbours: Neighbours,
    pub regions: Vec<Region>,
    pub places: Places,
    pub rulings: Vec<Ruling>,
}

/// A country's Bahá’í rule for when the day begins, or that none was
/// found, with its sources; written into the crate's docs (`docs.rs`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ruling {
    pub country: String,
    /// The rule in short, for the table of countries.
    pub rule: String,
    /// What the crate does there, for the table of countries.
    pub in_crate: String,
    /// The region built from it, by its name in `[[regions]]`.
    pub region: Option<String>,
    /// The region's docs' first paragraph.
    pub summary: Option<String>,
    pub sources: Vec<Citation>,
}

/// One source: what it is (with any quote), its address, when it was
/// downloaded, and the credit it asks for.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    pub kind: Kind,
    pub text: String,
    pub url: String,
    pub retrieved: Option<String>,
    pub credit: Option<String>,
}

/// What a source supports: the Bahá’í rule, the boundary's law, or the
/// boundary's data.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Rule,
    Boundary,
    Data,
}

/// In metres.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    pub near: f64,
    pub border: f64,
    pub sea: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub url: Option<String>,
    /// A Geonorge dataset, ordered through its download API.
    pub geonorge: Option<String>,
    pub file: String,
    pub crs: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Neighbours {
    pub source: String,
    pub field: String,
}

/// Which features of a source to read.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Select {
    pub layer: Option<String>,
    pub field: Option<String>,
    pub is: Option<String>,
    /// Only features whose northernmost point is north of this.
    pub reaches_north_of: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub name: String,
    #[serde(default = "yes")]
    pub pack: bool,
    pub source: String,
    #[serde(flatten)]
    pub select: Select,
    pub clip: Option<Bounds>,
    pub metric: String,
    pub near: Option<Vec<String>>,
    pub sea: Option<f64>,
    pub sea_tolerance: Option<f64>,
    #[serde(default)]
    pub without: Vec<Without>,
    pub keep: Option<Bounds>,
    pub places: Option<RegionPlaces>,
}

fn yes() -> bool {
    true
}

/// Land taken out of a region: a source's features, or another region's
/// outline as built here, cut to `clip`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Without {
    pub source: Option<String>,
    #[serde(flatten)]
    pub select: Select,
    pub region: Option<String>,
    pub clip: Option<Bounds>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Outline,
    Country,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionPlaces {
    pub by: By,
    pub countries: Vec<String>,
    pub from_latitude: Option<f64>,
    pub rule: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Places {
    pub countries: Vec<String>,
    #[serde(default)]
    pub admin1: BTreeMap<String, String>,
    pub min_latitude: f64,
    pub within: f64,
    pub band: [f64; 2],
    pub too_close: f64,
    pub clock_latitude: f64,
    pub beyond: String,
    pub otherwise: String,
}

impl Config {
    pub fn read(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let config: Self =
            toml::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
        config.check()?;
        Ok(config)
    }

    /// The PROJ string of a CRS: EPSG:4326 built in, the rest from `[crs]`.
    pub fn proj(&self, name: &str) -> Result<&str> {
        if name == "EPSG:4326" {
            return Ok(crate::project::WGS84);
        }
        self.crs
            .get(name)
            .map(String::as_str)
            .with_context(|| format!("no [crs] entry for {name}"))
    }

    /// Every name the regions use is defined, and each region is built one
    /// way.
    fn check(&self) -> Result<()> {
        let crs = |name: &str| self.proj(name).map(|_| ());
        let source = |name: &str| {
            if self.sources.contains_key(name) {
                Ok(())
            } else {
                bail!("no source {name}")
            }
        };
        for s in self.sources.values() {
            crs(&s.crs)?;
            if s.url.is_some() == s.geonorge.is_some() {
                bail!("source {} needs one of url or geonorge", s.file);
            }
        }
        source(&self.neighbours.source)?;
        for (i, r) in self.regions.iter().enumerate() {
            source(&r.source)?;
            crs(&r.metric)?;
            match (&r.near, r.sea, r.sea_tolerance) {
                (Some(_), None, None) | (None, Some(_), Some(_)) => {}
                _ => bail!(
                    "region {}: give either near, or sea with sea_tolerance",
                    r.name
                ),
            }
            for w in &r.without {
                match (&w.source, &w.region) {
                    (Some(s), None) => source(s)?,
                    (None, Some(name)) => {
                        if !self.regions[..i].iter().any(|r| &r.name == name) {
                            bail!("region {}: {name} must come before it", r.name);
                        }
                    }
                    _ => bail!(
                        "region {}: each `without` needs one of source or region",
                        r.name
                    ),
                }
            }
        }
        for ruling in &self.rulings {
            if let Some(name) = &ruling.region
                && !self.regions.iter().any(|r| r.pack && &r.name == name)
            {
                bail!("ruling for {}: no packed region {name}", ruling.country);
            }
            if ruling.region.is_some() != ruling.summary.is_some() {
                bail!("ruling for {}: a region needs a summary, and only a region", ruling.country);
            }
        }
        for r in self.regions.iter().filter(|r| r.pack) {
            let rulings = self
                .rulings
                .iter()
                .filter(|ruling| ruling.region.as_deref() == Some(r.name.as_str()))
                .count();
            if rulings != 1 {
                bail!("region {}: {rulings} rulings, not one", r.name);
            }
        }
        Ok(())
    }
}
