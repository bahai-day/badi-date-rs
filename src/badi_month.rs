use serde::{Deserialize, Serialize};
use strum::{FromRepr, VariantArray};

use crate::{BadiDateError, Named, badi_year::ayyamiha_days};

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

/// Names by month number: Ayyám-i-Há (0), then Bahá (1) to ‘Alá’ (19).
impl Named for BadiMonth {
    const ALL: &'static [Self] = <Self as VariantArray>::VARIANTS;
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;
    const ENGLISH: &'static [&'static str] = &ENGLISH;
    const ARABIC: &'static [&'static str] = &ARABIC;

    fn index(self) -> usize {
        usize::from(self.number())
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

    /// Shortcut for 'Transliteration (English name)' of the month
    pub fn translit_english(&self) -> String {
        format!("{} ({})", self.transliteration(), self.english())
    }

    /// Additional meanings in authorized English translations of Bahá’í scripture
    /// <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>
    pub fn additional_meanings(&self) -> &'static str {
        ADDITIONAL_MEANINGS
            .get(usize::from(self.number()))
            .copied()
            .expect("every month must have an additional meaning")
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
    //! Named months, like chrono's `Month`. Order and numbers from
    //! <https://www.bahai.org/action/devotional-life/calendar>: "1.1 Bahá" to
    //! "18.1 Mulk", then "Ayyám-i-Há" with no number, then "19.1 ‘Alá’".

    use crate::{BadiDateError, BadiMonth, NaiveBadiDate, Named};

    // The 20 periods of the year in the order bahai.org lists them.
    #[test]
    fn all_in_year_order() {
        let names: Vec<&str> = BadiMonth::ALL
            .iter()
            .map(|month| month.transliteration())
            .collect();
        assert_eq!(
            names,
            [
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
                "Ayyám-i-Há",
                "‘Alá’",
            ]
        );
    }

    // bahai.org numbers the months 1–19; Ayyám-i-Há has no number and is 0.
    #[test]
    fn numbers() {
        assert_eq!(BadiMonth::Baha.number(), 1);
        assert_eq!(BadiMonth::Jalal.number(), 2);
        assert_eq!(BadiMonth::Mulk.number(), 18);
        assert_eq!(BadiMonth::AyyamIHa.number(), 0);
        assert_eq!(BadiMonth::Ala.number(), 19);
    }

    // A month from a number, as from user input; 20 is not a month.
    #[test]
    fn from_a_number() {
        assert_eq!(BadiMonth::try_from(5), Ok(BadiMonth::Nur));
        assert_eq!(BadiMonth::try_from(19), Ok(BadiMonth::Ala));
        assert_eq!(BadiMonth::try_from(0), Ok(BadiMonth::AyyamIHa));
        assert_eq!(
            BadiMonth::try_from(20),
            Err(BadiDateError::MonthInvalid(20))
        );
    }

    // Saved by name, like chrono's "January".
    #[test]
    fn saved_by_name() {
        assert_eq!(
            serde_json::to_string(&BadiMonth::Jalal).unwrap(),
            "\"Jalal\""
        );
        let date = NaiveBadiDate::new(183, BadiMonth::AyyamIHa, 2).unwrap();
        let json = serde_json::to_string(&date).unwrap();
        assert_eq!(json, r#"{"year":183,"month":"AyyamIHa","day":2}"#);
        assert_eq!(serde_json::from_str::<NaiveBadiDate>(&json).unwrap(), date);
    }

    // Sorting follows the year: Ayyám-i-Há after Mulk and before ‘Alá’.
    #[test]
    fn sorted_in_year_order() {
        assert!(BadiMonth::Mulk < BadiMonth::AyyamIHa);
        assert!(BadiMonth::AyyamIHa < BadiMonth::Ala);
        assert!(BadiMonth::Baha < BadiMonth::Jalal);
        let mut shuffled = vec![
            BadiMonth::Ala,
            BadiMonth::AyyamIHa,
            BadiMonth::Baha,
            BadiMonth::Mulk,
        ];
        shuffled.sort();
        assert_eq!(
            shuffled,
            [
                BadiMonth::Baha,
                BadiMonth::Mulk,
                BadiMonth::AyyamIHa,
                BadiMonth::Ala
            ]
        );
    }

    // Stepping through the year.
    #[test]
    fn next_and_previous() {
        assert_eq!(BadiMonth::Mulk.next(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::AyyamIHa.next(), Some(BadiMonth::Ala));
        assert_eq!(BadiMonth::Ala.next(), None);
        assert_eq!(BadiMonth::Ala.previous(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::Baha.previous(), None);
        assert_eq!(BadiMonth::first(), BadiMonth::Baha);
        assert_eq!(BadiMonth::last(), BadiMonth::Ala);
    }

    // The name with its English, as bahai.org lists the months: "Bahá
    // (Splendour)" … "‘Alá’ (Loftiness)"; and Ayyám-i-Há's meaning, the
    // intercalary days.
    #[test]
    fn names_with_their_english() {
        assert_eq!(BadiMonth::Baha.translit_english(), "Bahá (Splendour)");
        assert_eq!(BadiMonth::Ala.translit_english(), "‘Alá’ (Loftiness)");
        assert_eq!(
            BadiMonth::AyyamIHa.additional_meanings(),
            "intercalary days"
        );
        assert!(
            BadiMonth::ALL
                .iter()
                .all(|month| !month.additional_meanings().is_empty())
        );
    }
}
