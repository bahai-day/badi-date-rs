//! Parsing a format string into pieces (`docs/format.md`). Each code is
//! `%`, then an optional padding sign (`-`, `0`, `_`), an optional name
//! form (`~`, `=`), colons, an optional dot and digit (the fractions of a
//! second), and one letter. As in chrono, a padding sign is allowed only on
//! a single number.

use std::borrow::Cow;

use super::{
    DateFormat, DateItem, DateName, DateNumber, MomentItem, NameForm, Pad, TimeItem, TimeNumber,
    ZoneItem,
};
use crate::BadiDateError;

/// Which format a string is parsed for: what it can hold.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum FormatKind {
    /// Date pieces
    Date,
    /// Date and time pieces
    DateTime,
    /// Date, time and time zone pieces
    Moment,
}

/// The modifiers and letter of one code.
struct Code {
    pad: Option<Pad>,
    form: Option<NameForm>,
    colons: usize,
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
        let mut colons = 0;
        while next_if(&|c| c == ':').is_some() {
            colons += 1;
        }
        let dot = next_if(&|c| c == '.').map(|_| next_if(&|c| c.is_ascii_digit()));
        let letter = next_if(&|_| true);
        let length = chars.peek().map_or(after.len(), |&(index, _)| index);
        (
            Self {
                pad,
                form,
                colons,
                dot,
                letter,
            },
            length,
        )
    }
}

fn date(item: DateItem) -> MomentItem {
    MomentItem::Date(item)
}

fn number(number: DateNumber, pad: Pad) -> MomentItem {
    date(DateItem::Number(number, pad))
}

fn text(text: &'static str) -> MomentItem {
    date(DateItem::Text(Cow::Borrowed(text)))
}

fn time(number: TimeNumber) -> MomentItem {
    MomentItem::Time(TimeItem::Number(number, Pad::Zero))
}

/// The pieces a code stands for, or `None` if formatting doesn't have it.
fn pieces(code: &Code) -> Option<Vec<MomentItem>> {
    use DateNumber::*;
    let Code {
        pad,
        form,
        colons,
        dot,
        letter,
    } = *code;
    let letter = letter?;
    let plain = pad.is_none() && form.is_none() && colons == 0 && dot.is_none();
    // A number: a padding sign is allowed.
    let numeric = form.is_none() && dot.is_none();
    let date_number = |kind, default| Some(vec![number(kind, pad.unwrap_or(default))]);
    let time_number = |kind, default| {
        Some(vec![MomentItem::Time(TimeItem::Number(
            kind,
            pad.unwrap_or(default),
        ))])
    };
    let one = |item| Some(vec![item]);
    match (letter, colons) {
        ('Y', 0) if numeric => date_number(Year, Pad::None),
        ('m', 0) if numeric => date_number(Month, Pad::Zero),
        ('d', 0) if numeric => date_number(Day, Pad::Zero),
        ('e', 0) if numeric => date_number(Day, Pad::Space),
        ('j', 0) if numeric => date_number(DayOfYear, Pad::Zero),
        ('u', 0) if numeric => date_number(Weekday, Pad::Zero),
        ('K', 1) if numeric => date_number(KullIShay, Pad::None),
        ('V', 1) if numeric => date_number(Vahid, Pad::Zero),
        ('y', 1) if numeric => date_number(YearInVahid, Pad::Zero),
        ('B' | 'A' | 'Y', _) if pad.is_none() && dot.is_none() => {
            let name = match (letter, colons) {
                ('B', 0) => DateName::Month,
                ('A', 0) => DateName::Weekday,
                ('Y', 1) => DateName::YearInVahid,
                _ => return None,
            };
            one(date(DateItem::Name(name, form.unwrap_or(NameForm::Name))))
        }
        ('F', 0) if plain => Some(
            DateFormat::YEAR_MONTH_DAY
                .items()
                .iter()
                .cloned()
                .map(date)
                .collect(),
        ),
        ('%', 0) if plain => one(text("%")),
        ('n', 0) if plain => one(text("\n")),
        ('t', 0) if plain => one(text("\t")),
        // Time codes, as in chrono.
        ('H', 0) if numeric => time_number(TimeNumber::Hour, Pad::Zero),
        ('k', 0) if numeric => time_number(TimeNumber::Hour, Pad::Space),
        ('I', 0) if numeric => time_number(TimeNumber::Hour12, Pad::Zero),
        ('l', 0) if numeric => time_number(TimeNumber::Hour12, Pad::Space),
        ('M', 0) if numeric => time_number(TimeNumber::Minute, Pad::Zero),
        ('S', 0) if numeric => time_number(TimeNumber::Second, Pad::Zero),
        ('f', 0) if numeric => time_number(TimeNumber::Nanosecond, Pad::Zero),
        ('P', 0) if plain => one(MomentItem::Time(TimeItem::LowerAmPm)),
        ('p', 0) if plain => one(MomentItem::Time(TimeItem::UpperAmPm)),
        ('f', 0) if pad.is_none() && form.is_none() => one(MomentItem::Time(match dot? {
            None => TimeItem::Fraction,
            Some('3') => TimeItem::Fraction3,
            Some('6') => TimeItem::Fraction6,
            Some('9') => TimeItem::Fraction9,
            Some(_) => return None,
        })),
        ('R', 0) if plain => Some(vec![
            time(TimeNumber::Hour),
            text(":"),
            time(TimeNumber::Minute),
        ]),
        ('T', 0) if plain => Some(vec![
            time(TimeNumber::Hour),
            text(":"),
            time(TimeNumber::Minute),
            text(":"),
            time(TimeNumber::Second),
        ]),
        // Time zone codes, as in chrono.
        ('Z' | 'z', _) if pad.is_none() && form.is_none() && dot.is_none() => {
            one(MomentItem::Zone(match (letter, colons) {
                ('Z', 0) => ZoneItem::Name,
                ('z', 0) => ZoneItem::Offset,
                ('z', 1) => ZoneItem::OffsetColon,
                ('z', 2) => ZoneItem::OffsetDoubleColon,
                ('z', 3) => ZoneItem::OffsetTripleColon,
                _ => return None,
            }))
        }
        _ => None,
    }
}

/// Adds a piece, joining text to the text before it.
fn push(items: &mut Vec<MomentItem>, item: MomentItem) {
    if let (
        Some(MomentItem::Date(DateItem::Text(before))),
        MomentItem::Date(DateItem::Text(after)),
    ) = (items.last_mut(), &item)
    {
        before.to_mut().push_str(after);
    } else {
        items.push(item);
    }
}

/// The pieces of a format string for a format of this `kind`. A time code
/// where no time is held is [`BadiDateError::FormatTimeCodeInDate`]; a time
/// zone code where none is held,
/// [`BadiDateError::FormatZoneCodeWithoutZone`].
pub(super) fn parse(format: &str, kind: FormatKind) -> Result<Vec<MomentItem>, BadiDateError> {
    let mut items = Vec::new();
    let mut rest = format;
    let push_text = |items: &mut Vec<MomentItem>, text: &str| {
        if !text.is_empty() {
            push(items, date(DateItem::Text(Cow::Owned(text.to_string()))));
        }
    };
    while let Some(start) = rest.find('%') {
        push_text(&mut items, &rest[..start]);
        let after = &rest[start + 1..];
        let (code, length) = Code::read(after);
        let written = || rest[start..start + 1 + length].to_string();
        let pieces = pieces(&code).ok_or_else(|| BadiDateError::FormatCodeInvalid(written()))?;
        for piece in pieces {
            match piece {
                MomentItem::Time(_) if kind == FormatKind::Date => {
                    return Err(BadiDateError::FormatTimeCodeInDate(written()));
                }
                MomentItem::Zone(_) if kind != FormatKind::Moment => {
                    return Err(BadiDateError::FormatZoneCodeWithoutZone(written()));
                }
                piece => push(&mut items, piece),
            }
        }
        rest = &after[length..];
    }
    push_text(&mut items, rest);
    Ok(items)
}
