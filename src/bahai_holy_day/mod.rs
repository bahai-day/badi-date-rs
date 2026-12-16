mod holy_day_providing;
pub use holy_day_providing::*;
use serde::{Deserialize, Serialize};

use rust_i18n::t;

use crate::{
    BadiDateError,
    badi_year::{FIRST_YEAR_COMPUTED, birth_of_bab},
};

/// List of the 11 Bahá’í Holy Days (9 on which work is to be suspended)
/// See <https://www.bahai.org/action/devotional-life/calendar>
// Taken from: https://github.com/Soroosh/badi_date/blob/main/lib/bahai_holyday.dart
#[derive(Debug, Copy, Clone, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum BahaiHolyDay {
    /// Naw-Rúz
    NawRuz,

    /// 1st day of Riḍván
    Ridvan1st,

    /// 9th day of Riḍván
    Ridvan9th,

    /// 12th day of Riḍván
    Ridvan12th,

    /// Declaration of the Báb
    DeclarationOfTheBab,

    /// Ascension of Bahá’u’lláh
    AscensionOfBahaullah,

    /// Martyrdom of the Báb
    MartyrdomOfTheBab,

    /// Birth of the Báb
    BirthOfTheBab,

    /// Birth of Bahá’u’lláh
    BirthOfBahaullah,

    /// Day of the Covenant (work not suspended)
    DayOfTheCovenant,

    /// Ascension of ‘Abdu’l-Bahá (work not suspended)
    AscensionOfAbdulBaha,
}

impl BahaiHolyDay {
    /// All Holy Days, in the order they fall in the year.
    pub(crate) const ALL: [BahaiHolyDay; 11] = [
        BahaiHolyDay::NawRuz,
        BahaiHolyDay::Ridvan1st,
        BahaiHolyDay::Ridvan9th,
        BahaiHolyDay::Ridvan12th,
        BahaiHolyDay::DeclarationOfTheBab,
        BahaiHolyDay::AscensionOfBahaullah,
        BahaiHolyDay::MartyrdomOfTheBab,
        BahaiHolyDay::BirthOfTheBab,
        BahaiHolyDay::BirthOfBahaullah,
        BahaiHolyDay::DayOfTheCovenant,
        BahaiHolyDay::AscensionOfAbdulBaha,
    ];

    /// Day of the year of the Holy Day, fixed except for the Twin Holy
    /// Birthdays from 172 BE.
    /// https://github.com/Soroosh/badi_date/blob/main/lib/bahai_holyday.dart
    const fn fixed_day_of_year(&self) -> u16 {
        match self {
            BahaiHolyDay::NawRuz => 1,
            BahaiHolyDay::Ridvan1st => 32,
            BahaiHolyDay::Ridvan9th => 40,
            BahaiHolyDay::Ridvan12th => 43,
            BahaiHolyDay::DeclarationOfTheBab => 65,
            BahaiHolyDay::AscensionOfBahaullah => 70,
            BahaiHolyDay::MartyrdomOfTheBab => 112,
            BahaiHolyDay::BirthOfTheBab => 214,
            BahaiHolyDay::BirthOfBahaullah => 237,
            BahaiHolyDay::DayOfTheCovenant => 251,
            BahaiHolyDay::AscensionOfAbdulBaha => 253,
        }
    }

    /// English name of the holy day
    pub fn english(&self) -> String {
        self.name("en")
    }

    /// Whether this is one of the Twin Holy Birthdays in a year before
    /// 172 BE, when they kept their Gregorian anniversaries (20 October and
    /// 12 November) instead of following the moon.
    pub fn is_fallback_day(&self, year: u16) -> bool {
        matches!(
            self,
            BahaiHolyDay::BirthOfTheBab | BahaiHolyDay::BirthOfBahaullah
        ) && year < FIRST_YEAR_COMPUTED
    }

    /// Name of the holy day in the given `locale`
    /// TODO: Currently only "en" is available
    pub fn name(&self, locale: &str) -> String {
        match self {
            BahaiHolyDay::NawRuz => t!("naw_ruz", locale = locale),
            BahaiHolyDay::Ridvan1st => t!("ridvan_1st", locale = locale),
            BahaiHolyDay::Ridvan9th => t!("ridvan_9th", locale = locale),
            BahaiHolyDay::Ridvan12th => t!("ridvan_12th", locale = locale),
            BahaiHolyDay::DeclarationOfTheBab => t!("declaration_of_the_bab", locale = locale),
            BahaiHolyDay::AscensionOfBahaullah => t!("ascension_of_bahaullah", locale = locale),
            BahaiHolyDay::MartyrdomOfTheBab => t!("martyrdom_of_the_bab", locale = locale),
            BahaiHolyDay::BirthOfTheBab => t!("birth_of_the_bab", locale = locale),
            BahaiHolyDay::BirthOfBahaullah => t!("birth_of_bahaullah", locale = locale),
            BahaiHolyDay::DayOfTheCovenant => t!("day_of_the_covenant", locale = locale),
            BahaiHolyDay::AscensionOfAbdulBaha => t!("ascension_of_abdul_baha", locale = locale),
        }
        .to_string()
    }

    /// Get the 1-based Badi day of the Badi year on which the holy day occurs in the given Badi `year`.
    /// [`BadiDateError::DateNotSupported`] for the Twin Holy Birthdays outside the supported years.
    pub fn day_of_year(&self, year: u16) -> Result<u16, BadiDateError> {
        match self {
            BahaiHolyDay::BirthOfTheBab if !self.is_fallback_day(year) => birth_of_bab(year),
            BahaiHolyDay::BirthOfBahaullah if !self.is_fallback_day(year) => {
                Ok(birth_of_bab(year)? + 1)
            }
            _ => Ok(self.fixed_day_of_year()),
        }
    }

    /// Whether work is to be suspended on this holy day
    pub fn work_suspended(&self) -> bool {
        ![
            BahaiHolyDay::DayOfTheCovenant,
            BahaiHolyDay::AscensionOfAbdulBaha,
        ]
        .contains(self)
    }

    /// The day of the year of each Holy Day in `year`, in order.
    pub(crate) fn map_holy_days(year: u16) -> Result<Vec<(u16, BahaiHolyDay)>, BadiDateError> {
        Self::ALL
            .iter()
            .map(|holy_day| Ok((holy_day.day_of_year(year)?, *holy_day)))
            .collect()
    }
}
