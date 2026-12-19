//! Reading dates from text with a format ("Reading dates from text" in
//! `docs/design.md`).

use std::{iter, str::FromStr};

use chrono::{
    NaiveTime,
    format::{ParseErrorKind, Parsed},
};
use icu_locale_core::{LanguageIdentifier, langid};
use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{CodePointMapData, CodePointMapDataBorrowed, props::GeneralCategory};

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

/// Splits each letter into its base letter and its marks (NFD).
const NFD: DecomposingNormalizerBorrowed<'static> = DecomposingNormalizerBorrowed::new_nfd();

/// Each character's Unicode category, to find the marks.
const CATEGORIES: CodePointMapDataBorrowed<'static, GeneralCategory> =
    CodePointMapData::<GeneralCategory>::new();

fn is_mark(c: char) -> bool {
    CATEGORIES.get(c) == GeneralCategory::NonspacingMark
}

/// A name or typed text as a search engine compares it: lower case, every
/// accent, dot, underline and vowel mark dropped, and only letters and
/// digits kept, so "Masá’il", "Masāʼil" and "masail" are the same, as are
/// "Ayyám-i-Há" and "Ayyam i Ha". Arabic letters written several ways are
/// one, as in Lucene's ArabicNormalizer and PersianNormalizer: ة as ه, ى,
/// the Persian ی and ے as ي, ک as ك, ۀ and ہ as ه; أ إ آ become ا when
/// their hamza or madda mark is dropped. The stretching mark ـ is dropped,
/// and so are ʼ ʻ ʾ ʿ, which Unicode counts as letters but are written for
/// hamza and ‘ayn.
fn fold(text: &str) -> Vec<char> {
    let letters = text.chars().flat_map(char::to_lowercase).map(|c| match c {
        '\u{629}' | '\u{6c0}' | '\u{6c1}' => '\u{647}',
        '\u{649}' | '\u{6cc}' | '\u{6d2}' => '\u{64a}',
        '\u{6a9}' => '\u{643}',
        c => c,
    });
    NFD.normalize_iter(letters)
        .filter(|&c| c.is_alphanumeric() && !is_mark(c) && !is_dropped_letter(c))
        .collect()
}

/// The stretching mark ـ, and ʻ ʼ ʾ ʿ, written for hamza and ‘ayn.
fn is_dropped_letter(c: char) -> bool {
    matches!(c, '\u{640}' | '\u{2bb}' | '\u{2bc}' | '\u{2be}' | '\u{2bf}')
}

/// Whether a character can be part of a name as people type it: a letter,
/// a mark, an apostrophe or a hyphen. Digits, spaces and other punctuation
/// end it.
fn in_word(c: char) -> bool {
    c.is_alphabetic()
        || is_mark(c)
        || matches!(
            c,
            '\'' | '`'
                | '\u{b4}'
                | '\u{2018}'
                | '\u{2019}'
                | '\u{2bb}'
                | '\u{2bc}'
                | '-'
                | '\u{2010}'
                | '\u{2011}'
        )
}

/// Where the first 1, 2, … `most` words at the start of `text` end, in
/// bytes; the words are separated by spaces.
fn word_ends(text: &str, most: usize) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut at = 0;
    while ends.len() < most {
        let length: usize = text[at..]
            .chars()
            .take_while(|&c| in_word(c))
            .map(char::len_utf8)
            .sum();
        if length == 0 {
            break;
        }
        ends.push(at + length);
        at = text.len() - text[at + length..].trim_start().len();
    }
    ends
}

/// The number of letters changed, missing, added, or swapped with the next
/// (optimal string alignment distance), as Elasticsearch counts edits.
fn distance(a: &[char], b: &[char]) -> usize {
    // Three rows of the table: two rows back, the last row, this row.
    let mut two_back: Vec<usize> = vec![0; b.len() + 1];
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut row = vec![i + 1; b.len() + 1];
        for (j, &cb) in b.iter().enumerate() {
            let changed = last[j] + usize::from(ca != cb);
            let mut best = changed.min(last[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && a[i - 1] == cb && b[j - 1] == ca {
                best = best.min(two_back[j - 1] + 1);
            }
            row[j + 1] = best;
        }
        two_back = std::mem::replace(&mut last, row);
    }
    last[b.len()]
}

/// How many edits a typed word of this many letters may have, as
/// Elasticsearch's fuzziness AUTO: none for 1–2, one for 3–5, two above.
fn edits_allowed(letters: usize) -> usize {
    match letters {
        0..=2 => 0,
        3..=5 => 1,
        _ => 2,
    }
}

/// The value whose name, in the form, `text` starts with, read as a search
/// engine reads it: normalized ([`fold`]), with a few typing mistakes
/// allowed ([`edits_allowed`]). The closest name wins, over the fewest
/// words; if two names are equally close, none is taken. Returns the value
/// and the bytes it takes.
fn read_name<N: Named>(
    text: &str,
    form: NameForm,
    language: &LanguageIdentifier,
) -> Option<(N, usize)> {
    let names: Vec<(N, Vec<char>, usize)> = N::ALL
        .iter()
        .map(|&value| {
            let name = value.in_form(form, language);
            // Its parts between spaces or hyphens: "Ayyám-i-Há" may be
            // typed "Ayyam i Ha".
            let words = name
                .split(|c: char| c.is_whitespace() || c == '-')
                .filter(|word| !word.is_empty())
                .count();
            (value, fold(name), words)
        })
        .collect();
    let most_words = names.iter().map(|(_, _, words)| *words).max().unwrap_or(1);
    // The closest so far: its distance, value and end; and whether another
    // value is as close.
    let mut best: Option<(usize, N, usize)> = None;
    let mut tied = false;
    for end in word_ends(text, most_words) {
        let typed = fold(&text[..end]);
        let allowed = edits_allowed(typed.len());
        for (value, name, _) in &names {
            let edits = distance(&typed, name);
            if edits > allowed {
                continue;
            }
            match best {
                Some((closest, _, _)) if edits > closest => {}
                Some((closest, seen, _)) if edits == closest => tied |= seen != *value,
                _ => {
                    best = Some((edits, *value, end));
                    tied = false;
                }
            }
        }
    }
    if tied {
        return None;
    }
    best.map(|(_, value, end)| (value, end))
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

#[cfg(test)]
mod tests {
    use super::fold;

    // Each pair is the same once normalized. Latin: accents, the underline
    // and apostrophes dropped, capitals ignored. Arabic: Lucene's
    // ArabicNormalizer and PersianNormalizer
    // (lucene/analysis/common/src/java/org/apache/lucene/analysis/ar/ and
    // fa/, https://github.com/apache/lucene).
    #[test]
    fn same_once_normalized() {
        for (a, b) in [
            ("Masāʼil", "masail"),
            ("Masāʾil", "masail"),
            ("ʿAlāʾ", "Ala"),
            ("ʻIzzat", "izzat"),
            ("S͟haraf", "SHARAF"),
            ("Ayyám-i-Há", "ayyam i ha"),
            ("رحمة", "رحمه"),
            ("ابهى", "ابهي"),
            ("بهی", "بهي"),
            ("ملک", "ملك"),
            ("ۀ", "ه"),
            ("ے", "ي"),
            ("أسماء", "اسماء"),
            ("آ", "ا"),
            ("إ", "ا"),
            ("قَوْل", "قول"),
            ("قـول", "قول"),
        ] {
            assert_eq!(fold(a), fold(b), "{a} {b}");
        }
        // Different letters stay different.
        assert_ne!(fold("Jalál"), fold("Jamál"));
        assert_ne!(fold("ب"), fold("ت"));
    }
}
