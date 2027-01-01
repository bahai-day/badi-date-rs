//! The named years of a Váḥid. Order, names and meanings from *The Bahá’í
//! World*, volume 17, p. 389 (`docs/sources/README.md`): "The names of the
//! years in each cycle are as follows". The Arabic script is the crate's own
//! spelling of those names: the same words as in badiDate
//! (<https://github.com/janrg/badiDate>, `src/locale/ar.ts`, retrieved
//! 2026-12-27), with Alif, Bá’, Dál and Váv written as the letters they
//! name, as the source translates them "A", "B", "D" and "V".

use icu_locale_core::subtags::{Language, language};

use crate::{
    Error, Named,
    names::{Names, private::Sealed, with_number},
};

// The names in order. Spelled as in Shoghi
// Effendi's transliteration (‘ for ‘ayn, ’ for hamza). badiDate writes
// Vahháb in Arabic presentation forms, Badí‘ with a Persian yeh, and Aḥad and
// Abhá without their hamza; here they are in plain Arabic letters, with the
// hamza, as the month names are.

const TRANSLITERATION: [&str; 19] = [
    "Alif", "Bá’", "Ab", "Dál", "Báb", "Váv", "Abad", "Jád", "Bahá", "Ḥubb", "Bahháj", "Javáb",
    "Aḥad", "Vahháb", "Vidád", "Badí‘", "Bahí", "Abhá", "Váḥid",
];

const ENGLISH: [&str; 19] = [
    "A",
    "B",
    "Father",
    "D",
    "Gate",
    "V",
    "Eternity",
    "Generosity",
    "Splendour",
    "Love",
    "Delightful",
    "Answer",
    "Single",
    "Bountiful",
    "Affection",
    "Beginning",
    "Luminous",
    "Most Luminous",
    "Unity",
];

const ARABIC: [&str; 19] = [
    "أ", "ب", "أب", "د", "باب", "و", "أبد", "جاد", "بهاء", "حب", "بهاج", "جواب", "أحد", "وهاب",
    "وداد", "بديع", "بهي", "أبهى", "واحد",
];

// The names by language, a row each, English first. Adding a language is
// adding a row, with its source; the languages accepted and their sources
// are in `TRANSLATIONS.md`.
const LANGUAGES: [(Language, Names); 2] = [
    (
        language!("en"),
        Names {
            name: &TRANSLITERATION,
            meaning: &ENGLISH,
        },
    ),
    // The meaning in Arabic is the Arabic word itself, as in badiDate.
    (
        language!("ar"),
        Names {
            name: &ARABIC,
            meaning: &ARABIC,
        },
    ),
];

/// One of the 19 named years in a Váḥid, ordered and numbered `1..=19`
/// from [`Alif`](Self::Alif) to [`Vahid`](Self::Vahid).
///
/// Serialized by variant name (such as `"Javab"`). Use the [`Named`] trait for
/// localized names and meanings.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[repr(u8)]
pub enum YearName {
    /// Alif (A)
    Alif = 1,
    /// Bá’ (B)
    Ba,
    /// Ab (Father)
    Ab,
    /// Dál (D)
    Dal,
    /// Báb (Gate)
    Bab,
    /// Váv (V)
    Vav,
    /// Abad (Eternity)
    Abad,
    /// Jád (Generosity)
    Jad,
    /// Bahá (Splendour)
    Baha,
    /// Ḥubb (Love)
    Hubb,
    /// Bahháj (Delightful)
    Bahhaj,
    /// Javáb (Answer)
    Javab,
    /// Aḥad (Single)
    Ahad,
    /// Vahháb (Bountiful)
    Vahhab,
    /// Vidád (Affection)
    Vidad,
    /// Badí‘ (Beginning)
    Badi,
    /// Bahí (Luminous)
    Bahi,
    /// Abhá (Most Luminous)
    Abha,
    /// Váḥid (Unity)
    Vahid,
}

/// The year with this number, 1–19. Otherwise
/// [`Error::YearInVahidInvalid`].
impl TryFrom<u8> for YearName {
    type Error = Error;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        with_number(Self::ALL, number, Self::number).ok_or(Error::YearInVahidInvalid(number))
    }
}

impl YearName {
    /// The 19 years in order.
    pub const ALL: &'static [YearName] = &[
        Self::Alif,
        Self::Ba,
        Self::Ab,
        Self::Dal,
        Self::Bab,
        Self::Vav,
        Self::Abad,
        Self::Jad,
        Self::Baha,
        Self::Hubb,
        Self::Bahhaj,
        Self::Javab,
        Self::Ahad,
        Self::Vahhab,
        Self::Vidad,
        Self::Badi,
        Self::Bahi,
        Self::Abha,
        Self::Vahid,
    ];

    /// The year's number in the Váḥid, 1–19.
    pub const fn number(&self) -> u8 {
        *self as u8
    }
}

/// Names in Váḥid order, Alif first.
impl Named for YearName {}

impl Sealed for YearName {
    const ALL: &'static [Self] = YearName::ALL;
    const LANGUAGES: &'static [(Language, Names)] = &LANGUAGES;
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;

    fn index(self) -> usize {
        usize::from(self.number() - 1)
    }
}
