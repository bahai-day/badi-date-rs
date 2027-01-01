//! Guides to the calendar, how its dates are computed, and the sources.

/// The calendar's months, week, observances, and how its dates are set.
#[doc = include_str!("../docs/calendar.md")]
pub mod calendar {}

/// The astronomy behind the year table, and how it was checked.
#[doc = include_str!("../docs/dates.md")]
pub mod dates {}

/// Where the day begins at a clock time instead of sunset: rules, fallback, and boundaries.
#[doc = include_str!("../docs/clock-regions.md")]
pub mod clock_regions {}

/// The Bahá’í texts behind the calendar, with links to the originals.
#[doc = include_str!("../docs/sources/README.md")]
pub mod sources {}

/// Updating an application from 0.2 or Chrono to the 0.3.0 API.
#[doc = include_str!("../docs/migration-0.3.md")]
pub mod migration_0_3 {}
