//! Formatting and parsing Badí‘ dates and times as text (requires the
//! `unstable-format` Cargo feature).
//!
//! A format is a sequence of items (literal text or date/time/zone fields).
//! Parse a format string once with `parse` (the only step that can fail), or
//! use a built-in constant such as [`DateFormat::DAY_MONTH_YEAR`]. Formatting
//! itself is infallible. Choose English with `.format(...)`, or a language
//! with `.format_localized(...)`. Built-in languages are English and Arabic;
//! other languages fall back as in [`Named`]. Numbers print as
//! American Standard Code for Information Interchange (ASCII) digits and
//! literal text is unchanged in every language.
//!
//! If a format string has a mistake, `parse` returns an error right away. In
//! chrono 0.4.46, the program panics later, when it prints the date
//! (`src/format/formatting.rs`).
//!
//! ```
//! use badi_date::format::{DateFormat, DateTimeFormat};
//! use badi_date::{BadiMonth, BadiDate, langid};
//! use jiff::civil::Time;
//!
//! let date = BadiDate::new(183, BadiMonth::Qawl, 5).unwrap();
//! assert_eq!(date.format(&DateFormat::DAY_MONTH_YEAR).to_string(), "5 Qawl 183");
//!
//! let format = DateFormat::parse("%A, %-d %B (%=B) %Y").unwrap();
//! assert_eq!(
//!     date.format(&format).to_string(),
//!     "Istiqlál, 5 Qawl (Speech) 183"
//! );
//! assert_eq!(
//!     date.format_localized(&format, &langid!("ar")).to_string(),
//!     "استقلال, 5 قول (قول) 183"
//! );
//!
//! let evening = date.and_time(Time::new(19, 30, 0, 0).unwrap());
//! let format = DateTimeFormat::parse("%-d %B %Y, %H:%M").unwrap();
//! assert_eq!(evening.format(&format).to_string(), "5 Qawl 183, 19:30");
//! ```
//!
#![doc = include_str!("../docs/format.md")]

use std::{
    borrow::{Borrow, Cow},
    fmt,
    fmt::Write as _,
    str::FromStr,
};

use icu_locale_core::{LanguageIdentifier, langid};
use jiff::civil::Time;

use crate::{BadiDate, BadiDateLike, BadiDateTime, BadiMoment, Error, Named};
use parse::FormatKind;

mod parse;
mod read;

#[cfg(test)]
mod tests;

/// Padding for a number in a format.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Pad {
    /// No padding.
    None,
    /// Leading zeroes to the number's width.
    Zero,
    /// Leading spaces to the number's width.
    Space,
}

impl Pad {
    /// Writes `value`, padded to `width`.
    fn write(self, value: u32, width: usize, out: &mut String) -> fmt::Result {
        match self {
            Pad::None => write!(out, "{value}"),
            Pad::Zero => write!(out, "{value:0width$}"),
            Pad::Space => write!(out, "{value:width$}"),
        }
    }
}

/// A number in a date.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateNumber {
    /// The year, at least 3 digits when padded (`%Y`)
    Year,
    /// The month, 2 digits when padded; Ayyám-i-Há is 0 (`%m`)
    Month,
    /// The day of the month, 2 digits when padded (`%d`)
    Day,
    /// The day of the year, 3 digits when padded (`%j`)
    DayOfYear,
    /// The weekday, 1–7 from Jalál (`%u`)
    Weekday,
    /// The Kull-i-S͟hay’ (`%:K`)
    KullIShay,
    /// The Váḥid, 2 digits when padded (`%:V`)
    Vahid,
    /// The year in the Váḥid, 2 digits when padded (`%:y`)
    YearInVahid,
}

/// A name in a date.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateName {
    /// The month (`%B`)
    Month,
    /// The weekday (`%A`)
    Weekday,
    /// The year in the Váḥid (`%:Y`)
    YearInVahid,
}

/// Which form of a name to print.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum NameForm {
    /// The name as the language writes it: "Qawl" in English (`%B`)
    Name,
    /// Shoghi Effendi's transliteration, the same in every language (`%~B`)
    Transliteration,
    /// The meaning in the language: "Speech" in English (`%=B`)
    Meaning,
}

/// One piece of a date's format.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateItem {
    /// Fixed text, printed as it is
    Text(Cow<'static, str>),
    /// A number, with its padding
    Number(DateNumber, Pad),
    /// A name, in one of its forms
    Name(DateName, NameForm),
}

/// A number in a clock time, as chrono prints it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum TimeNumber {
    /// The hour, 00–23 (`%H`)
    Hour,
    /// The hour on a 12-hour clock, 01–12 (`%I`)
    Hour12,
    /// The minute (`%M`)
    Minute,
    /// The second (`%S`)
    Second,
    /// The nanoseconds since the whole second, 9 digits when padded (`%f`)
    Nanosecond,
}

/// One piece of a clock time, as chrono prints it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum TimeItem {
    /// A number, with its padding
    Number(TimeNumber, Pad),
    /// "am" or "pm" (`%P`)
    LowerAmPm,
    /// "AM" or "PM" (`%p`)
    UpperAmPm,
    /// The fraction of a second with its dot, in 3, 6 or 9 digits, as few
    /// as it needs (`%.f`)
    Fraction,
    /// The fraction of a second with its dot, in 3 digits (`%.3f`)
    Fraction3,
    /// The fraction of a second with its dot, in 6 digits (`%.6f`)
    Fraction6,
    /// The fraction of a second with its dot, in 9 digits (`%.9f`)
    Fraction9,
}

/// One piece of a time zone, as chrono prints it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ZoneItem {
    /// The zone's abbreviation, such as "JST" (`%Z`)
    Name,
    /// The offset from Coordinated Universal Time (UTC), such as "+0900" (`%z`)
    Offset,
    /// The offset with a colon, such as "+09:00" (`%:z`)
    OffsetColon,
    /// The offset with seconds, such as "+09:00:00" (`%::z`)
    OffsetDoubleColon,
    /// The offset in hours, such as "+09" (`%:::z`)
    OffsetTripleColon,
}

/// One piece of a [`BadiDateTime`]'s format: a date piece (or text)
/// or a time piece.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateTimeItem {
    /// A date piece, or text
    Date(DateItem),
    /// A time piece
    Time(TimeItem),
}

/// One piece of a [`BadiMoment`]'s format: a date piece (or text), a time
/// piece or a time zone piece.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum MomentItem {
    /// A date piece, or text
    Date(DateItem),
    /// A time piece
    Time(TimeItem),
    /// A time zone piece
    Zone(ZoneItem),
}

/// A [`BadiDate`]'s format: a list of date pieces. Build one from a
/// format string with [`DateFormat::parse`], from pieces with
/// [`DateFormat::new`], or use a ready-made one.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DateFormat {
    items: Cow<'static, [DateItem]>,
}

/// A [`BadiDateTime`]'s format: a list of date and time pieces. A
/// date's format becomes one with `DateTimeFormat::from`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DateTimeFormat {
    items: Cow<'static, [DateTimeItem]>,
}

/// A [`BadiMoment`]'s format: a list of date, time and time zone pieces.
/// A date's or a wall-clock date-time's format becomes one with
/// `MomentFormat::from`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct MomentFormat {
    items: Cow<'static, [MomentItem]>,
}

/// Builds the text pieces of the ready-made formats, at compile time.
const fn text(text: &'static str) -> DateItem {
    DateItem::Text(Cow::Borrowed(text))
}

const DAY: DateItem = DateItem::Number(DateNumber::Day, Pad::None);
const MONTH_NAME: DateItem = DateItem::Name(DateName::Month, NameForm::Name);
const YEAR: DateItem = DateItem::Number(DateNumber::Year, Pad::None);

impl DateFormat {
    /// Day, month name, year: "5 Qawl 183" (`%-d %B %-Y`)
    pub const DAY_MONTH_YEAR: DateFormat = DateFormat {
        items: Cow::Borrowed(&[DAY, text(" "), MONTH_NAME, text(" "), YEAR]),
    };

    /// Weekday, day, month name, year: "Istiqlál, 5 Qawl 183"
    /// (`%A, %-d %B %-Y`)
    pub const WEEKDAY_DAY_MONTH_YEAR: DateFormat = DateFormat {
        items: Cow::Borrowed(&[
            DateItem::Name(DateName::Weekday, NameForm::Name),
            text(", "),
            DAY,
            text(" "),
            MONTH_NAME,
            text(" "),
            YEAR,
        ]),
    };

    /// Year, month and day as numbers: "183-14-05" (`%F`), the date's plain
    /// text form
    pub const YEAR_MONTH_DAY: DateFormat = DateFormat {
        items: Cow::Borrowed(&[
            DateItem::Number(DateNumber::Year, Pad::Zero),
            text("-"),
            DateItem::Number(DateNumber::Month, Pad::Zero),
            text("-"),
            DateItem::Number(DateNumber::Day, Pad::Zero),
        ]),
    };

    /// A format from pieces written by hand.
    pub fn new(items: Vec<DateItem>) -> Self {
        Self {
            items: Cow::Owned(items),
        }
    }

    /// A format from a format string, such as `"%-d %B %Y"`
    /// (`docs/format.md`). [`Error::FormatCodeInvalid`] for a code
    /// formatting doesn't have, [`Error::FormatTimeCodeInDate`] for
    /// a time code, [`Error::FormatZoneCodeWithoutZone`] for a time
    /// zone code.
    pub fn parse(format: &str) -> Result<Self, Error> {
        // Only date pieces come back: `parse` refused the others.
        let items = parse::parse(format, FormatKind::Date)?
            .into_iter()
            .filter_map(|item| match item {
                MomentItem::Date(item) => Some(item),
                _ => None,
            })
            .collect();
        Ok(Self::new(items))
    }

    /// The pieces.
    pub fn items(&self) -> &[DateItem] {
        &self.items
    }
}

impl FromStr for DateFormat {
    type Err = Error;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

const HOUR: TimeItem = TimeItem::Number(TimeNumber::Hour, Pad::Zero);
const MINUTE: TimeItem = TimeItem::Number(TimeNumber::Minute, Pad::Zero);

impl DateTimeFormat {
    /// Day, month name, year, hour and minute: "5 Qawl 183 14:05"
    /// (`%-d %B %-Y %H:%M`)
    pub const DAY_MONTH_YEAR_TIME: DateTimeFormat = DateTimeFormat {
        items: Cow::Borrowed(&[
            DateTimeItem::Date(DAY),
            DateTimeItem::Date(text(" ")),
            DateTimeItem::Date(MONTH_NAME),
            DateTimeItem::Date(text(" ")),
            DateTimeItem::Date(YEAR),
            DateTimeItem::Date(text(" ")),
            DateTimeItem::Time(HOUR),
            DateTimeItem::Date(text(":")),
            DateTimeItem::Time(MINUTE),
        ]),
    };

    /// A format from pieces written by hand.
    pub fn new(items: Vec<DateTimeItem>) -> Self {
        Self {
            items: Cow::Owned(items),
        }
    }

    /// A format from a format string, such as `"%-d %B %Y %H:%M"`
    /// (`docs/format.md`). [`Error::FormatCodeInvalid`] for a code
    /// formatting doesn't have, [`Error::FormatZoneCodeWithoutZone`]
    /// for a time zone code.
    pub fn parse(format: &str) -> Result<Self, Error> {
        // Only date and time pieces come back: `parse` refused zone pieces.
        let items = parse::parse(format, FormatKind::DateTime)?
            .into_iter()
            .filter_map(|item| match item {
                MomentItem::Date(item) => Some(DateTimeItem::Date(item)),
                MomentItem::Time(item) => Some(DateTimeItem::Time(item)),
                MomentItem::Zone(_) => None,
            })
            .collect();
        Ok(Self::new(items))
    }

    /// The pieces.
    pub fn items(&self) -> &[DateTimeItem] {
        &self.items
    }
}

impl FromStr for DateTimeFormat {
    type Err = Error;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

/// A date's format as a wall-clock date-time's: the same date pieces.
impl From<DateFormat> for DateTimeFormat {
    fn from(format: DateFormat) -> Self {
        Self::new(
            format
                .items
                .into_owned()
                .into_iter()
                .map(DateTimeItem::Date)
                .collect(),
        )
    }
}

impl MomentFormat {
    /// Day, month name, year, hour, minute and time zone:
    /// "5 Qawl 183 09:05 JST" (`%-d %B %-Y %H:%M %Z`)
    pub const DAY_MONTH_YEAR_TIME_ZONE: MomentFormat = MomentFormat {
        items: Cow::Borrowed(&[
            MomentItem::Date(DAY),
            MomentItem::Date(text(" ")),
            MomentItem::Date(MONTH_NAME),
            MomentItem::Date(text(" ")),
            MomentItem::Date(YEAR),
            MomentItem::Date(text(" ")),
            MomentItem::Time(HOUR),
            MomentItem::Date(text(":")),
            MomentItem::Time(MINUTE),
            MomentItem::Date(text(" ")),
            MomentItem::Zone(ZoneItem::Name),
        ]),
    };

    /// A format from pieces written by hand.
    pub fn new(items: Vec<MomentItem>) -> Self {
        Self {
            items: Cow::Owned(items),
        }
    }

    /// A format from a format string, such as `"%-d %B %Y %H:%M %Z"`
    /// (`docs/format.md`). [`Error::FormatCodeInvalid`] for a code
    /// formatting doesn't have.
    pub fn parse(format: &str) -> Result<Self, Error> {
        Ok(Self::new(parse::parse(format, FormatKind::Moment)?))
    }

    /// The pieces.
    pub fn items(&self) -> &[MomentItem] {
        &self.items
    }
}

impl FromStr for MomentFormat {
    type Err = Error;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

/// A date's format as a [`BadiMoment`]'s: the same date pieces.
impl From<DateFormat> for MomentFormat {
    fn from(format: DateFormat) -> Self {
        Self::new(
            format
                .items
                .into_owned()
                .into_iter()
                .map(MomentItem::Date)
                .collect(),
        )
    }
}

/// A wall-clock date-time's format as a [`BadiMoment`]'s: the same date and
/// time pieces.
impl From<DateTimeFormat> for MomentFormat {
    fn from(format: DateTimeFormat) -> Self {
        Self::new(
            format
                .items
                .into_owned()
                .into_iter()
                .map(|item| match item {
                    DateTimeItem::Date(item) => MomentItem::Date(item),
                    DateTimeItem::Time(item) => MomentItem::Time(item),
                })
                .collect(),
        )
    }
}

impl DateNumber {
    fn value(self, date: BadiDate) -> u16 {
        match self {
            DateNumber::Year => date.year(),
            DateNumber::Month => date.month().number().into(),
            DateNumber::Day => date.day(),
            DateNumber::DayOfYear => date.day_of_year(),
            DateNumber::Weekday => date.weekday().number().into(),
            DateNumber::KullIShay => date.kull_i_shay().into(),
            DateNumber::Vahid => date.vahid().into(),
            DateNumber::YearInVahid => date.year_in_vahid().number().into(),
        }
    }

    /// The width when padded.
    fn width(self) -> usize {
        match self {
            DateNumber::Year | DateNumber::DayOfYear => 3,
            DateNumber::Month | DateNumber::Day | DateNumber::Vahid | DateNumber::YearInVahid => 2,
            DateNumber::Weekday | DateNumber::KullIShay => 1,
        }
    }
}

impl NameForm {
    /// `value`'s name in this form.
    fn of<N: Named>(self, value: N, language: &LanguageIdentifier) -> &'static str {
        match self {
            NameForm::Name => value.name(language),
            NameForm::Transliteration => value.transliteration(),
            NameForm::Meaning => value.meaning(language),
        }
    }
}

impl DateName {
    fn text(self, date: BadiDate, form: NameForm, language: &LanguageIdentifier) -> &'static str {
        match self {
            DateName::Month => form.of(date.month(), language),
            DateName::Weekday => form.of(date.weekday(), language),
            DateName::YearInVahid => form.of(date.year_in_vahid(), language),
        }
    }
}

impl DateItem {
    fn write(
        &self,
        date: BadiDate,
        language: &LanguageIdentifier,
        out: &mut String,
    ) -> fmt::Result {
        match self {
            DateItem::Text(text) => out.write_str(text),
            DateItem::Number(number, pad) => {
                pad.write(number.value(date).into(), number.width(), out)
            }
            DateItem::Name(name, form) => out.write_str(name.text(date, *form, language)),
        }
    }
}

impl TimeItem {
    fn write(self, time: Time, out: &mut String) -> fmt::Result {
        match self {
            TimeItem::Number(number, pad) => {
                let (value, width) = match number {
                    TimeNumber::Hour => (time.hour() as u32, 2),
                    TimeNumber::Hour12 => (((time.hour() as u32 + 11) % 12) + 1, 2),
                    TimeNumber::Minute => (time.minute() as u32, 2),
                    TimeNumber::Second => (time.second() as u32, 2),
                    TimeNumber::Nanosecond => (time.subsec_nanosecond() as u32, 9),
                };
                pad.write(value, width, out)
            }
            TimeItem::LowerAmPm => out.write_str(if time.hour() < 12 { "am" } else { "pm" }),
            TimeItem::UpperAmPm => out.write_str(if time.hour() < 12 { "AM" } else { "PM" }),
            TimeItem::Fraction => {
                let nanos = time.subsec_nanosecond() as u32;
                if nanos == 0 {
                    Ok(())
                } else if nanos.is_multiple_of(1_000_000) {
                    write!(out, ".{:03}", nanos / 1_000_000)
                } else if nanos.is_multiple_of(1_000) {
                    write!(out, ".{:06}", nanos / 1_000)
                } else {
                    write!(out, ".{nanos:09}")
                }
            }
            TimeItem::Fraction3 => write!(out, ".{:03}", time.millisecond()),
            TimeItem::Fraction6 => write!(out, ".{:06}", time.subsec_nanosecond() / 1_000),
            TimeItem::Fraction9 => write!(out, ".{:09}", time.subsec_nanosecond()),
        }
    }
}

impl ZoneItem {
    fn write(self, date_time: &BadiMoment, out: &mut String) -> fmt::Result {
        let moment = date_time.zoned_date_time();
        let info = moment.time_zone().to_offset_info(moment.timestamp());
        let offset = info.offset().seconds();
        let sign = if offset < 0 { '-' } else { '+' };
        let seconds = offset.unsigned_abs();
        // As chrono: without seconds, the nearest minute; the hour alone is
        // not rounded.
        let minutes = (seconds + 30) / 60;
        match self {
            ZoneItem::Name => out.write_str(info.abbreviation()),
            ZoneItem::Offset => write!(out, "{sign}{:02}{:02}", minutes / 60, minutes % 60),
            ZoneItem::OffsetColon => write!(out, "{sign}{:02}:{:02}", minutes / 60, minutes % 60),
            ZoneItem::OffsetDoubleColon => write!(
                out,
                "{sign}{:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ),
            ZoneItem::OffsetTripleColon => write!(out, "{sign}{:02}", seconds / 3600),
        }
    }
}

/// The part of formatting only the crate can implement: each date type
/// writes the pieces of its own kind of format.
pub(crate) mod private {
    use std::fmt;

    use icu_locale_core::LanguageIdentifier;

    /// Sealed: only [`BadiDate`][`crate::BadiDate`],
    /// [`BadiDateTime`][`crate::BadiDateTime`] and
    /// [`BadiMoment`][`crate::BadiMoment`] implement it.
    pub trait Formattable {
        /// The type's format: `DateFormat`, `DateTimeFormat` or
        /// `MomentFormat`.
        type Format;

        /// One piece of that format.
        type Item;

        /// The format's pieces.
        fn items(format: &Self::Format) -> &[Self::Item];

        /// Writes one piece of the value in `language`. Writing to a
        /// `String` cannot fail, so this always returns `Ok`.
        fn write_item(
            &self,
            item: &Self::Item,
            language: &LanguageIdentifier,
            out: &mut String,
        ) -> fmt::Result;
    }
}

use private::Formattable;

impl Formattable for BadiDate {
    type Format = DateFormat;
    type Item = DateItem;

    fn items(format: &DateFormat) -> &[DateItem] {
        format.items()
    }

    fn write_item(
        &self,
        item: &DateItem,
        language: &LanguageIdentifier,
        out: &mut String,
    ) -> fmt::Result {
        item.write(*self, language, out)
    }
}

impl Formattable for BadiDateTime {
    type Format = DateTimeFormat;
    type Item = DateTimeItem;

    fn items(format: &DateTimeFormat) -> &[DateTimeItem] {
        format.items()
    }

    fn write_item(
        &self,
        item: &DateTimeItem,
        language: &LanguageIdentifier,
        out: &mut String,
    ) -> fmt::Result {
        match item {
            DateTimeItem::Date(item) => item.write(self.date(), language, out),
            DateTimeItem::Time(item) => item.write(self.time(), out),
        }
    }
}

impl Formattable for BadiMoment {
    type Format = MomentFormat;
    type Item = MomentItem;

    fn items(format: &MomentFormat) -> &[MomentItem] {
        format.items()
    }

    fn write_item(
        &self,
        item: &MomentItem,
        language: &LanguageIdentifier,
        out: &mut String,
    ) -> fmt::Result {
        match item {
            MomentItem::Date(item) => item.write(self.badi_date(), language, out),
            MomentItem::Time(item) => item.write(self.time(), out),
            MomentItem::Zone(item) => item.write(self, out),
        }
    }
}

/// A [`BadiDate`], [`BadiDateTime`] or [`BadiMoment`] formatted
/// in a language; print it with `format!` or `to_string()`. From the
/// types' `format` and `format_localized`. Holds its format by value (a
/// ready-made one) or by reference (a parsed one), as chrono's
/// `DelayedFormat` holds its pieces.
#[derive(Clone, Debug)]
pub struct Formatted<T, F> {
    value: T,
    format: F,
    language: LanguageIdentifier,
}

impl<T, F> Formatted<T, F> {
    fn new(value: T, format: F, language: &LanguageIdentifier) -> Self {
        Self {
            value,
            format,
            language: language.clone(),
        }
    }
}

/// Width and alignment apply to the whole text, as in chrono.
impl<T: Formattable, F: Borrow<T::Format>> fmt::Display for Formatted<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        for item in T::items(self.format.borrow()) {
            self.value.write_item(item, &self.language, &mut out)?;
        }
        f.pad(&out)
    }
}

impl BadiDate {
    /// The date as text in English. Pass a ready-made format by value
    /// (`DateFormat::DAY_MONTH_YEAR`) or a parsed one by reference.
    pub fn format<F: Borrow<DateFormat>>(&self, format: F) -> Formatted<Self, F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date as text in `language` (`langid!("ar")`). English and Arabic
    /// are built in. Other languages use transliterations for names and
    /// English for meanings; only the language subtag counts (`ar-EG` matches
    /// `ar`). Numbers and literal text are unchanged.
    pub fn format_localized<F: Borrow<DateFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> Formatted<Self, F> {
        Formatted::new(*self, format, language)
    }
}

impl BadiDateTime {
    /// The date and clock time as text in English. Pass a ready-made format
    /// by value or a parsed one by reference.
    pub fn format<F: Borrow<DateTimeFormat>>(&self, format: F) -> Formatted<Self, F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date and clock time as text in `language` (`langid!("ar")`).
    /// English and Arabic are built in. Other languages use transliterations
    /// for names and English for meanings; only the language subtag counts
    /// (`ar-EG` matches `ar`). Numbers and literal text are unchanged.
    pub fn format_localized<F: Borrow<DateTimeFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> Formatted<Self, F> {
        Formatted::new(*self, format, language)
    }
}

impl BadiMoment {
    /// The date, the clock time at its location and its time zone as text
    /// in English. Pass a ready-made format by value or a parsed one by
    /// reference.
    pub fn format<F: Borrow<MomentFormat>>(&self, format: F) -> Formatted<Self, F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date, the clock time at its location and its time zone as text
    /// in `language` (`langid!("ar")`). English and Arabic are built in.
    /// Other languages use transliterations for names and English for
    /// meanings; only the language subtag counts (`ar-EG` matches `ar`).
    /// Numbers and literal text are unchanged.
    pub fn format_localized<F: Borrow<MomentFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> Formatted<Self, F> {
        Formatted::new(self.clone(), format, language)
    }
}
