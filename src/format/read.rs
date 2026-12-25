//! Reading dates from text with a format ("Reading dates from text" in
//! `docs/design.md`).

use std::{ops::RangeInclusive, str::FromStr};

use icu_locale_core::{LanguageIdentifier, langid};
use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{CodePointMapData, CodePointMapDataBorrowed, props::GeneralCategory};
use jiff::civil::Time;

use super::{
    DateFormat, DateItem, DateName, DateNumber, DateTimeFormat, DateTimeItem, NameForm, TimeItem,
    TimeNumber,
};
use crate::{
    BadiCycle, BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, BadiWeekday, Named,
    YearName,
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
    fn date(&self) -> Result<BadiDate, BadiDateError> {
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
            (Some(month), Some(day), _) => BadiDate::new(year, month, day)?,
            (_, _, Some(day_of_year)) => BadiDate::from_day_of_year(year, day_of_year)?,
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

/// Whether a character can be part of a word of a name as people type it: a
/// letter, a mark or an apostrophe. Digits, spaces, hyphens and other
/// punctuation end it.
fn in_word(c: char) -> bool {
    c.is_alphabetic()
        || is_mark(c)
        || matches!(
            c,
            '\'' | '`' | '\u{b4}' | '\u{2018}' | '\u{2019}' | '\u{2bb}' | '\u{2bc}'
        )
}

/// Whether a character can stand between two words of a name: a space, or a
/// hyphen as in Ayyám-i-Há.
fn between_words(c: char) -> bool {
    c.is_whitespace() || matches!(c, '-' | '\u{2010}' | '\u{2011}')
}

/// Where the first 1, 2, … `most` words at the start of `text` end, in
/// bytes; the words are separated by spaces or hyphens.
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
        at = text.len() - text[at + length..].trim_start_matches(between_words).len();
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
            let name = form.of(value, language);
            // Its parts between spaces or hyphens: "Ayyám-i-Há" may be
            // typed "Ayyam i Ha".
            let words = name
                .split(between_words)
                .filter(|word| !word.is_empty())
                .count();
            (value, fold(name), words)
        })
        .collect();
    let most_words = names
        .iter()
        .map(|(_, _, words)| *words)
        .max()
        .expect("a named value type must have at least one name");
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
fn read_number<T: FromStr>(text: &str, width: usize) -> Option<(T, usize)> {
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

/// Converts a parsed number to `u8`, saturating larger input at 255 so later
/// validation rejects it without overflowing.
fn to_u8_saturating(value: u16) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl DateItem {
    /// Reads this piece from the start of `text`, which is `at` this position
    /// (in bytes) in the whole text. Returns the bytes taken.
    fn read(
        &self,
        text: &str,
        at: usize,
        language: &LanguageIdentifier,
        fields: &mut Fields,
    ) -> Result<usize, BadiDateError> {
        let no_match = || BadiDateError::TextNotMatching(at);
        match self {
            DateItem::Text(fixed) => read_text(text, fixed).ok_or_else(no_match),
            DateItem::Number(number, _) => {
                // The year takes up to 4 digits; the rest their width.
                let width = match number {
                    DateNumber::Year => 4,
                    number => number.width(),
                };
                let (value, length) = read_number(text, width).ok_or_else(no_match)?;
                match number {
                    DateNumber::Year => set(&mut fields.year, value)?,
                    DateNumber::Month => set(
                        &mut fields.month,
                        BadiMonth::try_from(to_u8_saturating(value))?,
                    )?,
                    DateNumber::Day => set(&mut fields.day, value)?,
                    DateNumber::DayOfYear => set(&mut fields.day_of_year, value)?,
                    DateNumber::Weekday => set(
                        &mut fields.weekday,
                        BadiWeekday::try_from(to_u8_saturating(value))?,
                    )?,
                    DateNumber::KullIShay => set(&mut fields.kull_i_shay, to_u8_saturating(value))?,
                    DateNumber::Vahid => set(&mut fields.vahid, to_u8_saturating(value))?,
                    DateNumber::YearInVahid => set(
                        &mut fields.year_in_vahid,
                        YearName::try_from(to_u8_saturating(value))?,
                    )?,
                }
                Ok(length)
            }
            DateItem::Name(name, form) => match name {
                DateName::Month => {
                    let (month, length) = read_name(text, *form, language).ok_or_else(no_match)?;
                    set(&mut fields.month, month).map(|()| length)
                }
                DateName::Weekday => {
                    let (weekday, length) =
                        read_name(text, *form, language).ok_or_else(no_match)?;
                    set(&mut fields.weekday, weekday).map(|()| length)
                }
                DateName::YearInVahid => {
                    let (year, length) = read_name(text, *form, language).ok_or_else(no_match)?;
                    set(&mut fields.year_in_vahid, year).map(|()| length)
                }
            },
        }
    }
}

/// Reads all of `text`, each of a format's `items` in turn. `read` takes an
/// item, the text from there on and its position (in bytes), and returns
/// the bytes taken.
fn read_items<I>(
    text: &str,
    items: &[I],
    mut read: impl FnMut(&I, &str, usize) -> Result<usize, BadiDateError>,
) -> Result<(), BadiDateError> {
    let mut at = 0;
    for item in items {
        at += read(item, &text[at..], at)?;
    }
    if at < text.len() {
        return Err(BadiDateError::TextTooLong(at));
    }
    Ok(())
}

#[derive(Default)]
struct TimeFields {
    hour: Option<i8>,
    hour12: Option<i8>,
    minute: Option<i8>,
    second: Option<i8>,
    nanosecond: Option<i32>,
    pm: Option<bool>,
}

impl TimeFields {
    /// The clock time the parts give, by chrono's rules: a 12-hour clock
    /// needs am or pm, the minute is always needed, and a fraction needs
    /// its second. Parts that disagree are an error.
    fn time(&self) -> Result<Time, BadiDateError> {
        let hour = match (self.hour, self.hour12, self.pm) {
            (Some(hour), hour12, pm) => {
                if hour12.is_some_and(|hour12| hour12 % 12 != hour % 12)
                    || pm.is_some_and(|pm| pm != (hour >= 12))
                {
                    return Err(BadiDateError::TextConflicting);
                }
                hour
            }
            (None, Some(hour12), Some(pm)) => hour12 % 12 + if pm { 12 } else { 0 },
            _ => return Err(BadiDateError::TextIncomplete),
        };
        let minute = self.minute.ok_or(BadiDateError::TextIncomplete)?;
        if self.second.is_none() && self.nanosecond.is_some() {
            return Err(BadiDateError::TextIncomplete);
        }
        Ok(Time::new(
            hour,
            minute,
            self.second.unwrap_or(0),
            self.nanosecond.unwrap_or(0),
        )?)
    }
}

/// The nanoseconds in a fraction of a second after its dot, and the bytes
/// taken: exactly `digits` digits, or any number, cut at nanoseconds.
fn read_fraction(text: &str, digits: Option<usize>) -> Option<(i32, usize)> {
    let rest = text.strip_prefix('.')?;
    let found = rest.bytes().take_while(u8::is_ascii_digit).count();
    let count = digits.unwrap_or(found);
    if found == 0 || found < count {
        return None;
    }
    let used = count.min(9);
    let value = rest[..used].parse::<i32>().ok()?;
    Some((value * 10_i32.pow(9 - used as u32), count + 1))
}

impl TimeItem {
    /// Reads this piece from the start of `text`. Returns the bytes taken.
    fn read(self, text: &str, at: usize, fields: &mut TimeFields) -> Result<usize, BadiDateError> {
        let no_match = || BadiDateError::TextNotMatching(at);
        // A two-digit part of the clock time, within its range.
        let two_digits = |slot: &mut Option<i8>, range: RangeInclusive<i8>| {
            let (value, length) = read_number(text, 2)
                .filter(|(value, _)| range.contains(value))
                .ok_or_else(no_match)?;
            set(slot, value).map(|()| length)
        };
        // A fraction prints nothing on a whole second, so without its dot it
        // reads nothing.
        let fraction = |slot: &mut Option<i32>, digits| {
            if !text.starts_with('.') {
                return Ok(0);
            }
            let (nanos, length) = read_fraction(text, digits).ok_or_else(no_match)?;
            set(slot, nanos).map(|()| length)
        };
        match self {
            TimeItem::Number(number, _) => match number {
                TimeNumber::Hour => two_digits(&mut fields.hour, 0..=23),
                TimeNumber::Hour12 => two_digits(&mut fields.hour12, 1..=12),
                TimeNumber::Minute => two_digits(&mut fields.minute, 0..=59),
                TimeNumber::Second if matches!(read_number(text, 2), Some((60, _))) => {
                    Err(BadiDateError::LeapSecondNotSupported)
                }
                TimeNumber::Second => two_digits(&mut fields.second, 0..=59),
                TimeNumber::Nanosecond => {
                    let (value, length) = read_number(text, 9).ok_or_else(no_match)?;
                    set(&mut fields.nanosecond, value)?;
                    Ok(length)
                }
            },
            TimeItem::LowerAmPm | TimeItem::UpperAmPm => {
                let lower = text.get(..2).map(str::to_ascii_lowercase);
                let pm = match lower.as_deref() {
                    Some("am") => false,
                    Some("pm") => true,
                    _ => return Err(no_match()),
                };
                set(&mut fields.pm, pm)?;
                Ok(2)
            }
            TimeItem::Fraction => fraction(&mut fields.nanosecond, None),
            TimeItem::Fraction3 => fraction(&mut fields.nanosecond, Some(3)),
            TimeItem::Fraction6 => fraction(&mut fields.nanosecond, Some(6)),
            TimeItem::Fraction9 => fraction(&mut fields.nanosecond, Some(9)),
        }
    }
}

impl BadiDate {
    /// Parses a Badí‘ date from `text` using `format`, with English names
    /// (for example, `"5 Qawl 183"` with [`DateFormat::DAY_MONTH_YEAR`]).
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::TextNotMatching`], [`BadiDateError::TextIncomplete`],
    /// [`BadiDateError::TextConflicting`], [`BadiDateError::TextTooLong`], or
    /// the date validation errors of [`BadiDate::new`].
    pub fn parse_from_str(text: &str, format: &DateFormat) -> Result<Self, BadiDateError> {
        Self::parse_from_str_localized(text, format, &langid!("en"))
    }

    /// Parses a Badí‘ date from `text` using `format` and names in `language`
    /// (for example, `langid!("ar")`).
    ///
    /// # Errors
    ///
    /// Same as [`Self::parse_from_str`].
    pub fn parse_from_str_localized(
        text: &str,
        format: &DateFormat,
        language: &LanguageIdentifier,
    ) -> Result<Self, BadiDateError> {
        let mut fields = Fields::default();
        read_items(text, format.items(), |item, text, at| {
            item.read(text, at, language, &mut fields)
        })?;
        fields.date()
    }
}

impl BadiDateTime {
    /// Parses a Badí‘ date and wall-clock time from `text` using `format`,
    /// with English names (for example, `"5 Qawl 183 14:05"` with
    /// [`DateTimeFormat::DAY_MONTH_YEAR_TIME`]).
    ///
    /// # Errors
    ///
    /// Same as [`BadiDate::parse_from_str`], plus
    /// [`BadiDateError::LeapSecondNotSupported`] if the input specifies second `60`.
    pub fn parse_from_str(text: &str, format: &DateTimeFormat) -> Result<Self, BadiDateError> {
        Self::parse_from_str_localized(text, format, &langid!("en"))
    }

    /// Parses a Badí‘ date and wall-clock time from `text` using `format` and
    /// names in `language` (for example, `langid!("ar")`).
    ///
    /// # Errors
    ///
    /// Same as [`Self::parse_from_str`].
    pub fn parse_from_str_localized(
        text: &str,
        format: &DateTimeFormat,
        language: &LanguageIdentifier,
    ) -> Result<Self, BadiDateError> {
        let mut fields = Fields::default();
        let mut time_fields = TimeFields::default();
        read_items(text, format.items(), |item, text, at| match item {
            DateTimeItem::Date(item) => item.read(text, at, language, &mut fields),
            DateTimeItem::Time(item) => item.read(text, at, &mut time_fields),
        })?;
        let date = fields.date()?;
        let time = time_fields.time()?;
        Ok(date.and_time(time))
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::TimeTestExt as _;
    use jiff::civil::Time;
    // Reading dates from text ("Reading dates from text" in `docs/design.md`).
    //
    // 5 Qawl 183 ends on Friday 27 November 2026 (Istiqlál): bahai.org gives
    // the Day of the Covenant (4 Qawl) in 183 B.E. as 26 November 2026. It is
    // day 252 of the year (13 months of 19 days, then 5), and 183 BE is year 12
    // (Javáb) of Váḥid 10 of Kull-i-S͟hay’ 1 (A. Bolhuis, "The First
    // Kull-i-S͟hay’ of the Bahá’í Era",
    // <https://bahai-library.com/bolhuis_kull_shay>).

    use crate::format::{DateFormat, DateTimeFormat};
    use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMonth, langid};

    fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
        BadiDate::new(year, month, day).unwrap()
    }

    fn qawl_5() -> BadiDate {
        date(183, BadiMonth::Qawl, 5)
    }

    /// Reads `text` with the format string `format`, in English.
    fn read(text: &str, format: &str) -> Result<BadiDate, BadiDateError> {
        BadiDate::parse_from_str(text, &DateFormat::parse(format).unwrap())
    }

    #[test]
    fn ready_made_format() {
        assert_eq!(
            BadiDate::parse_from_str("5 Qawl 183", &DateFormat::DAY_MONTH_YEAR).unwrap(),
            qawl_5()
        );
        assert_eq!(
            BadiDate::parse_from_str("Istiqlál, 5 Qawl 183", &DateFormat::WEEKDAY_DAY_MONTH_YEAR)
                .unwrap(),
            qawl_5()
        );
    }

    // A hyphen after a name belongs to the format. Only Ayyám-i-Há has
    // hyphens in its name. Written out, then every month there and back.
    #[test]
    fn names_between_hyphens() {
        for (text, format) in [
            ("05-Qawl-183", "%d-%B-%Y"),
            ("Istiqlál-05-Qawl-183", "%A-%d-%B-%Y"),
            ("183-Qawl-Istiqlál-05", "%Y-%B-%A-%d"),
            ("Qawl--5 183", "%B--%d %Y"),
        ] {
            assert_eq!(read(text, format).unwrap(), qawl_5(), "{text}");
        }
        for text in ["2-Ayyám-i-Há-183", "2-Ayyam i Ha-183", "2-ayyamiha-183"] {
            assert_eq!(
                read(text, "%d-%B-%Y").unwrap(),
                date(183, BadiMonth::AyyamIHa, 2),
                "{text}"
            );
        }
        for &month in BadiMonth::ALL {
            let day = date(183, month, 1);
            for format in ["%d-%B-%Y", "%B-%A-%d-%Y", "%A-%=B-%d-%Y", "%~B-%Y-%d"] {
                let text = day.format(&DateFormat::parse(format).unwrap()).to_string();
                assert_eq!(read(&text, format).unwrap(), day, "{text}");
            }
        }
    }

    // Numbers are read padded or not, from 1 digit up to their width.
    #[test]
    fn numbers() {
        for text in ["05 14 183", "5 14 183", " 5 14 0183"] {
            assert_eq!(read(text, "%d %m %Y").unwrap(), qawl_5(), "{text}");
        }
        assert_eq!(read(" 5/14/183", "%e/%m/%Y").unwrap(), qawl_5());
        assert_eq!(read("183 252", "%Y %j").unwrap(), qawl_5());
        assert_eq!(read("183 252 7", "%Y %j %u").unwrap(), qawl_5());
    }

    // Spaces in the format match any spaces in the text, as in chrono.
    #[test]
    fn spaces() {
        for text in ["5 Qawl 183", "5   Qawl  183", "5Qawl183"] {
            assert_eq!(read(text, "%-d %B %Y").unwrap(), qawl_5(), "{text}");
        }
    }

    // Names ignore capitals, and are read with their marks or typed plainly.
    #[test]
    fn names_spelled_plainly() {
        let masail_5 = date(183, BadiMonth::Masail, 5);
        for text in [
            "5 Masá’il 183",
            "5 Masa'il 183",
            "5 Masail 183",
            "5 MASAIL 183",
            "5 masá’il 183",
            // Mistakes: the accent or the apostrophe in the wrong place, the
            // wrong apostrophe, a macron as other transliterations write it.
            "5 Masá'il 183",
            "5 Masa'íl 183",
            "5 Ma'sail 183",
            "5 Masa‘il 183",
            "5 Masāʼil 183",
        ] {
            assert_eq!(read(text, "%-d %B %Y").unwrap(), masail_5, "{text}");
        }
        let sharaf_1 = date(183, BadiMonth::Sharaf, 1);
        for text in ["1 S͟haraf 183", "1 Sharaf 183"] {
            assert_eq!(read(text, "%-d %B %Y").unwrap(), sharaf_1, "{text}");
        }
        let ala_1 = date(183, BadiMonth::Ala, 1);
        for text in ["1 ‘Alá’ 183", "1 'Ala' 183", "1 Ala 183"] {
            assert_eq!(read(text, "%-d %B %Y").unwrap(), ala_1, "{text}");
        }
        // An accent written as a separate mark (a + U+0301) reads the same.
        assert_eq!(read("5 Masa\u{301}’il 183", "%-d %B %Y").unwrap(), masail_5);
        // Hyphens and spaces inside a name, as people type them.
        let ayyam_i_ha_1 = date(183, BadiMonth::AyyamIHa, 1);
        for text in [
            "1 Ayyám-i-Há 183",
            "1 Ayyam-i-Ha 183",
            "1 Ayyam i Ha 183",
            "1 Ayyamiha 183",
            "1 ayyam-i-ha 183",
        ] {
            assert_eq!(read(text, "%-d %B %Y").unwrap(), ayyam_i_ha_1, "{text}");
        }
        // Underlined pairs and dots below, typed plainly.
        let mashiyyat_1 = date(183, BadiMonth::Mashiyyat, 1);
        assert_eq!(read("1 Mashiyyat 183", "%-d %B %Y").unwrap(), mashiyyat_1);
        let azamat_1 = date(183, BadiMonth::Azamat, 1);
        assert_eq!(read("1 Azamat 183", "%-d %B %Y").unwrap(), azamat_1);
    }

    // Typing mistakes, read as search engines read them: a letter changed,
    // missing, added, or two letters swapped. Names of 1–2 letters must match
    // exactly, 3–5 letters allow one mistake, longer names two (Elasticsearch,
    // fuzziness AUTO).
    #[test]
    fn names_with_typing_mistakes() {
        for (text, month) in [
            ("5 Masial 183", BadiMonth::Masail),
            ("5 Masil 183", BadiMonth::Masail),
            ("5 Massail 183", BadiMonth::Masail),
            ("5 Qwal 183", BadiMonth::Qawl),
            ("5 Qaul 183", BadiMonth::Qawl),
            ("5 Mashiyat 183", BadiMonth::Mashiyyat),
            ("5 Mashyat 183", BadiMonth::Mashiyyat),
            ("5 Sharraf 183", BadiMonth::Sharaf),
            ("5 Sultaan 183", BadiMonth::Sultan),
            ("5 Rahmet 183", BadiMonth::Rahmat),
            ("5 Kalimaat 183", BadiMonth::Kalimat),
            ("5 Azammat 183", BadiMonth::Azamat),
            ("5 Speach 183", BadiMonth::Qawl),
        ] {
            let format = if text.contains("Speach") {
                "%-d %=B %Y"
            } else {
                "%-d %B %Y"
            };
            assert_eq!(read(text, format).unwrap(), date(183, month, 5), "{text}");
        }
        // Ayyám-i-Há 183 has 4 days.
        assert_eq!(
            read("1 Ayam-i-Ha 183", "%-d %B %Y").unwrap(),
            date(183, BadiMonth::AyyamIHa, 1)
        );
        assert_eq!(
            read("Istiqlaal 5 Qawl 183", "%A %-d %B %Y").unwrap(),
            qawl_5()
        );
        // "Istiklal" is one letter from Istiqlál and from Istijlál: unclear.
        assert!(matches!(
            read("Istiklal 5 Qawl 183", "%A %-d %B %Y"),
            Err(BadiDateError::TextNotMatching(0))
        ));
        assert_eq!(
            read("Javab 10 1 14 5", "%:Y %:V %:K %m %d").unwrap(),
            qawl_5()
        );
    }

    // A mistake as close to two names as to each other is not a guess: "Jabal"
    // is one letter from Jalál and from Jamál. Too many mistakes, and a short
    // name with any mistake, don't match.
    #[test]
    fn names_too_far_or_unclear() {
        for text in ["5 Jabal 183", "5 Qxyz 183", "5 Masxyzl 183"] {
            assert!(
                matches!(
                    read(text, "%-d %B %Y"),
                    Err(BadiDateError::TextNotMatching(2))
                ),
                "{text}"
            );
        }
        // Bá’ and Ab are 2 letters: "Bb" matches neither.
        assert!(matches!(
            read("Bb 10 1 1 1", "%:Y %:V %:K %m %d"),
            Err(BadiDateError::TextNotMatching(0))
        ));
    }

    // Arabic as search engines read it (Lucene's ArabicNormalizer and
    // PersianNormalizer): vowel marks dropped; أ إ آ as ا, ة as ه, ى as ي; the
    // Persian ی and ک as ي and ك.
    #[test]
    fn arabic_spelled_variously() {
        let arabic = |text: &str| {
            BadiDate::parse_from_str_localized(
                text,
                &DateFormat::parse("%-d %B %Y").unwrap(),
                &langid!("ar"),
            )
        };
        assert_eq!(arabic("5 قَوْل 183").unwrap(), qawl_5());
        assert_eq!(
            arabic("5 أسماء 183").unwrap(),
            date(183, BadiMonth::Asma, 5)
        );
        assert_eq!(
            arabic("5 رحمه 183").unwrap(),
            date(183, BadiMonth::Rahmat, 5)
        );
        assert_eq!(
            arabic("5 مشيه 183").unwrap(),
            date(183, BadiMonth::Mashiyyat, 5)
        );
        assert_eq!(arabic("5 ملک 183").unwrap(), date(183, BadiMonth::Mulk, 5));
        assert_eq!(arabic("5 علاء 183").unwrap(), date(183, BadiMonth::Ala, 5));
        let year = |text: &str| {
            BadiDate::parse_from_str_localized(
                text,
                &DateFormat::parse("%:Y %:V %:K %m %d").unwrap(),
                &langid!("ar"),
            )
            .map(|date| date.year())
        };
        // Bahí (بهي, year 17) typed with the Persian ی; Abhá (ابهى, 18) with ي.
        assert_eq!(year("بهی 10 1 1 1").unwrap(), 188);
        assert_eq!(year("ابهي 10 1 1 1").unwrap(), 189);
    }

    // Each name code reads its own form: the name, the transliteration or the
    // meaning.
    #[test]
    fn name_forms() {
        assert_eq!(read("5 Speech 183", "%-d %=B %Y").unwrap(), qawl_5());
        assert_eq!(read("5 speech 183", "%-d %=B %Y").unwrap(), qawl_5());
        assert_eq!(read("5 Qawl 183", "%-d %~B %Y").unwrap(), qawl_5());
        assert!(matches!(
            read("5 Speech 183", "%-d %B %Y"),
            Err(BadiDateError::TextNotMatching(2))
        ));
        assert_eq!(
            read("Independence 5 Qawl 183", "%=A %-d %B %Y").unwrap(),
            qawl_5()
        );
    }

    // Names in a chosen language, as format_localized writes them.
    #[test]
    fn names_in_a_language() {
        let format = DateFormat::parse("%-d %B %Y").unwrap();
        assert_eq!(
            BadiDate::parse_from_str_localized("5 قول 183", &format, &langid!("ar")).unwrap(),
            qawl_5()
        );
        // A language the crate doesn't have: the name is the transliteration,
        // the meaning English.
        assert_eq!(
            BadiDate::parse_from_str_localized("5 Qawl 183", &format, &langid!("ja")).unwrap(),
            qawl_5()
        );
        let meaning = DateFormat::parse("%-d %=B %Y").unwrap();
        assert_eq!(
            BadiDate::parse_from_str_localized("5 Speech 183", &meaning, &langid!("ja")).unwrap(),
            qawl_5()
        );
    }

    // The year from its Kull-i-S͟hay’, Váḥid and year in the Váḥid; the longest
    // year name that fits is taken.
    #[test]
    fn cycles() {
        assert_eq!(
            read("1 10 12 14 05", "%:K %:V %:y %m %d").unwrap(),
            qawl_5()
        );
        assert_eq!(
            read("Javáb 10 1 14 5", "%:Y %:V %:K %m %d").unwrap(),
            qawl_5()
        );
        // Years 3 (Ab), 18 (Abhá), 9 (Bahá), 11 (Bahháj) and 17 (Bahí) of
        // Váḥid 10: (10 − 1) × 19 + the year in the Váḥid.
        for (name, year) in [
            ("Ab", 174),
            ("Abhá", 189),
            ("Bahá", 180),
            ("Bahháj", 182),
            ("Bahí", 188),
        ] {
            assert_eq!(
                read(&format!("{name} 10 1 1 1"), "%:Y %:V %:K %m %d")
                    .map(|d| d.year())
                    .unwrap(),
                year,
                "{name}"
            );
        }
    }

    // Every part read must agree with the date.
    #[test]
    fn conflicting_parts() {
        for (text, format) in [
            ("Jalál 5 Qawl 183", "%A %-d %B %Y"),
            ("1 5 Qawl 183", "%u %-d %B %Y"),
            ("13 5 Qawl 183", "%m %-d %B %Y"),
            ("183 11 14 5", "%Y %:y %m %d"),
            ("183 9 14 5", "%Y %:V %m %d"),
            ("183 251 14 5", "%Y %j %m %d"),
            ("Unity 183 14 5", "%=:Y %Y %m %d"),
        ] {
            assert!(
                matches!(read(text, format), Err(BadiDateError::TextConflicting)),
                "{text}"
            );
        }
        // The same part twice, agreeing, is fine.
        assert_eq!(read("14 Qawl 5 183", "%m %B %d %Y").unwrap(), qawl_5());
    }

    #[test]
    fn incomplete() {
        for (text, format) in [
            ("5 Qawl", "%-d %B"),
            ("Qawl 183", "%B %Y"),
            ("5 183", "%d %Y"),
            ("10 12 14 5", "%:V %:y %m %d"),
        ] {
            assert!(
                matches!(read(text, format), Err(BadiDateError::TextIncomplete)),
                "{text}"
            );
        }
    }

    #[test]
    fn not_matching() {
        for (text, format, at) in [
            ("5 Qawl, 183", "%-d %B %Y", 6),
            ("5 Foo 183", "%-d %B %Y", 2),
            ("5-14-183", "%-d/%m/%Y", 1),
            ("x5 Qawl 183", "%-d %B %Y", 0),
            ("5 Qawl", "%-d %B %Y", 6),
        ] {
            assert!(
                matches!(
                    read(text, format),
                    Err(BadiDateError::TextNotMatching(actual)) if actual == at
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn too_long() {
        assert!(matches!(
            read("5 Qawl 183 B.E.", "%-d %B %Y"),
            Err(BadiDateError::TextTooLong(10))
        ));
        assert_eq!(read("5 Qawl 183 B.E.", "%-d %B %Y B.E.").unwrap(), qawl_5());
    }

    // A date not in the calendar is the same error as from BadiDate::new.
    #[test]
    fn out_of_range() {
        assert!(matches!(
            read("20 Qawl 183", "%-d %B %Y"),
            Err(BadiDateError::DayInvalid {
                month: BadiMonth::Qawl,
                day: 20,
                days_in_month: 19,
            })
        ));
        assert!(matches!(
            read("5 Qawl 1200", "%-d %B %Y"),
            Err(BadiDateError::DateNotSupported)
        ));
        assert!(matches!(
            read("5 25 183", "%d %m %Y"),
            Err(BadiDateError::MonthInvalid(25))
        ));
    }

    // Every day of 183 BE, written with names in every form, reads back.
    #[test]
    fn every_day_reads_back() {
        let format = DateFormat::parse("%A (%=A) %-d %B (%=B) %Y, %:Y %:V %:K, %j").unwrap();
        for language in [langid!("en"), langid!("ar"), langid!("ja")] {
            for day in date(183, BadiMonth::Baha, 1)
                .iter_days()
                .take_while(|day| day.year() == 183)
            {
                let text = day.format_localized(&format, &language).to_string();
                assert_eq!(
                    BadiDate::parse_from_str_localized(&text, &format, &language).unwrap(),
                    day,
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn date_times() {
        let format = DateTimeFormat::DAY_MONTH_YEAR_TIME;
        assert_eq!(
            crate::BadiDateTime::parse_from_str("5 Qawl 183 14:05", &format).unwrap(),
            qawl_5().and_time(Time::from_hms_opt(14, 5, 0).unwrap())
        );
        let format = DateTimeFormat::parse("%-d %B %Y, %l:%M:%S%.f %p").unwrap();
        assert_eq!(
            crate::BadiDateTime::parse_from_str("5 Qawl 183,  2:05:09.026 PM", &format).unwrap(),
            qawl_5().and_time(Time::from_hms_milli_opt(14, 5, 9, 26).unwrap())
        );
        // No clock time in the text.
        let format = DateTimeFormat::parse("%-d %B %Y").unwrap();
        assert!(matches!(
            crate::BadiDateTime::parse_from_str("5 Qawl 183", &format),
            Err(BadiDateError::TextIncomplete)
        ));
        // A 24-hour and a 12-hour clock that disagree.
        let format = DateTimeFormat::parse("%-d %B %Y %H %I %M %p").unwrap();
        assert!(matches!(
            crate::BadiDateTime::parse_from_str("5 Qawl 183 14 03 05 PM", &format),
            Err(BadiDateError::TextConflicting)
        ));
        // A clock time that doesn't fit.
        let format = DateTimeFormat::DAY_MONTH_YEAR_TIME;
        assert!(matches!(
            crate::BadiDateTime::parse_from_str("5 Qawl 183 x4:05", &format),
            Err(BadiDateError::TextNotMatching(11))
        ));
        // Names in a chosen language.
        assert_eq!(
            crate::BadiDateTime::parse_from_str_localized(
                "5 قول 183 14:05",
                &format,
                &langid!("ar")
            )
            .unwrap(),
            qawl_5().and_time(Time::from_hms_opt(14, 5, 0).unwrap())
        );
    }

    /// Reads "5 Qawl 183 " and `time` with "%-d %B %Y " and `format`.
    fn read_time(format: &str, time: &str) -> Result<Time, BadiDateError> {
        let format = DateTimeFormat::parse(&format!("%-d %B %Y {format}")).unwrap();
        crate::BadiDateTime::parse_from_str(&format!("5 Qawl 183 {time}"), &format)
            .map(|date_time| date_time.time())
    }

    // The outcomes are chrono 0.4.46's for the same formats and texts: a
    // 12-hour clock needs am or pm, minutes are never guessed, and a
    // fraction needs its seconds.
    #[test]
    fn a_clock_time_with_a_part_missing_is_incomplete() {
        for (format, time) in [
            ("%I:%M", "07:30"),
            ("%H", "14"),
            ("%I %p", "07 PM"),
            ("%H %S", "14 09"),
            ("%H:%M %f", "14:05 5"),
            ("%H:%M%.f", "14:05.5"),
            ("%M", "30"),
        ] {
            let read = read_time(format, time);
            assert!(
                matches!(read, Err(BadiDateError::TextIncomplete)),
                "{format} {time}: {read:?}"
            );
        }
    }

    #[test]
    fn am_and_pm_are_checked_against_the_hour() {
        let at = |hour, minute| Time::new(hour, minute, 0, 0).unwrap();
        assert_eq!(read_time("%H:%M %p", "14:05 PM").unwrap(), at(14, 5));
        assert_eq!(read_time("%I:%M %p", "12:30 AM").unwrap(), at(0, 30));
        assert_eq!(read_time("%I:%M %p", "12:30 PM").unwrap(), at(12, 30));
        assert_eq!(read_time("%H %I:%M", "14 02:05").unwrap(), at(14, 5));
        for (format, time) in [("%H:%M %p", "14:05 AM"), ("%H:%M %p", "00:05 PM")] {
            let read = read_time(format, time);
            assert!(
                matches!(read, Err(BadiDateError::TextConflicting)),
                "{format} {time}: {read:?}"
            );
        }
    }

    // `%.f` prints nothing on a whole second, so it reads nothing there too.
    #[test]
    fn a_fraction_is_optional_and_cut_at_nanoseconds() {
        let at = |nanosecond| Time::new(14, 5, 9, nanosecond).unwrap();
        for format in ["%T%.f", "%T%.3f", "%T%.6f", "%T%.9f"] {
            assert_eq!(read_time(format, "14:05:09").unwrap(), at(0), "{format}");
        }
        assert_eq!(read_time("%T%.f", "14:05:09.5").unwrap(), at(500_000_000));
        assert_eq!(
            read_time("%T%.f", "14:05:09.1234567891").unwrap(),
            at(123_456_789)
        );
        for (format, time) in [("%T%.3f", "14:05:09.5"), ("%T%.f", "14:05:09.")] {
            let read = read_time(format, time);
            assert!(
                matches!(read, Err(BadiDateError::TextNotMatching(19))),
                "{format} {time}: {read:?}"
            );
        }
    }

    // A number no clock shows doesn't fit the text, at the number's place.
    #[test]
    fn clock_numbers_out_of_range_do_not_match() {
        for (format, time, position) in [
            ("%T", "24:00:00", 11),
            ("%T", "23:60:00", 14),
            ("%T", "23:59:61", 17),
            ("%I:%M %p", "13:30 PM", 11),
            ("%I:%M %p", "00:30 PM", 11),
        ] {
            let read = read_time(format, time);
            assert!(
                matches!(read, Err(BadiDateError::TextNotMatching(at)) if at == position),
                "{format} {time}: {read:?}"
            );
        }
    }

    // Each pair is the same once normalized. Latin: accents, the underline
    // and apostrophes dropped, capitals ignored. Arabic: Lucene's
    // ArabicNormalizer and PersianNormalizer
    // (lucene/analysis/common/src/java/org/apache/lucene/analysis/ar/ and
    // fa/, https://github.com/apache/lucene).
    #[test]
    fn same_once_normalized() {
        use super::fold;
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
