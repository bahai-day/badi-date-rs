//! A Rust crate that provides types and conversions between the Gregorian and Badi (Bahá’í) calendars.
//!
//! Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há are computed from
//! astronomy, under the rules in the
//! [Universal House of Justice letter of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1).
//! For 172–221 BE (2015–2064) they agree with the official dates on that
//! page; later years are unconfirmed.
//!
//! Expected failures return a [`Result`] with a [`BadiDateError`]; operations
//! that could leave the supported years (1–1155 BE) fail this way. A value
//! that can legitimately be absent is an [`Option`]. Invalid public input
//! returns an error, not an undocumented panic. An `expect` or `unreachable!`
//! inside the crate asserts a condition the code guarantees; reaching it means
//! a bug in the crate, not an error for the caller to handle.
//!
//! # The three date types
//!
//! Jiff is the default date-time library. [`BadiDate`] and [`BadiDateTime`]
//! are `Copy`; [`Location`] and [`BadiMoment`] are cheap to clone, not `Copy`.
//!
//! | Type | Holds | Use it for | Jiff counterpart |
//! |---|---|---|---|
//! | [`BadiDate`] | a Badí‘ date | a calendar, a Holy Day | [`jiff::civil::Date`] |
//! | [`BadiDateTime`] | a Badí‘ date and a wall-clock time | a clock time announced on a date | [`jiff::civil::DateTime`] |
//! | [`BadiMoment`] | one absolute moment at a location | now, a time from a database | [`jiff::ZonedDateTime`] |
//!
//! # Quick start with Jiff
//!
//! ```
//! use badi_date::{BadiDateLike, BadiMoment, Coordinates, Location};
//! use jiff::{SignedDuration, civil::{Date, Time}, tz};
//!
//! let zone = tz::get!("America/Denver");
//! let littleton = Location::new(
//!     Coordinates::new(39.613319, -105.016647)?,
//!     zone.clone(),
//! );
//! let moment = zone.to_zoned_datetime(Date::new(2026, 3, 20)?.at(18, 0, 0, 0))?;
//! let badi = BadiMoment::at(moment, &littleton)?;
//! assert_eq!(badi.date().to_string(), "182-19-19");
//!
//! let later = badi.checked_add(SignedDuration::from_mins(30))?;
//! assert_eq!(later.local().time(), Time::new(18, 30, 0, 0)?);
//!
//! // The current moment, two equivalent ways:
//! let now = littleton.now();
//! let also = BadiMoment::now(&littleton);
//! assert_eq!(now.date(), also.date());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Saved as JSON
//!
//! These types implement serde’s `Serialize` and
//! `Deserialize`. The serialized shapes are unchanged:
//!
//! | Type | Saved as |
//! |---|---|
//! | [`BadiDate`] | `{"year":183,"month":"AyyamIHa","day":2}` |
//! | [`BadiDateTime`] | `{"date":{"year":183,"month":"AyyamIHa","day":2},"time":"19:00:00"}` |
//! | [`Coordinates`] | `{"latitude":39.61332,"longitude":-105.01665}` |
//! | [`Location`] | `{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}` |
//! | [`BadiMoment`] | `{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}}` |
//! | [`BadiMonth`] | `"Jalal"` |
//! | [`BadiWeekday`] | `"Jalal"` |
//! | [`YearName`] | `"Javab"` |
//! | [`BahaiHolyDay`] | `"NawRuz"` |
//! | [`BahaiEvent`] | `"Feast"`, `{"HolyDay":"NawRuz"}` |
//! | [`DayChangeAction`] | `"Keep"` |
//!
//! A location's time zone is saved as an IANA name or a fixed offset in the
//! form `±HH[:MM[:SS]]`. POSIX and unknown time zones have no stable saved
//! representation, so serializing a location with one returns an error.
//!
//! Example: save a [`BadiMoment`] and read it back:
//!
//! ```
//! use badi_date::{BadiMoment, Coordinates, Location};
//! use jiff::{civil::Date, tz};
//!
//! let littleton = Location::new(
//!     Coordinates::new(39.613319, -105.016647)?,
//!     tz::get!("America/Denver"),
//! );
//! let moment = littleton.time_zone().to_zoned_datetime(
//!     Date::new(2026, 3, 20)?.at(18, 0, 0, 0),
//! )?;
//! let badi = BadiMoment::at(moment, &littleton)?;
//!
//! let json = serde_json::to_string(&badi)?;
//! assert_eq!(
//!     json,
//!     r#"{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}}"#,
//! );
//!
//! let back: BadiMoment = serde_json::from_str(&json)?;
//! assert_eq!(back, badi);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Example: create [`BadiDate`]
//!
//! ```
//! use badi_date::{BadiDate, BadiDateLike, BadiMonth};
//! let badi_date = BadiDate::new(181, BadiMonth::Ala, 19)?;
//! assert_eq!(
//!     BadiDate::new(182, BadiMonth::Baha, 1)?,
//!     badi_date.add_days(1)?,
//! );
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Example: a clock time on a Badí‘ date, at a location
//!
//! ```
//! use badi_date::{BadiDate, BadiMonth, Coordinates, LocalMoments, Location};
//! use jiff::{civil::Time, tz};
//!
//! let littleton = Location::new(
//!     Coordinates::new(39.613319, -105.016647)?,
//!     tz::get!("America/Denver"),
//! );
//! let naw_ruz = BadiDate::new(181, BadiMonth::Baha, 1)?;
//! let seven_pm = Time::new(19, 0, 0, 0)?;
//! // One moment, two or none: near sunset a clock time can happen twice or not at all.
//! let moment = naw_ruz.and_time(seven_pm).and_location(&littleton)?;
//!
//! // The same in one call, with a Badí‘ year, month and day.
//! let same = littleton.at(181, BadiMonth::Baha, 1, seven_pm)?;
//! assert_eq!(same, moment);
//! assert!(moment.one().is_some());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Features
//!
//! - **`chrono-compat`**: opt-in conversions with Chrono and Chrono-Tz.
//!   `BadiMoment::at_chrono` accepts any Chrono moment;
//!   ``TryFrom<BadiMoment> for chrono::DateTime<chrono_tz::Tz>`` converts it
//!   back. The [`chrono_compat`] module converts times, durations and zones.
//!   Chrono leap seconds return [`BadiDateError::LeapSecondNotSupported`].
//!   Chrono-Tz may have older rules than Jiff's bundled database: a named zone
//!   conversion uses Jiff's rules, while the instant survives unchanged.
//! - **`unstable-format`**: formatting and reading text with the format types.
//!
//! The default dependency tree contains neither Chrono nor Chrono-Tz. Zones
//! the crate loads by name come from Jiff's bundled IANA database, never host
//! zoneinfo files.
//!
//! See the [0.3 migration guide](migration_0_3) for all renames, `Clone`
//! versus `Copy`, `LocalMoments`, compatibility examples and the distinction
//! from released 0.2.7.
//!
//! # Known limitations

//!
//! The clock times in the far north and south (“Clock times in the far north
//! and south” in [docs/design.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/design.md))
//! follow national rules where the crate knows them. Several countries near
//! 60° north or south have no rule the crate knows of; they are listed in
//! “Clock times beyond 60°, Shetland excepted” in
//! [DECISIONS.md](https://github.com/bahai-day/badi-date-rs/blob/main/DECISIONS.md).
//! If a National Spiritual Assembly keeps a different rule, please
//! [open an issue](https://github.com/bahai-day/badi-date-rs/issues) with its
//! source, and the crate will follow it.
//!
//! # Background
//!
//! The Bahá’í calendar, known as the Badí‘ calendar, is a **solar** calendar that simplifies the year with 19 months of 19 days each, with 4 or 5 intercalary days known as Ayyám-i-Há between months 18 and 19, and starts with year 1 on sunset, Naw-Rúz, 21 March, 1844.
//!
//! Each Bahá’í / Badi day starts at sunset in the local area (thus, like other calendars, the start of the day is “rolling” across the world from east to west). In the case of extreme north and south latitudes, the start of day time is instead fixed by clocks (usually 18:00; the regions and clock times are in “Clock times in the far north and south” in [docs/design.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/design.md)). This crate includes calculation of local sunset times for a given latitude, longitude, and time zone.
//!
//! How the crate finds Naw-Rúz and turns a Gregorian date into a Badí‘ year, month and day is in “Naw-Rúz and the Twin Holy Birthdays” and “Conversions” in [docs/design.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/design.md).
//!
//! > “The Festival of Naw-Rúz falleth on the day that the sun entereth the sign of Aries, even should this occur no more than one minute before sunset.” – Bahá’u’lláh
//!
//! Naw-Rúz falls on the Badí‘ day, from sunset to sunset in Ṭihrán, Iran (the birthplace of Bahá’u’lláh), in which the vernal equinox occurs. Due to the Gregorian calendar not being a true solar calendar, Naw-Rúz shifts between 20 and 21 March each year.
//!
//! > “The adoption of a new calendar in each dispensation is a symbol of the power of Divine Revelation to reshape human perception of material, social, and spiritual reality. Through it, sacred moments are distinguished, humanity’s location in time and space reimagined, and the rhythm of life recast.” — [The Universal House of Justice, 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
//!
//! ## Sources
//!
//! - Rules: [The Universal House of Justice, 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
//! - Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há for 172–221 BE (2015–2064): [The Bahá’í Calendar, bahai.org](https://www.bahai.org/action/devotional-life/calendar). The crate is tested against these dates; see [docs/sources/README.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/sources/README.md).
//!
//! Not an official library of the Bahá’í Faith, or endorsed by any Bahá’í institution. For more information about the Bahá’í Faith, visit [bahai.org](https://www.bahai.org).

#![warn(missing_docs)]

/// Language tags for names, from ICU4X: build one with
/// `langid!("en")`, or parse one from text.
pub use icu_locale_core::{LanguageIdentifier, langid};

#[cfg(feature = "chrono-compat")]
pub mod chrono_compat;

pub use badi_cycle::BadiCycle;
pub use badi_date::{BadiDate, BadiDateDaysIterator};
pub use badi_date_like::{BadiDateLike, DayChangeAction};
pub use badi_date_time::BadiDateTime;
pub use badi_moment::BadiMoment;
pub use badi_month::BadiMonth;
pub use badi_weekday::BadiWeekday;
pub use bahai_holy_day::BahaiHolyDay;
pub use clock_regions::ClockRegion;
pub use coordinates::Coordinates;
pub use error::BadiDateError;
pub use events::BahaiEvent;
pub use local_moments::LocalMoments;
pub use location::Location;
pub use names::Named;
pub use year_name::YearName;

mod badi_cycle;
mod badi_date;
mod badi_date_like;
mod badi_date_time;
mod badi_moment;
mod badi_month;
mod badi_weekday;
mod badi_year;
mod bahai_holy_day;
mod clock_regions;
mod coordinates;
mod error;
mod events;
#[cfg(feature = "unstable-format")]
pub mod format;
mod local_moments;
mod location;
mod names;
pub mod prelude;
mod sun;
#[cfg(test)]
mod test_support;
mod year_name;
mod year_table;
mod zone_locations;

/// The design: how the crate computes Badí‘ dates and times, and why.
/// The same text as `docs/design.md`.
#[doc = include_str!("../docs/design.md")]
pub mod design {}

/// Migrating an application from Chrono to Jiff and the 0.3.0 API.
#[doc = include_str!("../docs/migration-0.3.md")]
pub mod migration_0_3 {}
