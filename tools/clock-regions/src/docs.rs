//! The crate's docs on the regions, from the rulings in
//! `clock-regions.toml`: one for each region, on its variant of
//! `ClockRegion`, and one for `ClockRegion` itself, ending in the table of
//! every country (`generate.rs` writes them into the crate).

use crate::config::{Citation, Clock, Config, Fallback, Kind, Rule, Ruling, SunTimes};

/// The docs of `ClockRegion` before the table of countries.
const CLOCK_REGION: &str = "\
A region whose National Spiritual Assembly sets times differently from
the crate's fallback (the fallback is in \"Every country's rule\" below),
or keeps the real sun where the fallback would not. Each region is the territory as
the civil government that defines it by law sets it, simplified only to
keep the crate small, at sea; each variant names its sources. More
regions may be added.

The shapes are lossy, simplified copies of the official ones, made only
for this crate. For the shapes themselves, use the cited sources. The
tool that downloads the sources and builds the shapes, and its method,
are published so anyone can rebuild them or report an error:
<https://github.com/bahai-day/badi-date-rs/tree/main/tools/clock-regions>.

```
use badi_date::ClockRegion;

assert!(ClockRegion::ALL.contains(&ClockRegion::UnitedKingdom));
```

# Every country's rule

Written by the tool from `docs/clock-regions.toml`.

";

/// A region's variant of `ClockRegion`: its name without spaces.
pub fn variant(region: &str) -> String {
    region.replace(' ', "")
}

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
pub fn times(times: &SunTimes) -> String {
    let sunset = match &times.sunset {
        Rule::Sun(_) => "the day begins at sunset".to_string(),
        Rule::Clock(c) => format!("the day begins at {}", clock(c)),
    };
    let sunrise = match &times.sunrise {
        Rule::Sun(_) => "the real sunrise".to_string(),
        Rule::Clock(c) => format!("sunrise {}", clock(c)),
    };
    let noon = match &times.noon {
        Rule::Sun(_) => "the real noon".to_string(),
        Rule::Clock(c) => format!("noon {}", clock(c)),
    };
    let mut text = format!("{sunset}, {sunrise}, {noon}");
    let in_fast: Vec<&str> = [
        (times.sunset, "sunset"),
        (times.sunrise, "sunrise"),
        (times.noon, "noon"),
    ]
    .iter()
    .filter(|(rule, _)| matches!(rule, Rule::Clock(c) if c.sun_in_fast))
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
        let the_crate = match &ruling.region {
            Some(region) => format!(
                "{} ([`ClockRegion::{}`])",
                ruling.the_crate,
                variant(region)
            ),
            None => ruling.the_crate.clone(),
        };
        text.push_str(&format!(
            "| {} | {} | {the_crate} |\n",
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

/// The docs of `ClockRegion` itself: what a region is, then every country.
pub fn clock_region(config: &Config) -> String {
    format!(
        "{CLOCK_REGION}{}",
        countries(&config.rulings, &config.fallback)
    )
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
