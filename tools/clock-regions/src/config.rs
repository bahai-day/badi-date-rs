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
    pub fallback: Fallback,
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
    pub the_crate: String,
    /// The region built from it, by its name in `[[regions]]`.
    pub region: Option<String>,
    /// Where the region is, to begin its docs.
    pub area: Option<String>,
    /// More on the region, after its times in its docs.
    pub note: Option<String>,
    /// The times the region keeps, by the rule.
    pub times: Option<SunTimes>,
    pub sources: Vec<Citation>,
}

/// The times kept beyond `latitude` north or south, outside every region.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fallback {
    pub latitude: f64,
    pub times: SunTimes,
}

/// The times a place keeps: its sunset, when the day begins; its sunrise;
/// and its noon.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SunTimes {
    pub sunset: Rule,
    pub sunrise: Rule,
    pub noon: Rule,
}

/// One time: the real sun (`"sun"`), or a clock time.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum Rule {
    Sun(SunWord),
    Clock(Clock),
}

/// The word `"sun"`: the real sunset, sunrise or noon.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub enum SunWord {
    #[serde(rename = "sun")]
    Sun,
}

/// A clock time, `"HH:MM"`; in standard time, an hour later during
/// daylight saving; the real sun instead during the Fast: for sunset, the
/// sunsets that begin and end each day of ‘Alá, and for sunrise and noon,
/// each day of ‘Alá.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub clock: Minutes,
    #[serde(default)]
    pub standard_time: bool,
    #[serde(default)]
    pub sun_in_fast: bool,
}

/// Minutes from midnight, read from `"HH:MM"`, 00:00 to 23:59.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub struct Minutes(pub u16);

impl TryFrom<String> for Minutes {
    type Error = String;

    fn try_from(text: String) -> std::result::Result<Self, String> {
        let bad = || format!("{text:?} is not a clock time, HH:MM");
        let (hours, minutes) = text.split_once(':').ok_or_else(bad)?;
        let digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
        if !digits(hours) || !digits(minutes) {
            return Err(bad());
        }
        let hours: u16 = hours.parse().map_err(|_| bad())?;
        let minutes: u16 = minutes.parse().map_err(|_| bad())?;
        if hours > 23 || minutes > 59 {
            return Err(bad());
        }
        Ok(Self(hours * 60 + minutes))
    }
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
    /// The format a Geonorge dataset is ordered in, by Geonorge's name.
    pub format: Option<String>,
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

/// A region and its build steps, each on where its field is set: the
/// comments above `[[regions]]` in `clock-regions.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub name: String,
    pub source: String,
    #[serde(flatten)]
    pub select: Select,
    pub projection: String,
    pub near: Option<Vec<String>>,
    pub sea: Option<f64>,
    pub sea_tolerance: Option<f64>,
    #[serde(default)]
    pub without: Vec<Without>,
    /// The part kept, in degrees: west, south, east, north.
    pub clip: Option<Bounds>,
    pub places: Option<RegionPlaces>,
}

/// Land taken out of a region: a source's features, or another region's
/// outline as built here, the part in `clip` (degrees).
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
    pub beyond_fallback_latitude: String,
    pub within_fallback_latitude: String,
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

    /// The times the region `name` keeps, from its ruling.
    pub fn times(&self, name: &str) -> Result<&SunTimes> {
        self.rulings
            .iter()
            .find(|ruling| ruling.region.as_deref() == Some(name))
            .and_then(|ruling| ruling.times.as_ref())
            .with_context(|| format!("region {name}: no ruling with times"))
    }

    /// Every name the regions use is defined, and each region's steps have
    /// what they need (`region::build`).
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
            if s.geonorge.is_some() != s.format.is_some() {
                bail!("source {}: a format with geonorge, and only then", s.file);
            }
        }
        source(&self.neighbours.source)?;
        for (i, r) in self.regions.iter().enumerate() {
            source(&r.source)?;
            crs(&r.projection)?;
            if r.near.is_some() && r.sea_tolerance.is_some() {
                bail!(
                    "region {}: simplified one way, by near or by sea_tolerance",
                    r.name
                );
            }
            if r.sea.is_some() && r.near.is_none() && r.sea_tolerance.is_none() {
                bail!("region {}: sea needs near or sea_tolerance", r.name);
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
                && !self.regions.iter().any(|r| &r.name == name)
            {
                bail!("ruling for {}: no region {name}", ruling.country);
            }
            let region = ruling.region.is_some();
            if region != ruling.area.is_some()
                || region != ruling.times.is_some()
                || (!region && ruling.note.is_some())
            {
                bail!(
                    "ruling for {}: a region needs an area and times, and only a region has them or a note",
                    ruling.country
                );
            }
        }
        for r in &self.regions {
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
