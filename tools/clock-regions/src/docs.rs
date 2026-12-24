//! The crate's docs on the regions, from the rulings in
//! `clock-regions.toml`: one file per region, for its variant of
//! `ClockRegion`, and the table of every country, for `ClockRegion` itself
//! (`src/clock_regions/docs/` in the crate).

use crate::config::{Citation, Clock, Config, Fallback, Kept, Kind, Ruling, Times};

/// The file a region's docs go in: its name in lower case, `_` for spaces.
pub fn file_name(region: &str) -> String {
    format!("{}.md", region.to_lowercase().replace(' ', "_"))
}

/// The file the table of countries goes in.
pub const COUNTRIES: &str = "countries.md";

/// A clock time as `HH:MM`, `minutes` from midnight.
fn hh_mm(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// A clock time, with the hour later during daylight saving if it is in
/// standard time.
fn clock(clock: &Clock) -> String {
    let time = hh_mm(clock.clock.0);
    if clock.standard_time {
        format!(
            "{time} standard time ({} during daylight saving)",
            hh_mm(clock.clock.0 + 60)
        )
    } else {
        time
    }
}

/// The times in words: when the day begins, sunrise and noon, then those
/// that are the real sun during ‘Alá.
pub fn times(times: &Times) -> String {
    let day_start = match &times.day_start {
        Kept::Sun(_) => "the day begins at sunset".to_string(),
        Kept::Clock(c) => format!("the day begins at {}", clock(c)),
    };
    let sunrise = match &times.sunrise {
        Kept::Sun(_) => "the real sunrise".to_string(),
        Kept::Clock(c) => format!("sunrise {}", clock(c)),
    };
    let noon = match &times.noon {
        Kept::Sun(_) => "the real noon".to_string(),
        Kept::Clock(c) => format!("noon {}", clock(c)),
    };
    let mut text = format!("{day_start}, {sunrise}, {noon}");
    let in_fast: Vec<&str> = [
        (times.day_start, "sunset"),
        (times.sunrise, "sunrise"),
        (times.noon, "noon"),
    ]
    .iter()
    .filter(|(kept, _)| matches!(kept, Kept::Clock(c) if c.sun_in_fast))
    .map(|(_, name)| *name)
    .collect();
    if let Some((last, first)) = in_fast.split_last() {
        let names = if first.is_empty() {
            last.to_string()
        } else {
            format!("{} and {last}", first.join(", "))
        };
        text.push_str(&format!("; the real {names} during ‘Alá"));
    }
    text
}

/// A region's docs: its area and times, any note, then each source on a
/// line.
pub fn region(ruling: &Ruling) -> String {
    let mut text = format!(
        "{}: {}.",
        ruling.area.as_deref().unwrap_or_default(),
        ruling.times.as_ref().map(times).unwrap_or_default()
    );
    if let Some(note) = &ruling.note {
        text.push_str(&format!(" {note}"));
    }
    text.push_str("\n\n");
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

/// Every country in a table, the fallback's times, then the sources of
/// those without a region.
pub fn countries(rulings: &[Ruling], fallback: &Fallback) -> String {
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
        text.push_str(&format!(
            "| {} | {} | {in_crate} |\n",
            ruling.country, ruling.rule
        ));
    }
    text.push_str(&format!(
        "\nThe fallback, outside every region beyond {}° north or south: {}.\n",
        fallback.latitude,
        times(&fallback.times)
    ));
    text.push_str("\nSources for the countries without a region:\n\n");
    for ruling in rulings.iter().filter(|r| r.region.is_none()) {
        for source in &ruling.sources {
            text.push_str(&format!("- {}: {}\n", ruling.country, cite(source)));
        }
    }
    text
}

/// Every file, by name, with its text.
pub fn all(config: &Config) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = config
        .rulings
        .iter()
        .filter_map(|r| r.region.as_deref().map(|name| (file_name(name), region(r))))
        .collect();
    files.push((
        COUNTRIES.to_string(),
        countries(&config.rulings, &config.fallback),
    ));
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
