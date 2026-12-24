//! Writes the year table to `src/year_table.rs` in the library.

use year_table::{FIRST_TABLE_YEAR, LAST_YEAR, TABLE_PATH, compute, render};

fn main() -> year_table::Result<()> {
    let table = compute()?;
    std::fs::write(TABLE_PATH, render(&table)).map_err(|error| error.to_string())?;
    println!("Wrote {FIRST_TABLE_YEAR}–{LAST_YEAR} BE to {TABLE_PATH}");
    Ok(())
}
