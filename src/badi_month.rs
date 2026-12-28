use icu_locale_core::subtags::{Language, language};

use crate::{
    BadiDateError, Named,
    badi_year::{LAST_YEAR_SUPPORTED, ayyamiha_days_in, check_year},
    names::{Names, private::Sealed, with_number},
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

/// One of the 19 Badí‘ months or [`AyyamIHa`](Self::AyyamIHa) (the
/// intercalary days between Mulk and ‘Alá’).
///
/// Variants are ordered in calendar order (`Baha` first, `AyyamIHa` between
/// `Mulk` and `Ala`, `Ala` last). Months are numbered `1..=19`, and
/// `AyyamIHa` is numbered `0`. Serialized by variant name (such as `"Jalal"`).
///
/// Use the [`Named`] trait to get each month's transliteration, localized
/// name, or English meaning.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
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
impl Named for BadiMonth {}

impl Sealed for BadiMonth {
    const ALL: &'static [Self] = BadiMonth::ALL;
    const LANGUAGES: &'static [(Language, Names)] = &LANGUAGES;
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;

    fn index(self) -> usize {
        usize::from(self.number())
    }
}

/// The month with this number: 1–19, or 0 for Ayyám-i-Há. Otherwise
/// [`BadiDateError::MonthInvalid`].
impl TryFrom<u8> for BadiMonth {
    type Error = BadiDateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        with_number(Self::ALL, number, Self::number).ok_or(BadiDateError::MonthInvalid(number))
    }
}

impl BadiMonth {
    /// All 20 periods of the Badí‘ year in calendar order.
    pub const ALL: &'static [BadiMonth] = &[
        Self::Baha,
        Self::Jalal,
        Self::Jamal,
        Self::Azamat,
        Self::Nur,
        Self::Rahmat,
        Self::Kalimat,
        Self::Kamal,
        Self::Asma,
        Self::Izzat,
        Self::Mashiyyat,
        Self::Ilm,
        Self::Qudrat,
        Self::Qawl,
        Self::Masail,
        Self::Sharaf,
        Self::Sultan,
        Self::Mulk,
        Self::AyyamIHa,
        Self::Ala,
    ];

    /// Returns the month number (`1..=19`), or `0` for [`Self::AyyamIHa`].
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

    /// Returns the next period in the year, or `None` after [`Self::Ala`].
    pub fn next(&self) -> Option<Self> {
        Self::ALL.get(self.position() + 1).copied()
    }

    /// Returns the previous period in the year, or `None` before [`Self::Baha`].
    pub fn previous(&self) -> Option<Self> {
        Self::ALL.get(self.position().checked_sub(1)?).copied()
    }

    /// Returns the number of days in this month for `year`: `19` for regular
    /// months, or `4` or `5` for [`Self::AyyamIHa`].
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if `year` is outside 1–1155 BE.
    pub fn number_of_days(&self, year: u16) -> Result<u16, BadiDateError> {
        check_year(year, LAST_YEAR_SUPPORTED)?;
        Ok(self.days_in(year))
    }

    /// [`Self::number_of_days`] for a year already known to be supported.
    pub(crate) const fn days_in(self, year: u16) -> u16 {
        match self {
            BadiMonth::AyyamIHa => ayyamiha_days_in(year),
            _ => 19,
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
    //! Named months. Order and numbers from
    //! <https://www.bahai.org/action/devotional-life/calendar>: "1.1 Bahá" to
    //! "18.1 Mulk", then "Ayyám-i-Há" with no number, then "19.1 ‘Alá’".

    use crate::{BadiDateError, BadiMonth, Named};
    use std::assert_matches;

    // Every month, not only Ayyám-i-Há, has days only in a supported year.
    #[test]
    fn number_of_days_checks_the_year() {
        for &month in BadiMonth::ALL {
            for year in [0, 1156, u16::MAX] {
                assert_matches!(
                    month.number_of_days(year),
                    Err(BadiDateError::DateNotSupported),
                    "{month:?} {year}"
                );
            }
            assert_matches!(month.number_of_days(1), Ok(_), "{month:?}");
            assert_matches!(month.number_of_days(1155), Ok(_), "{month:?}");
        }
    }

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
        assert_eq!(BadiMonth::try_from(5).unwrap(), BadiMonth::Nur);
        assert_eq!(BadiMonth::try_from(19).unwrap(), BadiMonth::Ala);
        assert_eq!(BadiMonth::try_from(0).unwrap(), BadiMonth::AyyamIHa);
        assert_matches!(
            BadiMonth::try_from(20),
            Err(BadiDateError::MonthInvalid(20))
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn saved_by_name() {
        assert_eq!(
            serde_json::to_string(&BadiMonth::Jalal).unwrap(),
            "\"Jalal\""
        );
        let json = serde_json::to_string(&BadiMonth::AyyamIHa).unwrap();
        assert_eq!(json, "\"AyyamIHa\"");
        assert_eq!(
            serde_json::from_str::<BadiMonth>(&json).unwrap(),
            BadiMonth::AyyamIHa
        );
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

    // Stepping through the year ends at either end of it, without wrapping.
    #[test]
    fn next_and_previous() {
        assert_eq!(BadiMonth::Baha.next(), Some(BadiMonth::Jalal));
        assert_eq!(BadiMonth::Mulk.next(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::AyyamIHa.next(), Some(BadiMonth::Ala));
        assert_eq!(BadiMonth::Ala.next(), None);
        assert_eq!(BadiMonth::Ala.previous(), Some(BadiMonth::AyyamIHa));
        assert_eq!(BadiMonth::AyyamIHa.previous(), Some(BadiMonth::Mulk));
        assert_eq!(BadiMonth::Baha.previous(), None);
    }
}
