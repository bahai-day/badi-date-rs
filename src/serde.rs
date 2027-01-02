//! Forms for saving Badí‘ dates and times (requires the `serde` Cargo feature).
//!
//! # Default JavaScript Object Notation (JSON) forms
//!
//! Dates serialize with month `00` for
//! [Ayyám-i-Há](crate::guide::calendar#ayyám-i-há).
//!
//! | Type | JSON shape |
//! |---|---|
//! | [`BadiDate`] | `"184-14-05"`; `"184-00-05"` in Ayyám-i-Há |
//! | [`BadiDateTime`] | `"184-14-05T19:00:00"` |
//! | [`BadiMoment`] | `{`<br>`  "badi_date": "184-14-01",`<br>`  "zoned_date_time": "2027-11-22T19:00:00-05:00[America/Lima]",`<br>`  "location": {`<br>`    "latitude": -12.0464,`<br>`    "longitude": -77.0428,`<br>`    "time_zone": "America/Lima"`<br>`  }`<br>`}` |
//! | [`BadiMonth`], [`BadiWeekday`] | `"Jalal"` |
//! | [`YearName`] | `"Javab"` |
//! | [`BahaiHolyDay`] | `"Ridvan9th"` |
//! | [`BahaiEvent`] | `"Feast"` or `{`<br>`  "HolyDay": "NawRuz"`<br>`}` |
//! | [`Coordinates`] | `{`<br>`  "latitude": -12.0464,`<br>`  "longitude": -77.0428`<br>`}` |
//! | [`Location`] | `{`<br>`  "latitude": -12.0464,`<br>`  "longitude": -77.0428,`<br>`  "time_zone": "America/Lima"`<br>`}` |
//!
//! For a [`BadiMoment`], `zoned_date_time` is the exact instant as a Jiff `ZonedDateTime`
//! string and the rest of the fields give its place:
//!
//! ```
//! use badi_date::prelude::*;
//! use jiff::{civil::Time, tz};
//!
//! let lima = Location::new(
//!     Coordinates::new(-12.0464, -77.0428)?,
//!     tz::get!("America/Lima"),
//! );
//! // The Nineteen Day Feast of Qawl, at 19:00.
//! let feast = lima
//!     .at(184, BadiMonth::Qawl, 1, Time::new(19, 0, 0, 0)?)?
//!     .one()
//!     .ok_or("19:00 doesn't come exactly once")?;
//!
//! let json = serde_json::to_string_pretty(&feast)?;
//! assert_eq!(json, r#"{
//!   "badi_date": "184-14-01",
//!   "zoned_date_time": "2027-11-22T19:00:00-05:00[America/Lima]",
//!   "location": {
//!     "latitude": -12.0464,
//!     "longitude": -77.0428,
//!     "time_zone": "America/Lima"
//!   }
//! }"#);
//!
//! let back: BadiMoment = serde_json::from_str(&json)?;
//! assert_eq!(back, feast);
//! assert_eq!(back.location(), &lima);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! `badi_date` is included for people to read and for searching. When a moment is
//! read, its Badí‘ date is worked out again from `zoned_date_time` and the place, so
//! `badi_date` can be omitted when writing JSON by hand or in another program. An
//! approximate [`Location`], or a moment at one, also has `"approximate": true` inside `"location"`.
//! The time zone must be an Internet Assigned Numbers Authority (IANA) name or
//! a fixed offset (`±HH[:MM[:SS]]`);
//! serializing a time zone with Portable Operating System Interface (POSIX)
//! rules or an unknown time
//! zone returns an error.
//!
//! # Other Badí‘ libraries' date formats
//!
//! A [`BadiDate`] is saved as text, such as `"183-14-05"`. To save it in
//! another form, name the form above the field:
//!
//! ```
//! use badi_date::{BadiDate, BadiMonth};
//! use serde::{Deserialize, Serialize};
//!
//! #[derive(Serialize, Deserialize)]
//! struct Feast {
//!     name: String,
//!     #[serde(with = "badi_date::serde::js")]
//!     date: BadiDate,
//! }
//!
//! let feast = Feast {
//!     name: "Qawl".to_string(),
//!     date: BadiDate::new(183, BadiMonth::Qawl, 1)?,
//! };
//! let json = serde_json::to_string(&feast)?;
//! assert_eq!(json, r#"{"name":"Qawl","date":{"year":183,"month":14,"day":1}}"#);
//!
//! let back: Feast = serde_json::from_str(&json)?;
//! assert_eq!(back.date, feast.date);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The forms differ most in Ayyám-i-Há, which has no month number of its own.
//! ‘Alá’ is month 19 in all of them.
//!
//! | Form | Language and library | 5 Qawl 183 | 2 Ayyám-i-Há 182 | Ayyám-i-Há is |
//! |---|---|---|---|---|
//! | [`text`] (default) | Rust, this crate | `"183-14-05"` | `"182-00-02"` | month 0 |
//! | [`js`] | JavaScript, badiDate; Swift, BadiDateSwift | `{`<br>`  "year": 183,`<br>`  "month": 14,`<br>`  "day": 5`<br>`}` | `{`<br>`  "year": 182,`<br>`  "month": 20,`<br>`  "day": 2`<br>`}` | month 20 |
//! | [`py`] | Python, badidatetime | `"0183-14-05"` | `"0182-00-02"` | month 0 |
//! | [`noda`] | C#, Noda Time | `"0183-14-05 (Badi)"` | `"0182-18-21 (Badi)"` | days 20 and on of month 18 |
//! | [`java`] | Java, Time4J | `"Bahai-1-10-12-14-5"`[^java] | `"Bahai-1-10-11-Ayyam-i-Ha-2"` | a name |
//! | [`cs`] | C#, Badí‘ Noda Time | `"183-14-5"` | `"182-0-2"` | month 0 |
//! | [`rb`] | Ruby, bahai_date | `"183.14.5"` | `"182.-1.2"` | month -1 |
//!
//! [^java]: Cycle positions, not year and date: Kull-i-S͟hay’ 1, Váḥid 10,
//! year 12 of the Váḥid, month 14 and day 5. [`java`] gives the full layout.
//!
//! Each form is read with the same line above the field, and the date is
//! checked as in [`BadiDate::new`].

use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

use crate::{BadiCycle, BadiDate, BadiDateLike, BadiMonth, YearName, badi_date::digits};
#[cfg(doc)]
use crate::{
    BadiDateTime, BadiMoment, BadiWeekday, BahaiEvent, BahaiHolyDay, Coordinates, Location,
};

/// The month numbered 1–19. 0 is Ayyám-i-Há only in this crate's own form.
fn numbered_month(number: u8) -> Option<BadiMonth> {
    BadiMonth::try_from(number)
        .ok()
        .filter(|month| *month != BadiMonth::AyyamIHa)
}

/// Reads text with `parts`, which gives the year, month and day, or `None`
/// if the text is not in the form of `example`.
fn read_text<'de, D: Deserializer<'de>>(
    deserializer: D,
    example: &str,
    parts: impl FnOnce(&str) -> Option<(u16, BadiMonth, u16)>,
) -> Result<BadiDate, D::Error> {
    let text = String::deserialize(deserializer)?;
    let (year, month, day) = parts(&text)
        .ok_or_else(|| D::Error::custom(format!("{text:?} is not a date such as {example:?}")))?;
    BadiDate::new(year, month, day).map_err(D::Error::custom)
}

/// The default: the text a [`BadiDate`] prints, such as `"183-14-05"`, with
/// month `00` for Ayyám-i-Há.
///
/// Without `#[serde(with = ...)]`, a [`BadiDate`] is saved in this form. It is
/// read as [`str::parse`] reads it.
pub mod text {
    use super::*;

    /// Saves the date, such as `"183-14-05"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(date)
    }

    /// Reads a date such as `"183-14-05"`.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BadiDate, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

/// JavaScript's badiDate and Swift's BadiDateSwift: the year, month and day as
/// numbers, such as `{"year":183,"month":14,"day":5}`, with month 20 for
/// Ayyám-i-Há.
///
/// - **JavaScript:** `BadiDate.parse(text)` reads it, or `new BadiDate(value)`
///   once the JSON is parsed. `JSON.stringify(badiDate)` writes it.
/// - **Swift:** `JSONDecoder` reads it as a `BadiDate`, and `JSONEncoder`
///   writes it.
///
/// Sources: [badiDate, `toJSON` and `parse`](https://github.com/janrg/badiDate/blob/89baa492f6648ae9c52fbf55581ab7406977809c/src/badiDate.ts#L279),
/// retrieved 2026-12-16;
/// [BadiDateSwift, `Codable`](https://github.com/arminhaghi/BadiDateSwift/blob/65cc30682d67f7385caa24f79b52053846712bce/Sources/BadiDateSwift/BadiDate.swift#L222),
/// retrieved 2026-12-15.
pub mod js {
    use super::*;

    /// badiDate's number for Ayyám-i-Há.
    const AYYAM_I_HA: u8 = 20;

    #[derive(Deserialize, Serialize)]
    struct Fields {
        year: u16,
        month: u8,
        day: u16,
    }

    /// Saves the date, such as `{"year":183,"month":14,"day":5}`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        let month = match date.month() {
            BadiMonth::AyyamIHa => AYYAM_I_HA,
            month => month.number(),
        };
        Fields {
            year: date.year(),
            month,
            day: date.day(),
        }
        .serialize(serializer)
    }

    /// Reads a date such as `{"year":183,"month":14,"day":5}`.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BadiDate, D::Error> {
        let Fields { year, month, day } = Fields::deserialize(deserializer)?;
        let month = match month {
            AYYAM_I_HA => BadiMonth::AyyamIHa,
            number => numbered_month(number).ok_or_else(|| {
                D::Error::custom(format!("month {number} is not in the range 1–20"))
            })?,
        };
        BadiDate::new(year, month, day).map_err(D::Error::custom)
    }
}

/// Python's badidatetime: the text of `date.isoformat()`, such as
/// `"0183-14-05"`, with a four-digit year and month `00` for Ayyám-i-Há.
///
/// `badidatetime.date.fromisoformat(text)` reads it, and `isoformat()` or
/// `str(date)` writes it. `fromisoformat` takes the first four characters as
/// the year, so `"183-14-05"` is an error.
///
/// Source: [badidatetime, `isoformat`](https://github.com/cnobile2012/bahai-calendar/blob/aaaaa2f750a84ab9ea7ef1c5c581e0b3d0996e47/badidatetime/datetime.py#L493),
/// retrieved 2026-12-15.
pub mod py {
    use super::*;

    /// Saves the date, such as `"0183-14-05"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&format_args!(
            "{:04}-{:02}-{:02}",
            date.year(),
            date.month().number(),
            date.day()
        ))
    }

    pub use super::text::deserialize;
}

/// C#'s Noda Time: the text of `LocalDatePattern.FullRoundtrip`, such as
/// `"0183-14-05 (Badi)"`. Noda Time counts Ayyám-i-Há as extra days of month
/// 18, so 1 Ayyám-i-Há is `18-20`.
///
/// `LocalDatePattern.FullRoundtrip.Parse(text)` reads it as a `LocalDate` in
/// the Badí‘ calendar, and `LocalDatePattern.FullRoundtrip.Format(date)`
/// writes it.
///
/// Sources: [Noda Time, `BadiYearMonthDayCalculator`](https://github.com/nodatime/nodatime/blob/a0daa7be1d158a09f1c3ea3c90cb9c175485ecb9/src/NodaTime/Calendars/BadiYearMonthDayCalculator.cs#L28),
/// retrieved 2026-12-16;
/// [`LocalDatePattern`](https://github.com/nodatime/nodatime/blob/a0daa7be1d158a09f1c3ea3c90cb9c175485ecb9/src/NodaTime/Text/LocalDatePattern.cs),
/// retrieved 2026-12-27.
pub mod noda {
    use super::*;

    /// Mulk, whose 19 days Ayyám-i-Há follows.
    const MULK: u8 = BadiMonth::Mulk.number();

    /// Saves the date, such as `"0183-14-05 (Badi)"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        let (month, day) = match date.month() {
            BadiMonth::AyyamIHa => (MULK, date.day() + 19),
            month => (month.number(), date.day()),
        };
        serializer.collect_str(&format_args!(
            "{:04}-{month:02}-{day:02} (Badi)",
            date.year()
        ))
    }

    /// Reads a date such as `"0183-14-05 (Badi)"`.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BadiDate, D::Error> {
        read_text(deserializer, "0183-14-05 (Badi)", |text| {
            let mut parts = text.strip_suffix(" (Badi)")?.splitn(3, '-');
            let year = digits(parts.next(), 4)?;
            let month = digits(parts.next(), 2)?;
            let day = digits(parts.next(), 2)?;
            Some(match (month, day) {
                (MULK, 20..) => (year, BadiMonth::AyyamIHa, day - 19),
                _ => (year, numbered_month(month)?, day),
            })
        })
    }
}

/// Java's Time4J: the text of `BadiCalendar.toString()`, such as
/// `"Bahai-1-10-12-14-5"`: the Kull-i-S͟hay’, the Váḥid, the year in the
/// Váḥid, the month and the day. Ayyám-i-Há is `Ayyam-i-Ha` in place of the
/// month.
///
/// `toString()` writes it. Time4J has no method that reads this text: pass its
/// parts to `BadiCalendar.ofComplete(kullishay, vahid, yearOfVahid, division,
/// day)`, where the division is `BadiMonth.valueOf(number)` or
/// `BadiIntercalaryDays.AYYAM_I_HA`.
///
/// Source: [Time4J, `BadiCalendar.toString`](https://github.com/MenoData/Time4J/blob/35120a13740de327c2779fb3e3ed4640dac6ca03/base/src/main/java/net/time4j/calendar/bahai/BadiCalendar.java#L1368),
/// retrieved 2026-12-16.
pub mod java {
    use super::*;

    /// Saves the date, such as `"Bahai-1-10-12-14-5"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        let cycle = date.cycle();
        let (kull_i_shay, vahid) = (cycle.kull_i_shay(), cycle.vahid());
        let year = cycle.year_in_vahid().number();
        let day = date.day();
        match date.month() {
            BadiMonth::AyyamIHa => serializer.collect_str(&format_args!(
                "Bahai-{kull_i_shay}-{vahid}-{year}-Ayyam-i-Ha-{day}"
            )),
            month => serializer.collect_str(&format_args!(
                "Bahai-{kull_i_shay}-{vahid}-{year}-{}-{day}",
                month.number()
            )),
        }
    }

    /// Reads a date such as `"Bahai-1-10-12-14-5"`.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BadiDate, D::Error> {
        read_text(deserializer, "Bahai-1-10-12-14-5", |text| {
            let mut parts = text.strip_prefix("Bahai-")?.splitn(4, '-');
            let kull_i_shay = digits(parts.next(), 1)?;
            let vahid = digits(parts.next(), 2)?;
            let year_in_vahid = YearName::try_from(digits::<u8>(parts.next(), 2)?).ok()?;
            let year = BadiCycle::new(kull_i_shay, vahid, year_in_vahid)
                .ok()?
                .year();
            let (month, day) = parts.next()?.rsplit_once('-')?;
            let month = match month {
                "Ayyam-i-Ha" => BadiMonth::AyyamIHa,
                number => numbered_month(digits(Some(number), 2)?)?,
            };
            Some((year, month, digits(Some(day), 2)?))
        })
    }
}

/// C#'s Badí‘ Noda Time, Glen Little's library: the text of
/// `BadiDate.ToString()`, such as `"183-14-5"`, with no zeros in front and
/// month `0` for Ayyám-i-Há.
///
/// `ToString()` writes it. The library has no method that reads this text:
/// split it at the hyphens and pass the numbers to
/// `new BadiDate(year, month, day)`.
///
/// Source: [Badí‘ Noda Time, `DateTemplateProcessor`](https://github.com/glittle/badi-nodatime/blob/28ae45d26c9890ee86b90780b28c5a8a72050adf/src/BadiNodaTime/Utility/DateTemplateProcessor.cs#L38),
/// retrieved 2026-12-15.
pub mod cs {
    use super::*;

    /// Saves the date, such as `"183-14-5"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&format_args!(
            "{}-{}-{}",
            date.year(),
            date.month().number(),
            date.day()
        ))
    }

    pub use super::text::deserialize;
}

/// Ruby's bahai_date: the text of `to_s`, such as `"183.14.5"`, with month
/// `-1` for Ayyám-i-Há.
///
/// `to_s` and `to_json` write it. The library has no method that reads this
/// text: split it at the dots and pass the numbers to
/// `BahaiDate::BahaiDate.new(year:, month:, day:)`.
///
/// Source: [bahai_date, `to_s`](https://github.com/lessan/bahai-date/blob/a537f9a3f4d1779c1658f87632663f2a399ef8bf/lib/bahai_date/bahai_date.rb#L30),
/// retrieved 2026-12-15.
pub mod rb {
    use super::*;

    /// Saves the date, such as `"183.14.5"`.
    pub fn serialize<S: Serializer>(date: &BadiDate, serializer: S) -> Result<S::Ok, S::Error> {
        let month = match date.month() {
            BadiMonth::AyyamIHa => -1,
            month => i16::from(month.number()),
        };
        serializer.collect_str(&format_args!("{}.{month}.{}", date.year(), date.day()))
    }

    /// Reads a date such as `"183.14.5"`.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<BadiDate, D::Error> {
        read_text(deserializer, "183.14.5", |text| {
            let mut parts = text.splitn(3, '.');
            let year = digits(parts.next(), 4)?;
            let month = match parts.next()? {
                "-1" => BadiMonth::AyyamIHa,
                number => numbered_month(digits(Some(number), 2)?)?,
            };
            Some((year, month, digits(parts.next(), 2)?))
        })
    }
}
