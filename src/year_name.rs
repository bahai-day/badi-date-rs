//! The named years of a Váḥid. Order, names and meanings from A. Bolhuis,
//! "The First Kull-i-S͟hay’ of the Bahá’í Era",
//! <https://bahai-library.com/bolhuis_kull_shay>, and Wikipedia, "Bahá’í
//! calendar", "Years in a Váḥid",
//! <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>.

use serde::{Deserialize, Serialize};
use strum::{FromRepr, VariantArray};

use crate::{BadiDateError, Named};

// The names, one list per language, in order. Spelled as in Shoghi
// Effendi's transliteration (‘ for ‘ayn, ’ for hamza). Wikipedia writes
// Vahháb in Arabic presentation forms and Badí‘ with a Persian yeh; here
// they are in plain Arabic letters, as the month names are.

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
    "أ", "ب", "أب", "د", "باب", "و", "أبد", "جاد", "بهاء", "حب", "بهاج", "جواب", "احد", "وهاب",
    "وداد", "بديع", "بهي", "ابهى", "واحد",
];

/// One of the 19 named years of a Váḥid, written in order, numbered 1–19.
/// Saved by name, such as `"Javab"`.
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
/// [`BadiDateError::YearInVahidInvalid`].
impl TryFrom<u8> for YearName {
    type Error = BadiDateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::from_repr(number).ok_or(BadiDateError::YearInVahidInvalid(number))
    }
}

impl YearName {
    /// The 19 years in order.
    pub const ALL: &'static [YearName] = <Self as VariantArray>::VARIANTS;

    /// The year's number in the Váḥid, 1–19.
    pub const fn number(&self) -> u8 {
        *self as u8
    }
}

/// Names in Váḥid order, Alif first.
impl Named for YearName {
    const ALL: &'static [Self] = <Self as VariantArray>::VARIANTS;
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;
    const ENGLISH: &'static [&'static str] = &ENGLISH;
    const ARABIC: &'static [&'static str] = &ARABIC;

    fn index(self) -> usize {
        usize::from(self.number() - 1)
    }
}
