//! Dates for the Badí' (Bahá’í) calendar and conversions between Badí' and Gregorian dates.
//!
//! **Not an official library of the Bahá’í Faith.** badi-date is maintained by
//! an individual. It is not produced or endorsed by any Bahá’í institution.
//! For the official calendar, see
//! [The Bahá’í Calendar at bahai.org](https://www.bahai.org/action/devotional-life/calendar).
//! For more information on the Bahá’í Faith, visit [bahai.org](https://www.bahai.org).
//!
//! Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há are computed from
//! astronomy, under the rules in the
//! [Universal House of Justice letter of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1).
//! For 172–221 BE (2015–2064) they agree with the official dates on that
//! page; later years are unconfirmed.
//!
//! Nothing in this crate panics. Operations that could leave the supported
//! years (1–1155 BE) return a [`Result`] with a [`BadiDateError`].
//!
//! # Example: create [`NaiveBadiDate`]
//!
//! ```
//! use badi_date::{NaiveBadiDate, BadiMonth, BadiDateOps};
//! let badi_date = NaiveBadiDate::new(181, BadiMonth::Month(19), 19).unwrap();
//! assert_eq!(
//!     NaiveBadiDate::new(182, BadiMonth::Month(1), 1).unwrap(),
//!     badi_date.add_days(1).unwrap(),
//! );
//! ```
//!
//! # Example: create [`LocalBadiDate`] from local [`chrono::DateTime<Tz>`] and geo [`Coordinates`]
//!
//! ```
//! use badi_date::{LocalBadiDate, BadiMonth, Coordinates, FromDateTime};
//! use chrono::TimeZone;
//! let denver: chrono_tz::Tz = "America/Denver".parse().unwrap();
//! let coords = Some(Coordinates::new(39.613319, -105.016647).unwrap());
//! let date = denver.with_ymd_and_hms(2024, 3, 19, 18, 0, 0).unwrap();
//! let badi_date = LocalBadiDate::from_datetime(date, coords).unwrap();
//! assert_eq!(
//!     badi_date,
//!     LocalBadiDate::new(180, BadiMonth::Month(19), 19, denver, coords).unwrap(),
//! );
//! ```
//!
//! # Example: create [`LocalBadiDate`] from local [`chrono::DateTime<Tz>`] without [`Coordinates`]
//!
//! ```
//! use badi_date::{LocalBadiDate, BadiMonth, Coordinates, FromDateTime};
//! use chrono::TimeZone;
//! let denver: chrono_tz::Tz = "America/Denver".parse().unwrap();
//! let date = denver.with_ymd_and_hms(2024, 3, 19, 18, 0, 0).unwrap();
//! let badi_date = LocalBadiDate::from_datetime(date, None).unwrap();
//! assert_eq!(
//!     LocalBadiDate::new(181, BadiMonth::Month(1), 1, denver, None).unwrap(),
//!     badi_date,
//! );
//! ```

#![warn(missing_docs)]

rust_i18n::i18n!("locales");

mod statics;
use statics::*;

mod year_table;

mod badi_year;

mod events;
pub use events::*;

mod error;
pub use error::BadiDateError;

pub mod prelude;

mod badi_date;
pub use badi_date::*;

mod bahai_holy_day;
pub use bahai_holy_day::*;
