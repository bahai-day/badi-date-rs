//! Reading dates from text with a format ("Reading dates from text" in
//! `docs/design.md`).

use std::{iter, str::FromStr};

use chrono::{
    NaiveTime,
    format::{ParseErrorKind, Parsed},
};
use icu_locale_core::{LanguageIdentifier, langid};

use super::{
    DateFormat, DateItem, DateName, DateNumber, NaiveDateTimeFormat, NaiveDateTimeItem, NameForm,
    Named, TimeItem,
};
use crate::{
    BadiCycle, BadiDateError, BadiDateLike, BadiMonth, BadiWeekday, NaiveBadiDate,
    NaiveBadiDateTime, YearName, badi_date::util::month_and_day_from_doy,
};

/// The parts of a date read so far.
#[derive(Default)]
struct Fields {
    year: Option<u16>,
    month: Option<BadiMonth>,
    day: Option<u16>,
    day_of_year: Option<u16>,
    weekday: Option<BadiWeekday>,
    kull_i_shay: Option<u8>,
    vahid: Option<u8>,
    year_in_vahid: Option<YearName>,
}

/// Sets a part, or checks it against the same part read before.
fn set<T: PartialEq>(slot: &mut Option<T>, value: T) -> Result<(), BadiDateError> {
    match slot {
        Some(before) if *before != value => Err(BadiDateError::TextConflicting),
        _ => {
            *slot = Some(value);
            Ok(())
        }
    }
}

/// Checks a part read against the date's.
fn agrees<T: PartialEq>(read: Option<T>, date: T) -> Result<(), BadiDateError> {
    match read {
        Some(read) if read != date => Err(BadiDateError::TextConflicting),
        _ => Ok(()),
    }
}

impl Fields {
    /// The date the parts give, if they give one and agree.
    fn date(&self) -> Result<NaiveBadiDate, BadiDateError> {
        let cycle_year = match (self.kull_i_shay, self.vahid, self.year_in_vahid) {
            (Some(kull_i_shay), Some(vahid), Some(year_in_vahid)) => {
                Some(BadiCycle::new(kull_i_shay, vahid, year_in_vahid)?.year())
            }
            _ => None,
        };
        let year = match (self.year, cycle_year) {
            (Some(year), Some(cycle_year)) if year != cycle_year => {
                return Err(BadiDateError::TextConflicting);
            }
            (Some(year), _) | (None, Some(year)) => year,
            (None, None) => return Err(BadiDateError::TextIncomplete),
        };
        let date = match (self.month, self.day, self.day_of_year) {
            (Some(month), Some(day), _) => NaiveBadiDate::new(year, month, day)?,
            (_, _, Some(day_of_year)) => {
                let (month, day) = month_and_day_from_doy(year, day_of_year)?;
                NaiveBadiDate::new(year, month, day)?
            }
            _ => return Err(BadiDateError::TextIncomplete),
        };
        agrees(self.month, date.month())?;
        agrees(self.day, date.day())?;
        agrees(self.day_of_year, date.day_of_year())?;
        agrees(self.weekday, date.weekday())?;
        agrees(self.kull_i_shay, date.kull_i_shay())?;
        agrees(self.vahid, date.vahid())?;
        agrees(self.year_in_vahid, date.year_in_vahid())?;
        Ok(date)
    }
}

/// A character as it is compared in a name: lower case, with Shoghi
/// Effendi's marks and apostrophes dropped, so "Masá’il" reads as "masail".
fn plain(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().filter_map(|c| match c {
        // Combining marks: accents, the dot below, the underline (U+035F).
        '\u{300}'..='\u{36f}' => None,
        // ‘ayn and hamza, and the apostrophes typed for them.
        '\u{2018}' | '\u{2019}' | '\'' | '`' | '\u{2bb}' | '\u{2bc}' => None,
        'á' | 'à' | 'â' | 'ä' => Some('a'),
        'é' | 'è' | 'ê' | 'ë' => Some('e'),
        'í' | 'ì' | 'î' | 'ï' => Some('i'),
        'ó' | 'ò' | 'ô' | 'ö' => Some('o'),
        'ú' | 'ù' | 'û' | 'ü' => Some('u'),
        'ḍ' => Some('d'),
        'ḥ' => Some('h'),
        'ṣ' => Some('s'),
        'ṭ' => Some('t'),
        'ẓ' => Some('z'),
        c => Some(c),
    })
}

/// How many bytes of `text` the name takes, if `text` starts with it,
/// compared plainly; marks and apostrophes right after it are taken too.
fn starts_with_name(text: &str, name: &str) -> Option<usize> {
    let mut input = text
        .char_indices()
        .flat_map(|(index, c)| plain(c).map(move |p| (index + c.len_utf8(), p)));
    let mut end = 0;
    for wanted in name.chars().flat_map(plain) {
        let (after, got) = input.next()?;
        if got != wanted {
            return None;
        }
        end = after;
    }
    let trailing: usize = text[end..]
        .chars()
        .take_while(|&c| plain(c).next().is_none())
        .map(char::len_utf8)
        .sum();
    Some(end + trailing)
}

/// The value whose name, in the form, `text` starts with: the longest that
/// fits. Returns it and the bytes it takes.
fn read_name<N: Named>(
    text: &str,
    form: NameForm,
    language: &LanguageIdentifier,
) -> Option<(N, usize)> {
    N::ALL
        .iter()
        .filter_map(|&value| {
            let name = value.in_form(form, language);
            starts_with_name(text, name).map(|length| (value, name.chars().count(), length))
        })
        .max_by_key(|&(_, name_length, _)| name_length)
        .map(|(value, _, length)| (value, length))
}

/// A number of 1 digit up to `width`, after any leading spaces: its value
/// and the bytes taken.
fn read_number(text: &str, width: usize) -> Option<(u16, usize)> {
    let spaces = text.len() - text.trim_start().len();
    let digits = text[spaces..]
        .bytes()
        .take(width)
        .take_while(u8::is_ascii_digit)
        .count();
    let value = text[spaces..spaces + digits].parse().ok()?;
    Some((value, spaces + digits))
}

/// Reads text against fixed text: a space in the format takes any spaces,
/// as in chrono; anything else must be there as it is. Returns the bytes
/// taken.
fn read_text(text: &str, fixed: &str) -> Option<usize> {
    let mut at = 0;
    for c in fixed.chars() {
        if c.is_whitespace() {
            at = text.len() - text[at..].trim_start().len();
        } else if text[at..].starts_with(c) {
            at += c.len_utf8();
        } else {
            return None;
        }
    }
    Some(at)
}

/// A number from text as a `u8`, for the parts that are never above 255.
fn small(value: u16) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl DateItem {
    /// Reads this piece from the start of `text`. Returns the bytes taken,
    /// or `None` if the text doesn't fit.
    fn read(
        &self,
        text: &str,
        language: &LanguageIdentifier,
        fields: &mut Fields,
    ) -> Result<Option<usize>, BadiDateError> {
        match self {
            DateItem::Text(fixed) => Ok(read_text(text, fixed)),
            DateItem::Number(number, _) => {
                // The year takes up to 4 digits; the rest their width.
                let width = match number {
                    DateNumber::Year => 4,
                    number => number.width(),
                };
                let Some((value, length)) = read_number(text, width) else {
                    return Ok(None);
                };
                match number {
                    DateNumber::Year => set(&mut fields.year, value)?,
                    DateNumber::Month => {
                        set(&mut fields.month, BadiMonth::try_from(small(value))?)?
                    }
                    DateNumber::Day => set(&mut fields.day, value)?,
                    DateNumber::DayOfYear => set(&mut fields.day_of_year, value)?,
                    DateNumber::Weekday => {
                        set(&mut fields.weekday, BadiWeekday::try_from(small(value))?)?
                    }
                    DateNumber::KullIShay => set(&mut fields.kull_i_shay, small(value))?,
                    DateNumber::Vahid => set(&mut fields.vahid, small(value))?,
                    DateNumber::YearInVahid => {
                        set(&mut fields.year_in_vahid, YearName::try_from(small(value))?)?
                    }
                }
                Ok(Some(length))
            }
            DateItem::Name(name, form) => {
                let found = match name {
                    DateName::Month => read_name(text, *form, language)
                        .map(|(month, length)| set(&mut fields.month, month).map(|()| length)),
                    DateName::Weekday => {
                        read_name(text, *form, language).map(|(weekday, length)| {
                            set(&mut fields.weekday, weekday).map(|()| length)
                        })
                    }
                    DateName::YearInVahid => {
                        read_name(text, *form, language).map(|(year, length)| {
                            set(&mut fields.year_in_vahid, year).map(|()| length)
                        })
                    }
                };
                found.transpose()
            }
        }
    }
}

/// chrono's error for a clock time, as this crate's: `at` is where the
/// piece began.
fn from_chrono(kind: ParseErrorKind, at: usize) -> BadiDateError {
    match kind {
        ParseErrorKind::NotEnough => BadiDateError::TextIncomplete,
        ParseErrorKind::Impossible => BadiDateError::TextConflicting,
        _ => BadiDateError::TextNotMatching(at),
    }
}

impl TimeItem {
    /// Reads this piece from the start of `text` with chrono. Returns the
    /// bytes taken.
    fn read(self, text: &str, at: usize, parsed: &mut Parsed) -> Result<usize, BadiDateError> {
        let rest =
            chrono::format::parse_and_remainder(parsed, text, iter::once(self.chrono_item()))
                .map_err(|error| from_chrono(error.kind(), at))?;
        Ok(text.len() - rest.len())
    }
}

impl NaiveBadiDate {
    /// Reads a date from text with a format, names in English:
    /// `"5 Qawl 183"` with [`DateFormat::DAY_MONTH_YEAR`]. The errors are in
    /// "Reading dates from text" in the design, and those of
    /// [`NaiveBadiDate::new`] for a date not in the calendar.
    pub fn parse_from_str(text: &str, format: &DateFormat) -> Result<Self, BadiDateError> {
        Self::parse_from_str_localized(text, format, &langid!("en"))
    }

    /// Reads a date from text with a format, names in a language, by its
    /// language tag (`langid!("ar")`), as `format_localized` writes them.
    pub fn parse_from_str_localized(
        text: &str,
        format: &DateFormat,
        language: &LanguageIdentifier,
    ) -> Result<Self, BadiDateError> {
        let mut fields = Fields::default();
        let mut at = 0;
        for item in format.items() {
            let length = item
                .read(&text[at..], language, &mut fields)?
                .ok_or(BadiDateError::TextNotMatching(at))?;
            at += length;
        }
        if at < text.len() {
            return Err(BadiDateError::TextTooLong(at));
        }
        fields.date()
    }
}

/// Reads the plain text form, such as `"183-14-05"`
/// ([`DateFormat::YEAR_MONTH_DAY`]).
impl FromStr for NaiveBadiDate {
    type Err = BadiDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse_from_str(text, &DateFormat::YEAR_MONTH_DAY)
    }
}

impl NaiveBadiDateTime {
    /// Reads a date and clock time from text with a format, names in
    /// English: `"5 Qawl 183 14:05"` with
    /// [`NaiveDateTimeFormat::DAY_MONTH_YEAR_TIME`]. The clock time is read
    /// by chrono.
    pub fn parse_from_str(text: &str, format: &NaiveDateTimeFormat) -> Result<Self, BadiDateError> {
        Self::parse_from_str_localized(text, format, &langid!("en"))
    }

    /// Reads a date and clock time from text with a format, names in a
    /// language, by its language tag (`langid!("ar")`).
    pub fn parse_from_str_localized(
        text: &str,
        format: &NaiveDateTimeFormat,
        language: &LanguageIdentifier,
    ) -> Result<Self, BadiDateError> {
        let mut fields = Fields::default();
        let mut parsed = Parsed::new();
        let mut at = 0;
        for item in format.items() {
            let length = match item {
                NaiveDateTimeItem::Date(item) => item
                    .read(&text[at..], language, &mut fields)?
                    .ok_or(BadiDateError::TextNotMatching(at))?,
                NaiveDateTimeItem::Time(item) => item.read(&text[at..], at, &mut parsed)?,
            };
            at += length;
        }
        if at < text.len() {
            return Err(BadiDateError::TextTooLong(at));
        }
        let date = fields.date()?;
        let time: NaiveTime = parsed
            .to_naive_time()
            .map_err(|error| from_chrono(error.kind(), at))?;
        Ok(date.and_time(time))
    }
}
