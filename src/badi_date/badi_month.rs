use icu_locale_core::LanguageIdentifier;
use serde::{Deserialize, Serialize};
use strum::{FromRepr, VariantArray};

use crate::{
    BadiDateError,
    badi_date::names::{listed, meaning_in, name_in},
    badi_year::ayyamiha_days,
};

// The names, one list per language, by month number: Ayyám-i-Há (0), then
// Bahá (1) to ‘Alá’ (19).

const TRANSLITERATION: [&str; 20] = [
    "Ayyám-i-Há",
    "Bahá",
    "Jalál",
    "Jamál",
    "‘Aẓamat",
    "Núr",
    "Raḥmat",
    "Kalimát",
    "Kamál",
    "Asmá’",
    "‘Izzat",
    "Mas͟híyyat",
    "‘Ilm",
    "Qudrat",
    "Qawl",
    "Masá’il",
    "S͟haraf",
    "Sulṭán",
    "Mulk",
    "‘Alá’",
];

const ENGLISH: [&str; 20] = [
    "The Days of Há",
    "Splendour",
    "Glory",
    "Beauty",
    "Grandeur",
    "Light",
    "Mercy",
    "Words",
    "Perfection",
    "Names",
    "Might",
    "Will",
    "Knowledge",
    "Power",
    "Speech",
    "Questions",
    "Honour",
    "Sovereignty",
    "Dominion",
    "Loftiness",
];

const ARABIC: [&str; 20] = [
    "ايام الهاء",
    "بهاء",
    "جلال",
    "جمال",
    "عظمة",
    "نور",
    "رحمة",
    "كلمات",
    "كمال",
    "اسماء",
    "عزة",
    "مشية",
    "علم",
    "قدرة",
    "قول",
    "مسائل",
    "شرف",
    "سلطان",
    "ملك",
    "علاء",
];

const ADDITIONAL_MEANINGS: [&str; 20] = [
    "intercalary days",
    "glory, light, excellence",
    "majesty",
    "charm",
    "glory, majesty, dominion, greatness",
    "radiance, brightness, splendour, effulgence, illumination",
    "blessing, grace, favour, loving kindness, providence, compassion",
    "utterance, the word of God",
    "excellence, fullness, consummation, maturity",
    "titles, attributes, designations",
    "glory, power, exaltation, honour, majesty, grandeur, strength, sovereignty, magnificence",
    "purpose, the primal will, the will of God",
    "wisdom, divine knowledge, revelation",
    "might, authority, dominion, celestial might, omnipotence, transcendent power, indomitable strength, all-pervading power, ascendancy, divine power",
    "words, testimony",
    "principles, truths, matters, mysteries, subtleties, obscurities, intricacies, problems",
    "excellence, glory",
    "king, lord, majesty, sovereign, monarch, authority, potency, the power of sovereignty, the all-possessing, the most potent of rulers",
    "sovereignty, kingdom, realm, universe",
    "glory",
];

/// One of the 19 Bahá’í months or Ayyám-i-Há, written in year order, like
/// chrono's `Month`. Numbered 1–19 as on bahai.org; Ayyám-i-Há, which has no
/// number there, is 0. Saved by name, such as `"Jalal"`.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, FromRepr, Hash, PartialEq, Serialize, VariantArray,
)]
#[repr(u8)]
pub enum BadiMonth {
    /// Bahá (Splendour)
    Baha = 1,
    /// Jalál (Glory)
    Jalal,
    /// Jamál (Beauty)
    Jamal,
    /// ‘Aẓamat (Grandeur)
    Azamat,
    /// Núr (Light)
    Nur,
    /// Raḥmat (Mercy)
    Rahmat,
    /// Kalimát (Words)
    Kalimat,
    /// Kamál (Perfection)
    Kamal,
    /// Asmá’ (Names)
    Asma,
    /// ‘Izzat (Might)
    Izzat,
    /// Mas͟híyyat (Will)
    Mashiyyat,
    /// ‘Ilm (Knowledge)
    Ilm,
    /// Qudrat (Power)
    Qudrat,
    /// Qawl (Speech)
    Qawl,
    /// Masá’il (Questions)
    Masail,
    /// S͟haraf (Honour)
    Sharaf,
    /// Sulṭán (Sovereignty)
    Sultan,
    /// Mulk (Dominion)
    Mulk,
    /// Ayyám-i-Há, the intercalary days
    AyyamIHa = 0,
    /// ‘Alá’ (Loftiness), the month of the Fast
    Ala = 19,
}

/// Year order: Ayyám-i-Há after Mulk and before ‘Alá’.
impl Ord for BadiMonth {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.position().cmp(&other.position())
    }
}

impl PartialOrd for BadiMonth {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// The month with this number: 1–19, or 0 for Ayyám-i-Há. Otherwise
/// [`BadiDateError::MonthInvalid`].
impl TryFrom<u8> for BadiMonth {
    type Error = BadiDateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::from_repr(number).ok_or(BadiDateError::MonthInvalid(number))
    }
}

impl BadiMonth {
    /// The 20 periods of the year in year order.
    pub const ALL: &'static [BadiMonth] = <Self as VariantArray>::VARIANTS;

    /// The month's number: 1–19, or 0 for Ayyám-i-Há.
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// Where the month falls in the year, 0–19: its index in [`Self::ALL`].
    fn position(self) -> usize {
        match self {
            BadiMonth::AyyamIHa => 18,
            BadiMonth::Ala => 19,
            month => usize::from(month.number()) - 1,
        }
    }

    /// First month of the year (Bahá)
    pub fn first() -> Self {
        BadiMonth::Baha
    }

    /// Last month of the year (‘Alá’)
    pub fn last() -> Self {
        BadiMonth::Ala
    }

    /// Next month of the year (None if `self` is ‘Alá’)
    pub fn next(&self) -> Option<Self> {
        Self::ALL.get(self.position() + 1).copied()
    }

    /// Previous month of the year (None if `self` is Bahá)
    pub fn previous(&self) -> Option<Self> {
        let position = self.position().checked_sub(1)?;
        Self::ALL.get(position).copied()
    }

    /// Max number of days in the month (year required to compute Ayyám-i-Há days).
    /// [`BadiDateError::DateNotSupported`] for Ayyám-i-Há outside the supported years.
    pub fn number_of_days(&self, year: u16) -> Result<u16, BadiDateError> {
        match *self {
            BadiMonth::AyyamIHa => ayyamiha_days(year),
            _ => Ok(19),
        }
    }

    /// The month's entry in a list of names
    fn in_list(&self, list: &[&'static str; 20]) -> &'static str {
        listed(list, usize::from(self.number()))
    }

    /// Arabic name of the month in the Arabic charater set
    pub fn arabic(&self) -> &'static str {
        self.in_list(&ARABIC)
    }

    /// English name of the month (as opposed to transliteration)
    pub fn english(&self) -> &'static str {
        self.in_list(&ENGLISH)
    }

    /// Shortcut for 'Transliteration (English name)' of the month
    pub fn translit_english(&self) -> String {
        format!("{} ({})", self.transliteration(), self.english())
    }

    /// English transliteration of Arabic name of the month
    pub fn transliteration(&self) -> &'static str {
        self.in_list(&TRANSLITERATION)
    }

    /// Additional meanings in authorized English translations of Bahá’í scripture
    /// <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>
    pub fn additional_meanings(&self) -> &'static str {
        self.in_list(&ADDITIONAL_MEANINGS)
    }

    /// Name of the month as a language writes it, by its language tag
    /// (`langid!("en")`): in English the transliteration ("Qawl"), in Arabic
    /// the Arabic word; in a language the crate doesn't have, the
    /// transliteration. Only the language counts, not the region.
    pub fn name(&self, language: &LanguageIdentifier) -> &'static str {
        name_in(language, self.transliteration(), self.arabic())
    }

    /// Meaning of the month's name in a language: in English "Speech" for
    /// Qawl, in Arabic the Arabic word; in a language the crate doesn't
    /// have, the transliteration.
    pub fn meaning(&self, language: &LanguageIdentifier) -> &'static str {
        meaning_in(
            language,
            self.transliteration(),
            self.english(),
            self.arabic(),
        )
    }

    /// Get a (debug) description of the month
    pub fn description(&self) -> String {
        match self {
            BadiMonth::AyyamIHa => self.transliteration().to_string(),
            _ => format!("the month of {}", self.transliteration()),
        }
    }

    /// The Bahá’í month of Bahá (Splendour)
    pub const SPLENDOUR: BadiMonth = BadiMonth::Baha;
    /// The Bahá’í month of Jalál (Glory)
    pub const GLORY: BadiMonth = BadiMonth::Jalal;
    /// The Bahá’í month of Jamál (Beauty)
    pub const BEAUTY: BadiMonth = BadiMonth::Jamal;
    /// The Bahá’í month of ‘Aẓamat (Grandeur)
    pub const GRANDEUR: BadiMonth = BadiMonth::Azamat;
    /// The Bahá’í month of Núr (Light)
    pub const LIGHT: BadiMonth = BadiMonth::Nur;
    /// The Bahá’í month of Raḥmat (Mercy)
    pub const MERCY: BadiMonth = BadiMonth::Rahmat;
    /// The Bahá’í month of Kalimát (Words)
    pub const WORDS: BadiMonth = BadiMonth::Kalimat;
    /// The Bahá’í month of Kamál (Perfection)
    pub const PERFECTION: BadiMonth = BadiMonth::Kamal;
    /// The Bahá’í month of Asmá’ (Names)
    pub const NAMES: BadiMonth = BadiMonth::Asma;
    /// The Bahá’í month of ‘Izzat (Might)
    pub const MIGHT: BadiMonth = BadiMonth::Izzat;
    /// The Bahá’í month of Mas͟híyyat (Will)
    pub const WILL: BadiMonth = BadiMonth::Mashiyyat;
    /// The Bahá’í month of ‘Ilm (Knowledge)
    pub const KNOWLEDGE: BadiMonth = BadiMonth::Ilm;
    /// The Bahá’í month of Qudrat (Power)
    pub const POWER: BadiMonth = BadiMonth::Qudrat;
    /// The Bahá’í month of Qawl (Speech)
    pub const SPEECH: BadiMonth = BadiMonth::Qawl;
    /// The Bahá’í month of Masá’il (Questions)
    pub const QUESTIONS: BadiMonth = BadiMonth::Masail;
    /// The Bahá’í month of S͟haraf (Honour)
    pub const HONOUR: BadiMonth = BadiMonth::Sharaf;
    /// The Bahá’í month of Sulṭán (Sovereignty)
    pub const SOVEREIGNTY: BadiMonth = BadiMonth::Sultan;
    /// The Bahá’í month of Mulk (Dominion)
    pub const DOMINION: BadiMonth = BadiMonth::Mulk;
    /// The Bahá’í month of ‘Alá’ (Loftiness)
    pub const LOFTINESS: BadiMonth = BadiMonth::Ala;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!("Bahá", BadiMonth::first().transliteration());
        assert_eq!("كلمات", BadiMonth::Kalimat.arabic());
        assert_eq!("Words", BadiMonth::Kalimat.english());
        assert_eq!("Ayyám-i-Há", BadiMonth::AyyamIHa.transliteration());
    }
}
