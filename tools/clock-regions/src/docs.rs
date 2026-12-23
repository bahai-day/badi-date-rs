//! The crate's docs on the regions, from the rulings in
//! `clock-regions.toml`: one file per region, for its variant of
//! `ClockRegion`, and the table of every country, for `ClockRegion` itself
//! (`src/clock_regions/docs/` in the crate).

use crate::config::{Citation, Kind, Ruling};

/// The file a region's docs go in: its name in lower case, `_` for spaces.
pub fn file_name(region: &str) -> String {
    format!("{}.md", region.to_lowercase().replace(' ', "_"))
}

/// The file the table of countries goes in.
pub const COUNTRIES: &str = "countries.md";

/// A region's docs: its summary, then each source on a line.
pub fn region(ruling: &Ruling) -> String {
    let mut text = format!("{}\n\n", ruling.summary.as_deref().unwrap_or_default());
    for source in &ruling.sources {
        let kind = match source.kind {
            Kind::Rule => "Rule",
            Kind::Boundary => "Boundary",
            Kind::Data => "Data",
        };
        text.push_str(&format!("- {kind}: {}\n", cite(source)));
    }
    text
}

/// Every country in a table, then the sources of those without a region.
pub fn countries(rulings: &[Ruling]) -> String {
    let mut text = String::from("| Country | Rule found | The crate |\n|---|---|---|\n");
    for ruling in rulings {
        let in_crate = match &ruling.region {
            Some(region) => format!(
                "{} ([`ClockRegion::{}`])",
                ruling.in_crate,
                region.replace(' ', "")
            ),
            None => ruling.in_crate.clone(),
        };
        text.push_str(&format!("| {} | {} | {in_crate} |\n", ruling.country, ruling.rule));
    }
    text.push_str("\nSources for the countries without a region:\n\n");
    for ruling in rulings.iter().filter(|r| r.region.is_none()) {
        for source in &ruling.sources {
            text.push_str(&format!("- {}: {}\n", ruling.country, cite(source)));
        }
    }
    text
}

/// Every file, by name, with its text.
pub fn all(rulings: &[Ruling]) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = rulings
        .iter()
        .filter_map(|r| r.region.as_deref().map(|name| (file_name(name), region(r))))
        .collect();
    files.push((COUNTRIES.to_string(), countries(rulings)));
    files
}

/// A source: its text and address, when it was downloaded, and its credit.
fn cite(source: &Citation) -> String {
    let mut text = format!("{}, <{}>", source.text, source.url);
    if let Some(date) = &source.retrieved {
        text.push_str(&format!(", downloaded {date}"));
    }
    text.push('.');
    if let Some(credit) = &source.credit {
        text.push_str(&format!(" {credit}"));
    }
    text
}
