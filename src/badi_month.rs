use serde::{Deserialize, Serialize};
use strum::{FromRepr, VariantArray};

use icu_locale_core::subtags::{Language, language};

use crate::{
    BadiDateError, Named,
    badi_year::ayyamiha_days,
    names::{Names, private::Sealed},
};

// The names by month number: Ayyám-i-Há (0), then Bahá (1) to ‘Alá’ (19).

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
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;

    fn index(self) -> usize {
        usize::from(self.number())
    }
}

impl Sealed for BadiMonth {
    const ALL: &'static [Self] = BadiMonth::ALL;
    const LANGUAGES: &'static [(Language, Names)] = &LANGUAGES;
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
    pub const fn number(&self) -> u8 {
        *self as u8
    }

    /// Where the month falls in the year, 0–19: its index in [`Self::ALL`].
    fn position(self) -> usize {
        match self {
            BadiMonth::AyyamIHa => 18,
            BadiMonth::Ala => 19,
            month => usize::from(month.number()) - 1,
        }
    }

    /// The next period of the year, like chrono's `Month::succ`; `None`
    /// after ‘Alá’, the last.
    pub fn succ(&self) -> Option<Self> {
        Self::ALL.get(self.position() + 1).copied()
    }

    /// The previous period of the year, like chrono's `Month::pred`;
    /// `None` before Bahá, the first.
    pub fn pred(&self) -> Option<Self> {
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

    /// The month in an error message: "the month of Bahá", or
    /// "Ayyám-i-Há".
    pub(crate) fn description(&self) -> String {
        match self {
            BadiMonth::AyyamIHa => self.transliteration().to_string(),
            _ => format!("the month of {}", self.transliteration()),
        }
    }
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

    // Stepping through the year, like chrono's `Month::succ` and `pred`,
    // but ending at either end of the year instead of wrapping.
    #[test]
    fn succ_and_pred() {
        assert_eq!(BadiMonth::Baha.succ(), Some(BadiMonth::Jalal));
        assert_eq!(BadiMonth::Mulk.succ(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::AyyamIHa.succ(), Some(BadiMonth::Ala));
        assert_eq!(BadiMonth::Ala.succ(), None);
        assert_eq!(BadiMonth::Ala.pred(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::AyyamIHa.pred(), Some(BadiMonth::Mulk));
        assert_eq!(BadiMonth::Baha.pred(), None);
    }
}
