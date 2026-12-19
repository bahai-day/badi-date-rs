//! Formatting Badí‘ dates and date-times as text, behind the cargo feature
//! `unstable-format` ("Formatting" in the [design](crate::design)).
//!
//! A format is a list of pieces: text, or one part of the date or time.
//! Ready-made formats are constants; a format string is parsed once into
//! pieces, the only step that can fail. Formatting itself never fails. The
//! language is chosen when formatting: English with `format`, any language
//! with `format_localized`.
//!
//! ```
//! use badi_date::format::{DateFormat, NaiveDateTimeFormat};
//! use badi_date::{BadiMonth, NaiveBadiDate, langid};
//! use chrono::NaiveTime;
//!
//! let date = NaiveBadiDate::new(183, BadiMonth::Qawl, 5).unwrap();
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
//! let evening = date.and_time(NaiveTime::from_hms_opt(19, 30, 0).unwrap());
//! let format = NaiveDateTimeFormat::parse("%-d %B %Y, %H:%M").unwrap();
//! assert_eq!(evening.format(&format).to_string(), "5 Qawl 183, 19:30");
//! ```
//!
#![doc = include_str!("../../docs/format.md")]

mod parse;
use parse::Holds;

mod read;

use std::{
    borrow::{Borrow, Cow},
    fmt,
    fmt::Write as _,
    str::FromStr,
};

use chrono::{
    NaiveTime,
    format::{Fixed, Item, Numeric},
};
use icu_locale_core::{LanguageIdentifier, langid};

pub use chrono::format::Pad;

use crate::{
    BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, BadiWeekday, NaiveBadiDate,
    NaiveBadiDateTime, YearName,
};

/// A number in a date.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateNumber {
    /// The year, 3 digits when padded (`%Y`)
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
    Language,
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
    /// The zone's abbreviation, such as "MST" (`%Z`)
    Name,
    /// The offset from UTC, such as "-0700" (`%z`)
    Offset,
    /// The offset with a colon, such as "-07:00" (`%:z`)
    OffsetColon,
    /// The offset with seconds, such as "-07:00:00" (`%::z`)
    OffsetDoubleColon,
    /// The offset in hours, such as "-07" (`%:::z`)
    OffsetTripleColon,
}

/// One piece of a [`NaiveBadiDateTime`]'s format: a date piece (or text)
/// or a time piece.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum NaiveDateTimeItem {
    /// A date piece, or text
    Date(DateItem),
    /// A time piece
    Time(TimeItem),
}

/// One piece of a [`BadiDateTime`]'s format: a date piece (or text), a time
/// piece or a time zone piece.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum DateTimeItem {
    /// A date piece, or text
    Date(DateItem),
    /// A time piece
    Time(TimeItem),
    /// A time zone piece
    Zone(ZoneItem),
}

/// A [`NaiveBadiDate`]'s format: a list of date pieces. Build one from a
/// format string with [`DateFormat::parse`], from pieces with
/// [`DateFormat::new`], or use a ready-made one.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DateFormat {
    items: Cow<'static, [DateItem]>,
}

/// A [`NaiveBadiDateTime`]'s format: a list of date and time pieces. A
/// date's format becomes one with `NaiveDateTimeFormat::from`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct NaiveDateTimeFormat {
    items: Cow<'static, [NaiveDateTimeItem]>,
}

/// A [`BadiDateTime`]'s format: a list of date, time and time zone pieces.
/// A date's or a naive date-time's format becomes one with
/// `DateTimeFormat::from`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DateTimeFormat {
    items: Cow<'static, [DateTimeItem]>,
}

const fn text(text: &'static str) -> DateItem {
    DateItem::Text(Cow::Borrowed(text))
}

const DAY: DateItem = DateItem::Number(DateNumber::Day, Pad::None);
const MONTH_NAME: DateItem = DateItem::Name(DateName::Month, NameForm::Language);
const YEAR: DateItem = DateItem::Number(DateNumber::Year, Pad::None);

impl DateFormat {
    /// Day, month name, year: "5 Qawl 183" (`%-d %B %Y`)
    pub const DAY_MONTH_YEAR: DateFormat = DateFormat {
        items: Cow::Borrowed(&[DAY, text(" "), MONTH_NAME, text(" "), YEAR]),
    };

    /// Weekday, day, month name, year: "Istiqlál, 5 Qawl 183"
    /// (`%A, %-d %B %Y`)
    pub const WEEKDAY_DAY_MONTH_YEAR: DateFormat = DateFormat {
        items: Cow::Borrowed(&[
            DateItem::Name(DateName::Weekday, NameForm::Language),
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
    /// (`docs/format.md`). [`BadiDateError::FormatCodeInvalid`] for a code
    /// formatting doesn't have, [`BadiDateError::FormatTimeCodeInDate`] for
    /// a time code, [`BadiDateError::FormatZoneCodeWithoutZone`] for a time
    /// zone code.
    pub fn parse(format: &str) -> Result<Self, BadiDateError> {
        // Only date pieces come back.
        let items = parse::parse(format, Holds::Date)?
            .into_iter()
            .filter_map(|item| match item {
                DateTimeItem::Date(item) => Some(item),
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
    type Err = BadiDateError;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

const HOUR: TimeItem = TimeItem::Number(TimeNumber::Hour, Pad::Zero);
const MINUTE: TimeItem = TimeItem::Number(TimeNumber::Minute, Pad::Zero);

impl NaiveDateTimeFormat {
    /// Day, month name, year, hour and minute: "5 Qawl 183 14:05"
    /// (`%-d %B %Y %H:%M`)
    pub const DAY_MONTH_YEAR_TIME: NaiveDateTimeFormat = NaiveDateTimeFormat {
        items: Cow::Borrowed(&[
            NaiveDateTimeItem::Date(DAY),
            NaiveDateTimeItem::Date(text(" ")),
            NaiveDateTimeItem::Date(MONTH_NAME),
            NaiveDateTimeItem::Date(text(" ")),
            NaiveDateTimeItem::Date(YEAR),
            NaiveDateTimeItem::Date(text(" ")),
            NaiveDateTimeItem::Time(HOUR),
            NaiveDateTimeItem::Date(text(":")),
            NaiveDateTimeItem::Time(MINUTE),
        ]),
    };

    /// A format from pieces written by hand.
    pub fn new(items: Vec<NaiveDateTimeItem>) -> Self {
        Self {
            items: Cow::Owned(items),
        }
    }

    /// A format from a format string, such as `"%-d %B %Y %H:%M"`
    /// (`docs/format.md`). [`BadiDateError::FormatCodeInvalid`] for a code
    /// formatting doesn't have, [`BadiDateError::FormatZoneCodeWithoutZone`]
    /// for a time zone code.
    pub fn parse(format: &str) -> Result<Self, BadiDateError> {
        // Only date and time pieces come back.
        let items = parse::parse(format, Holds::NaiveDateTime)?
            .into_iter()
            .filter_map(|item| match item {
                DateTimeItem::Date(item) => Some(NaiveDateTimeItem::Date(item)),
                DateTimeItem::Time(item) => Some(NaiveDateTimeItem::Time(item)),
                DateTimeItem::Zone(_) => None,
            })
            .collect();
        Ok(Self::new(items))
    }

    /// The pieces.
    pub fn items(&self) -> &[NaiveDateTimeItem] {
        &self.items
    }
}

impl FromStr for NaiveDateTimeFormat {
    type Err = BadiDateError;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

/// A date's format as a naive date-time's: the same date pieces.
impl From<DateFormat> for NaiveDateTimeFormat {
    fn from(format: DateFormat) -> Self {
        Self::new(
            format
                .items
                .into_owned()
                .into_iter()
                .map(NaiveDateTimeItem::Date)
                .collect(),
        )
    }
}

impl DateTimeFormat {
    /// Day, month name, year, hour, minute and time zone:
    /// "5 Qawl 183 09:05 MST" (`%-d %B %Y %H:%M %Z`)
    pub const DAY_MONTH_YEAR_TIME_ZONE: DateTimeFormat = DateTimeFormat {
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
            DateTimeItem::Date(text(" ")),
            DateTimeItem::Zone(ZoneItem::Name),
        ]),
    };

    /// A format from pieces written by hand.
    pub fn new(items: Vec<DateTimeItem>) -> Self {
        Self {
            items: Cow::Owned(items),
        }
    }

    /// A format from a format string, such as `"%-d %B %Y %H:%M %Z"`
    /// (`docs/format.md`). [`BadiDateError::FormatCodeInvalid`] for a code
    /// formatting doesn't have.
    pub fn parse(format: &str) -> Result<Self, BadiDateError> {
        Ok(Self::new(parse::parse(format, Holds::DateTime)?))
    }

    /// The pieces.
    pub fn items(&self) -> &[DateTimeItem] {
        &self.items
    }
}

impl FromStr for DateTimeFormat {
    type Err = BadiDateError;

    fn from_str(format: &str) -> Result<Self, Self::Err> {
        Self::parse(format)
    }
}

/// A date's format as a [`BadiDateTime`]'s: the same date pieces.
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

/// A naive date-time's format as a [`BadiDateTime`]'s: the same date and
/// time pieces.
impl From<NaiveDateTimeFormat> for DateTimeFormat {
    fn from(format: NaiveDateTimeFormat) -> Self {
        Self::new(
            format
                .items
                .into_owned()
                .into_iter()
                .map(|item| match item {
                    NaiveDateTimeItem::Date(item) => DateTimeItem::Date(item),
                    NaiveDateTimeItem::Time(item) => DateTimeItem::Time(item),
                })
                .collect(),
        )
    }
}

impl DateNumber {
    fn value(self, date: &NaiveBadiDate) -> u16 {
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

/// A month, weekday or year of a Váḥid: its name in each form.
trait Named: Copy + PartialEq + 'static {
    /// Every value, for reading.
    const ALL: &'static [Self];

    fn name(self, language: &LanguageIdentifier) -> &'static str;

    fn transliteration(self) -> &'static str;

    fn meaning(self, language: &LanguageIdentifier) -> &'static str;

    /// The name in a form.
    fn in_form(self, form: NameForm, language: &LanguageIdentifier) -> &'static str {
        match form {
            NameForm::Language => self.name(language),
            NameForm::Transliteration => self.transliteration(),
            NameForm::Meaning => self.meaning(language),
        }
    }
}

macro_rules! named {
    ($type:ty) => {
        impl Named for $type {
            const ALL: &'static [Self] = <$type>::ALL;

            fn name(self, language: &LanguageIdentifier) -> &'static str {
                <$type>::name(&self, language)
            }

            fn transliteration(self) -> &'static str {
                <$type>::transliteration(&self)
            }

            fn meaning(self, language: &LanguageIdentifier) -> &'static str {
                <$type>::meaning(&self, language)
            }
        }
    };
}

named!(BadiMonth);
named!(BadiWeekday);
named!(YearName);

impl DateName {
    fn text(
        self,
        date: &NaiveBadiDate,
        form: NameForm,
        language: &LanguageIdentifier,
    ) -> &'static str {
        match self {
            DateName::Month => date.month().in_form(form, language),
            DateName::Weekday => date.weekday().in_form(form, language),
            DateName::YearInVahid => date.year_in_vahid().in_form(form, language),
        }
    }
}

impl DateItem {
    fn write(
        &self,
        date: &NaiveBadiDate,
        language: &LanguageIdentifier,
        out: &mut String,
    ) -> fmt::Result {
        match self {
            DateItem::Text(text) => out.write_str(text),
            DateItem::Number(number, pad) => {
                let value = number.value(date);
                let width = number.width();
                match pad {
                    Pad::None => write!(out, "{value}"),
                    Pad::Zero => write!(out, "{value:0width$}"),
                    Pad::Space => write!(out, "{value:width$}"),
                }
            }
            DateItem::Name(name, form) => out.write_str(name.text(date, *form, language)),
        }
    }
}

impl TimeItem {
    /// The same piece in chrono, which prints it.
    fn chrono_item(self) -> Item<'static> {
        match self {
            TimeItem::Number(number, pad) => Item::Numeric(
                match number {
                    TimeNumber::Hour => Numeric::Hour,
                    TimeNumber::Hour12 => Numeric::Hour12,
                    TimeNumber::Minute => Numeric::Minute,
                    TimeNumber::Second => Numeric::Second,
                    TimeNumber::Nanosecond => Numeric::Nanosecond,
                },
                pad,
            ),
            TimeItem::LowerAmPm => Item::Fixed(Fixed::LowerAmPm),
            TimeItem::UpperAmPm => Item::Fixed(Fixed::UpperAmPm),
            TimeItem::Fraction => Item::Fixed(Fixed::Nanosecond),
            TimeItem::Fraction3 => Item::Fixed(Fixed::Nanosecond3),
            TimeItem::Fraction6 => Item::Fixed(Fixed::Nanosecond6),
            TimeItem::Fraction9 => Item::Fixed(Fixed::Nanosecond9),
        }
    }

    /// chrono prints these pieces of any clock time, so this never fails.
    fn write(self, time: NaiveTime, out: &mut String) -> fmt::Result {
        let item = self.chrono_item();
        write!(out, "{}", time.format_with_items(std::iter::once(item)))
    }
}

impl ZoneItem {
    /// The same piece in chrono, which prints it.
    fn chrono_item(self) -> Item<'static> {
        Item::Fixed(match self {
            ZoneItem::Name => Fixed::TimezoneName,
            ZoneItem::Offset => Fixed::TimezoneOffset,
            ZoneItem::OffsetColon => Fixed::TimezoneOffsetColon,
            ZoneItem::OffsetDoubleColon => Fixed::TimezoneOffsetDoubleColon,
            ZoneItem::OffsetTripleColon => Fixed::TimezoneOffsetTripleColon,
        })
    }

    /// chrono prints these pieces of any moment with a time zone, so this
    /// never fails.
    fn write(self, date_time: &BadiDateTime, out: &mut String) -> fmt::Result {
        let item = self.chrono_item();
        let moment = date_time.datetime();
        write!(out, "{}", moment.format_with_items(std::iter::once(item)))
    }
}

/// A date formatted in a language; print it with `format!` or
/// `to_string()`. From [`NaiveBadiDate::format`]. Holds its format by
/// value (a ready-made one) or by reference (a parsed one), as chrono's
/// `DelayedFormat` holds its pieces.
#[derive(Clone, Debug)]
pub struct FormattedDate<F> {
    date: NaiveBadiDate,
    format: F,
    language: LanguageIdentifier,
}

/// A naive date-time formatted in a language; print it with `format!` or
/// `to_string()`. From [`NaiveBadiDateTime::format`]. Holds its format by
/// value or by reference.
#[derive(Clone, Debug)]
pub struct FormattedNaiveDateTime<F> {
    date_time: NaiveBadiDateTime,
    format: F,
    language: LanguageIdentifier,
}

/// A [`BadiDateTime`] formatted in a language; print it with `format!` or
/// `to_string()`. From [`BadiDateTime::format`]. Holds its format by value
/// or by reference.
#[derive(Clone, Debug)]
pub struct FormattedDateTime<F> {
    date_time: BadiDateTime,
    format: F,
    language: LanguageIdentifier,
}

/// Width and alignment apply to the whole text, as in chrono.
impl<F: Borrow<DateFormat>> fmt::Display for FormattedDate<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        for item in self.format.borrow().items() {
            item.write(&self.date, &self.language, &mut out)?;
        }
        f.pad(&out)
    }
}

/// Width and alignment apply to the whole text, as in chrono.
impl<F: Borrow<NaiveDateTimeFormat>> fmt::Display for FormattedNaiveDateTime<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        let date = self.date_time.date();
        for item in self.format.borrow().items() {
            match item {
                NaiveDateTimeItem::Date(item) => item.write(&date, &self.language, &mut out)?,
                NaiveDateTimeItem::Time(item) => item.write(self.date_time.time(), &mut out)?,
            }
        }
        f.pad(&out)
    }
}

/// Width and alignment apply to the whole text, as in chrono.
impl<F: Borrow<DateTimeFormat>> fmt::Display for FormattedDateTime<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        let date = self.date_time.date();
        for item in self.format.borrow().items() {
            match item {
                DateTimeItem::Date(item) => item.write(&date, &self.language, &mut out)?,
                DateTimeItem::Time(item) => item.write(self.date_time.time(), &mut out)?,
                DateTimeItem::Zone(item) => item.write(&self.date_time, &mut out)?,
            }
        }
        f.pad(&out)
    }
}

impl NaiveBadiDate {
    /// The date as text in English. Pass a ready-made format by value
    /// (`DateFormat::DAY_MONTH_YEAR`) or a parsed one by reference.
    pub fn format<F: Borrow<DateFormat>>(&self, format: F) -> FormattedDate<F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date as text in a language, by its language tag
    /// (`langid!("ar")`).
    pub fn format_localized<F: Borrow<DateFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> FormattedDate<F> {
        FormattedDate {
            date: self.clone(),
            format,
            language: language.clone(),
        }
    }
}

impl NaiveBadiDateTime {
    /// The date and clock time as text in English. Pass a ready-made format
    /// by value or a parsed one by reference.
    pub fn format<F: Borrow<NaiveDateTimeFormat>>(&self, format: F) -> FormattedNaiveDateTime<F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date and clock time as text in a language, by its language tag
    /// (`langid!("ar")`).
    pub fn format_localized<F: Borrow<NaiveDateTimeFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> FormattedNaiveDateTime<F> {
        FormattedNaiveDateTime {
            date_time: self.clone(),
            format,
            language: language.clone(),
        }
    }
}

impl BadiDateTime {
    /// The date, the clock time at its location and its time zone as text
    /// in English. Pass a ready-made format by value or a parsed one by
    /// reference.
    pub fn format<F: Borrow<DateTimeFormat>>(&self, format: F) -> FormattedDateTime<F> {
        self.format_localized(format, &langid!("en"))
    }

    /// The date, the clock time at its location and its time zone as text
    /// in a language, by its language tag (`langid!("ar")`).
    pub fn format_localized<F: Borrow<DateTimeFormat>>(
        &self,
        format: F,
        language: &LanguageIdentifier,
    ) -> FormattedDateTime<F> {
        FormattedDateTime {
            date_time: self.clone(),
            format,
            language: language.clone(),
        }
    }
}
