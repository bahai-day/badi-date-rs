use rust_i18n::t;
use serde::{Deserialize, Serialize};

use crate::BadiDateError;

use super::util::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
/// Represents one of the 19 Bahá’í months or Ayyám-i-Há
pub enum BadiMonth {
    /// One of the 19 Badi/Bahá’í months (parameter is 1-based month number)
    Month(u8),
    /// The intercalary days of Ayyám-i-Há
    AyyamIHa,
}

impl Ord for BadiMonth {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self {
            BadiMonth::Month(sm) => match other {
                BadiMonth::Month(om) => sm.cmp(om),
                BadiMonth::AyyamIHa => {
                    if *sm == 19 {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Less
                    }
                }
            },
            BadiMonth::AyyamIHa => match other {
                BadiMonth::Month(om) => {
                    if *om == 19 {
                        std::cmp::Ordering::Less
                    } else {
                        std::cmp::Ordering::Greater
                    }
                }
                BadiMonth::AyyamIHa => std::cmp::Ordering::Equal,
            },
        }
    }
}

impl PartialOrd for BadiMonth {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl BadiMonth {
    /// First month of the year (Bahá)
    pub fn first() -> Self {
        BadiMonth::Month(1)
    }

    /// Last month of the year (ʻAláʼ)
    pub fn last() -> Self {
        BadiMonth::Month(19)
    }

    /// Next month of the year (None if `self` is ʻAláʼ)
    pub fn next(&self) -> Option<Self> {
        match *self {
            BadiMonth::Month(month) => match month.cmp(&18) {
                std::cmp::Ordering::Less => Some(BadiMonth::Month(month + 1)),
                std::cmp::Ordering::Equal => Some(BadiMonth::AyyamIHa),
                std::cmp::Ordering::Greater => None,
            },
            BadiMonth::AyyamIHa => Some(BadiMonth::Month(19)),
        }
    }

    /// Previous month of the year (None if `self` is Bahá)
    pub fn previous(&self) -> Option<Self> {
        match *self {
            BadiMonth::Month(month) => {
                if month == 1 {
                    None
                } else if month == 19 {
                    Some(BadiMonth::AyyamIHa)
                } else if month < 19 {
                    Some(BadiMonth::Month(month - 1))
                } else {
                    None
                }
            }
            BadiMonth::AyyamIHa => Some(BadiMonth::Month(18)),
        }
    }

    /// Return `self` if month is valid, otherwise [`BadiDateError::MonthInvalid`]
    pub fn validate(&self) -> Result<Self, BadiDateError> {
        if match *self {
            BadiMonth::Month(month) => (1..=19).contains(&month),
            BadiMonth::AyyamIHa => true,
        } {
            return Ok(*self);
        }
        Err(BadiDateError::MonthInvalid(*self))
    }

    /// Max number of days in the month (year required to compute Ayyám-i-Há days)
    pub fn number_of_days(&self, year: u8) -> u16 {
        match *self {
            BadiMonth::Month(_) => 19,
            BadiMonth::AyyamIHa => get_number_of_ayyamiha_days(year),
        }
    }

    /// Arabic name of the month in the Arabic charater set
    pub fn arabic(&self) -> String {
        self.name("ar")
    }

    /// English name of the month (as opposed to transliteration)
    pub fn english(&self) -> String {
        self.name("en")
    }

    /// Shortcut for 'Transliteration (English name)' of the month
    pub fn translit_english(&self) -> String {
        format!("{} ({})", self.transliteration(), self.english())
    }

    /// English transliteration of Arabic name of the month
    pub fn transliteration(&self) -> String {
        self.name("tl")
    }

    /// Additional meanings in authorized English translations of Baháʼí scripture
    /// <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>
    pub fn additional_meanings(&self) -> String {
        self.name("extra")
    }

    /// Get name of the month in a locale (see /locales/app.yaml):
    /// en: English
    /// ar: Arabic
    /// tl: English transliteration
    /// extra: Additional meanings (English)
    pub fn name(&self, locale: &str) -> String {
        match self {
            BadiMonth::Month(month) => {
                let month_key = format!("month.{month}");
                t!(&month_key, locale = locale).to_string()
            }
            BadiMonth::AyyamIHa => t!("ayyamiha", locale = locale).to_string(),
        }
    }

    /// Get a (debug) description of the month
    pub fn description(&self) -> String {
        match self {
            BadiMonth::Month(_) => format!("the month of {}", self.name("tl")),
            BadiMonth::AyyamIHa => self.name("tl"),
        }
    }

    pub const BAHA: BadiMonth = BadiMonth::Month(1);
    pub const JALAL: BadiMonth = BadiMonth::Month(2);
    pub const JAMAL: BadiMonth = BadiMonth::Month(3);
    pub const AZAMAT: BadiMonth = BadiMonth::Month(4);
    pub const NUR: BadiMonth = BadiMonth::Month(5);
    pub const RAHMAT: BadiMonth = BadiMonth::Month(6);
    pub const KALIMAT: BadiMonth = BadiMonth::Month(7);
    pub const KAMAL: BadiMonth = BadiMonth::Month(8);
    pub const ASMA: BadiMonth = BadiMonth::Month(9);
    pub const IZZAT: BadiMonth = BadiMonth::Month(10);
    pub const MASHIYYAT: BadiMonth = BadiMonth::Month(11);
    pub const ILM: BadiMonth = BadiMonth::Month(12);
    pub const QUDRAT: BadiMonth = BadiMonth::Month(13);
    pub const QAWL: BadiMonth = BadiMonth::Month(14);
    pub const MASAIL: BadiMonth = BadiMonth::Month(15);
    pub const SHARAF: BadiMonth = BadiMonth::Month(16);
    pub const SULTAN: BadiMonth = BadiMonth::Month(17);
    pub const MULK: BadiMonth = BadiMonth::Month(18);
    pub const ALA: BadiMonth = BadiMonth::Month(19);
    pub const SPLENDOUR: BadiMonth = BadiMonth::BAHA;
    pub const GLORY: BadiMonth = BadiMonth::JALAL;
    pub const BEAUTY: BadiMonth = BadiMonth::JAMAL;
    pub const GRANDEUR: BadiMonth = BadiMonth::AZAMAT;
    pub const LIGHT: BadiMonth = BadiMonth::NUR;
    pub const MERCY: BadiMonth = BadiMonth::RAHMAT;
    pub const WORDS: BadiMonth = BadiMonth::KALIMAT;
    pub const PERFECTION: BadiMonth = BadiMonth::KAMAL;
    pub const NAMES: BadiMonth = BadiMonth::ASMA;
    pub const MIGHT: BadiMonth = BadiMonth::IZZAT;
    pub const WILL: BadiMonth = BadiMonth::MASHIYYAT;
    pub const KNOWLEDGE: BadiMonth = BadiMonth::ILM;
    pub const POWER: BadiMonth = BadiMonth::QUDRAT;
    pub const SPEECH: BadiMonth = BadiMonth::QAWL;
    pub const QUESTIONS: BadiMonth = BadiMonth::MASAIL;
    pub const HONOUR: BadiMonth = BadiMonth::SHARAF;
    pub const SOVEREIGNTY: BadiMonth = BadiMonth::SULTAN;
    pub const DOMINION: BadiMonth = BadiMonth::MULK;
    pub const LOFTINESS: BadiMonth = BadiMonth::ALA;
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn names() {
        assert_eq!(
            HashSet::<&str>::from_iter(vec!["ar", "en", "tl", "extra"]),
            HashSet::<&str>::from_iter(rust_i18n::available_locales!())
        );
        assert_eq!("Bahá", BadiMonth::first().transliteration());
        assert_eq!("كلمات", BadiMonth::Month(7).arabic());
        assert_eq!("Words", BadiMonth::Month(7).english());
        assert_eq!("Ayyám-i-Há", BadiMonth::AyyamIHa.transliteration());
    }
}
