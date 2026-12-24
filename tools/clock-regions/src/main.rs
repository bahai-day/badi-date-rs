//! The command line: `cargo run` builds; `cargo run -- compare A B`
//! compares two packed files.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use clap::{Parser, Subcommand};

/// Builds badi-date's clock regions (src/clock_regions.bin) and the places
/// that test them (tests/data/clock-region-places.tsv) from national
/// boundary data. Method: README.md.
#[derive(Parser)]
#[command(args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// The sources, regions and rules.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/clock-regions.toml"))]
    config: PathBuf,

    /// Where the sources are downloaded to.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/data"))]
    data: PathBuf,

    /// The packed regions to write.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/clock_regions.bin"))]
    output: PathBuf,

    /// The test places to write.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/data/clock-region-places.tsv"))]
    places: PathBuf,

    /// Where the crate's docs on the regions go.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/clock_regions/docs"))]
    docs: PathBuf,
}

#[derive(Subcommand)]
enum Command {
    /// Compares two packed region files: points, distance apart, and area
    /// in one only.
    Compare { a: PathBuf, b: PathBuf },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let start = Instant::now();
    match cli.command {
        Some(Command::Compare { a, b }) => clock_regions::compare(&a, &b)?,
        None => clock_regions::run(&cli.config, &cli.data, &cli.output, &cli.places, &cli.docs)?,
    }
    eprintln!("done in {:.1} s", start.elapsed().as_secs_f64());
    Ok(())
}
