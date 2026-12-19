//! Named weekdays, like chrono's `Weekday`. Names, order and Gregorian days
//! from Wikipedia, "Bahá’í calendar", "Weekdays",
//! <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>: "The
//! Baháʼí week starts on Saturday, and ends on Friday."

use chrono::Weekday;
use icu_locale_core::LanguageIdentifier;
use serde::{Deserialize, Serialize};
use strum::{FromRepr, VariantArray};

use crate::{
    BadiDateError,
    badi_date::names::{listed, meaning_in, name_in},
};

// The names, one list per language, in week order. Spelled as in Shoghi
// Effendi's transliteration (‘ for ‘ayn).

const TRANSLITERATION: [&str; 7] = [
    "Jalál",
    "Jamál",
    "Kamál",
    "Fiḍál",
    "‘Idál",
    "Istijlál",
    "Istiqlál",
];

const ENGLISH: [&str; 7] = [
    "Glory",
    "Beauty",
    "Perfection",
    "Grace",
    "Justice",
    "Majesty",
    "Independence",
];

const ARABIC: [&str; 7] = ["جلال", "جمال", "كمال", "فضال", "عدال", "استجلال", "استقلال"];

/// One of the seven Badí‘ weekdays, written in week order from Jalál
/// (Saturday) to Istiqlál (Friday), numbered 1–7. A date's weekday is that
/// of the Gregorian day it ends on. Saved by name, such as `"Jalal"`.
#[derive(
    Clone,
    Copy,
    Debug,
    Deserialize,
    Eq,
    FromRepr,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    VariantArray,
)]
#[repr(u8)]
pub enum BadiWeekday {
    /// Jalál (Glory), Saturday
    Jalal = 1,
    /// Jamál (Beauty), Sunday
    Jamal,
    /// Kamál (Perfection), Monday
    Kamal,
    /// Fiḍál (Grace), Tuesday
    Fidal,
    /// ‘Idál (Justice), Wednesday
    Idal,
    /// Istijlál (Majesty), Thursday
    Istijlal,
    /// Istiqlál (Independence), Friday
    Istiqlal,
}

/// The weekday with this number, 1–7. Otherwise
/// [`BadiDateError::WeekdayInvalid`].
impl TryFrom<u8> for BadiWeekday {
    type Error = BadiDateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::from_repr(number).ok_or(BadiDateError::WeekdayInvalid(number))
    }
}

/// The Badí‘ weekday of a Gregorian day: Saturday is Jalál.
impl From<Weekday> for BadiWeekday {
    fn from(weekday: Weekday) -> Self {
        // days_since is 0–6, so the number is 1–7 and the fallback is never
        // reached.
        let number = weekday.days_since(Weekday::Sat) as u8 + 1;
        Self::from_repr(number).unwrap_or(Self::Jalal)
    }
}

/// The Gregorian day of a Badí‘ weekday: Jalál is Saturday.
impl From<BadiWeekday> for Weekday {
    fn from(weekday: BadiWeekday) -> Self {
        (1..weekday.number()).fold(Weekday::Sat, |day, _| day.succ())
    }
}

impl BadiWeekday {
    /// The seven weekdays in week order.
    pub const ALL: &'static [BadiWeekday] = <Self as VariantArray>::VARIANTS;

    /// The weekday's number, 1–7.
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// The weekday's entry in a list of names
    fn in_list(&self, list: &[&'static str; 7]) -> &'static str {
        listed(list, usize::from(self.number() - 1))
    }

    /// Transliteration of the Arabic name, such as "Jalál"
    pub fn transliteration(&self) -> &'static str {
        self.in_list(&TRANSLITERATION)
    }

    /// English name (the meaning), such as "Glory"
    pub fn english(&self) -> &'static str {
        self.in_list(&ENGLISH)
    }

    /// Arabic name in Arabic script
    pub fn arabic(&self) -> &'static str {
        self.in_list(&ARABIC)
    }

    /// Name as a language writes it, by its language tag (`langid!("en")`):
    /// in English the transliteration ("Jalál"), in Arabic the Arabic word;
    /// in a language the crate doesn't have, the transliteration. Only the
    /// language counts, not the region.
    pub fn name(&self, language: &LanguageIdentifier) -> &'static str {
        name_in(language, self.transliteration(), self.arabic())
    }

    /// Meaning of the name in a language: in English "Glory" for Jalál, in
    /// Arabic the Arabic word; in a language the crate doesn't have, the
    /// transliteration.
    pub fn meaning(&self, language: &LanguageIdentifier) -> &'static str {
        meaning_in(
            language,
            self.transliteration(),
            self.english(),
            self.arabic(),
        )
    }
}
