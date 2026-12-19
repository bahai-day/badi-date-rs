//! Parsing a format string into pieces (`docs/format.md`). Each code is
//! `%`, then an optional padding sign (`-`, `0`, `_`), an optional name
//! form (`~`, `=`), an optional colon, an optional dot and digit (the
//! fractions of a second), and one letter. As in chrono, a padding sign is
//! allowed only on a single number.

use std::borrow::Cow;

use super::{DateItem, DateName, DateNumber, DateTimeItem, NameForm, Pad, TimeItem, TimeNumber};
use crate::BadiDateError;

/// The modifiers and letter of one code.
struct Code {
    pad: Option<Pad>,
    form: Option<NameForm>,
    colon: bool,
    /// `Some` after a dot: the digit, if any.
    dot: Option<Option<char>>,
    letter: Option<char>,
}

impl Code {
    /// Reads a code from the text after its `%`; returns it and its length.
    fn read(after: &str) -> (Self, usize) {
        let mut chars = after.char_indices().peekable();
        let mut next_if =
            |wanted: &dyn Fn(char) -> bool| chars.next_if(|&(_, c)| wanted(c)).map(|(_, c)| c);
        let pad = next_if(&|c| matches!(c, '-' | '0' | '_')).map(|c| match c {
            '-' => Pad::None,
            '0' => Pad::Zero,
            _ => Pad::Space,
        });
        let form = next_if(&|c| matches!(c, '~' | '=')).map(|c| match c {
            '~' => NameForm::Transliteration,
            _ => NameForm::Meaning,
        });
        let colon = next_if(&|c| c == ':').is_some();
        let dot = next_if(&|c| c == '.').map(|_| next_if(&|c| c.is_ascii_digit()));
        let letter = next_if(&|_| true);
        let length = chars.peek().map_or(after.len(), |&(index, _)| index);
        (
            Self {
                pad,
                form,
                colon,
                dot,
                letter,
            },
            length,
        )
    }
}

/// What a code stands for.
enum Meaning {
    Number(DateNumber, Pad),
    Name(DateName),
    Text(&'static str),
    /// A shortcut for several pieces
    Pieces(Vec<DateTimeItem>),
    Time(TimeItem),
}

fn number(number: DateNumber, pad: Pad) -> DateTimeItem {
    DateTimeItem::Date(DateItem::Number(number, pad))
}

fn text(text: &'static str) -> DateTimeItem {
    DateTimeItem::Date(DateItem::Text(Cow::Borrowed(text)))
}

/// What the code stands for, or `None` if formatting doesn't have it.
fn meaning(code: &Code) -> Option<Meaning> {
    use DateNumber::*;
    let Code {
        pad,
        form,
        colon,
        dot,
        letter,
    } = *code;
    let letter = letter?;
    let plain = pad.is_none() && form.is_none() && !colon && dot.is_none();
    // A number: a padding sign is allowed.
    let numeric = form.is_none() && dot.is_none();
    let date_number = |kind, default| Some(Meaning::Number(kind, pad.unwrap_or(default)));
    let time_number = |kind, default| {
        Some(Meaning::Time(TimeItem::Number(
            kind,
            pad.unwrap_or(default),
        )))
    };
    match (letter, colon) {
        ('Y', false) if numeric => date_number(Year, Pad::None),
        ('m', false) if numeric => date_number(Month, Pad::Zero),
        ('d', false) if numeric => date_number(Day, Pad::Zero),
        ('e', false) if numeric => date_number(Day, Pad::Space),
        ('j', false) if numeric => date_number(DayOfYear, Pad::Zero),
        ('u', false) if numeric => date_number(Weekday, Pad::Zero),
        ('K', true) if numeric => date_number(KullIShay, Pad::None),
        ('V', true) if numeric => date_number(Vahid, Pad::Zero),
        ('y', true) if numeric => date_number(YearInVahid, Pad::Zero),
        ('B' | 'A' | 'Y', _) if pad.is_none() && dot.is_none() => {
            let name = match (letter, colon) {
                ('B', false) => DateName::Month,
                ('A', false) => DateName::Weekday,
                ('Y', true) => DateName::YearInVahid,
                _ => return None,
            };
            Some(Meaning::Name(name))
        }
        ('F', false) if plain => Some(Meaning::Pieces(vec![
            number(Year, Pad::Zero),
            text("-"),
            number(Month, Pad::Zero),
            text("-"),
            number(Day, Pad::Zero),
        ])),
        ('%', false) if plain => Some(Meaning::Text("%")),
        ('n', false) if plain => Some(Meaning::Text("\n")),
        ('t', false) if plain => Some(Meaning::Text("\t")),
        // Time codes, as in chrono.
        ('H', false) if numeric => time_number(TimeNumber::Hour, Pad::Zero),
        ('k', false) if numeric => time_number(TimeNumber::Hour, Pad::Space),
        ('I', false) if numeric => time_number(TimeNumber::Hour12, Pad::Zero),
        ('l', false) if numeric => time_number(TimeNumber::Hour12, Pad::Space),
        ('M', false) if numeric => time_number(TimeNumber::Minute, Pad::Zero),
        ('S', false) if numeric => time_number(TimeNumber::Second, Pad::Zero),
        ('f', false) if numeric => time_number(TimeNumber::Nanosecond, Pad::Zero),
        ('P', false) if plain => Some(Meaning::Time(TimeItem::LowerAmPm)),
        ('p', false) if plain => Some(Meaning::Time(TimeItem::UpperAmPm)),
        ('f', false) if pad.is_none() && form.is_none() => match dot? {
            None => Some(Meaning::Time(TimeItem::Fraction)),
            Some('3') => Some(Meaning::Time(TimeItem::Fraction3)),
            Some('6') => Some(Meaning::Time(TimeItem::Fraction6)),
            Some('9') => Some(Meaning::Time(TimeItem::Fraction9)),
            Some(_) => None,
        },
        ('R', false) if plain => Some(Meaning::Pieces(vec![
            DateTimeItem::Time(TimeItem::Number(TimeNumber::Hour, Pad::Zero)),
            text(":"),
            DateTimeItem::Time(TimeItem::Number(TimeNumber::Minute, Pad::Zero)),
        ])),
        ('T', false) if plain => Some(Meaning::Pieces(vec![
            DateTimeItem::Time(TimeItem::Number(TimeNumber::Hour, Pad::Zero)),
            text(":"),
            DateTimeItem::Time(TimeItem::Number(TimeNumber::Minute, Pad::Zero)),
            text(":"),
            DateTimeItem::Time(TimeItem::Number(TimeNumber::Second, Pad::Zero)),
        ])),
        _ => None,
    }
}

/// Adds a piece, joining text to the text before it.
fn push(items: &mut Vec<DateTimeItem>, item: DateTimeItem) {
    if let (
        Some(DateTimeItem::Date(DateItem::Text(before))),
        DateTimeItem::Date(DateItem::Text(after)),
    ) = (items.last_mut(), &item)
    {
        before.to_mut().push_str(after);
    } else {
        items.push(item);
    }
}

fn push_text(items: &mut Vec<DateTimeItem>, text: &str) {
    if !text.is_empty() {
        push(
            items,
            DateTimeItem::Date(DateItem::Text(Cow::Owned(text.to_string()))),
        );
    }
}

/// The pieces of a format string. With `times` false, a time code is
/// [`BadiDateError::FormatTimeCodeInDate`].
pub(super) fn parse(format: &str, times: bool) -> Result<Vec<DateTimeItem>, BadiDateError> {
    let mut items = Vec::new();
    let mut rest = format;
    while let Some(start) = rest.find('%') {
        push_text(&mut items, &rest[..start]);
        let after = &rest[start + 1..];
        let (code, length) = Code::read(after);
        let written = &rest[start..start + 1 + length];
        let invalid = || BadiDateError::FormatCodeInvalid(written.to_string());
        match meaning(&code).ok_or_else(invalid)? {
            Meaning::Number(kind, pad) => push(&mut items, number(kind, pad)),
            Meaning::Name(name) => push(
                &mut items,
                DateTimeItem::Date(DateItem::Name(
                    name,
                    code.form.unwrap_or(NameForm::Language),
                )),
            ),
            Meaning::Text(text) => push_text(&mut items, text),
            Meaning::Pieces(pieces) => {
                if !times
                    && pieces
                        .iter()
                        .any(|piece| matches!(piece, DateTimeItem::Time(_)))
                {
                    return Err(BadiDateError::FormatTimeCodeInDate(written.to_string()));
                }
                pieces.into_iter().for_each(|piece| push(&mut items, piece));
            }
            Meaning::Time(piece) => {
                if !times {
                    return Err(BadiDateError::FormatTimeCodeInDate(written.to_string()));
                }
                push(&mut items, DateTimeItem::Time(piece));
            }
        }
        rest = &after[length..];
    }
    push_text(&mut items, rest);
    Ok(items)
}
