//! What the checks share. The astronomy they check is the year table's own,
//! `year_table::astronomy`.

use std::error::Error;

pub use year_table::astronomy::{Eph, find_root};

pub type R<T> = Result<T, Box<dyn Error>>;
