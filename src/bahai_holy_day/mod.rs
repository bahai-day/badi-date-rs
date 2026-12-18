use chrono::NaiveDate;
use icu_locale_core::LanguageIdentifier;
use serde::{Deserialize, Serialize};

use crate::{
    BadiDateError, NaiveBadiDate,
    badi_date::util::month_and_day_from_doy,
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

    /// English name of the holy day, as on
    /// <https://www.bahai.org/action/devotional-life/calendar>
    pub fn english(&self) -> &'static str {
        match self {
            BahaiHolyDay::NawRuz => "Naw-Rúz",
            BahaiHolyDay::Ridvan1st => "First Day of Riḍván",
            BahaiHolyDay::Ridvan9th => "Ninth Day of Riḍván",
            BahaiHolyDay::Ridvan12th => "Twelfth Day of Riḍván",
            BahaiHolyDay::DeclarationOfTheBab => "Declaration of the Báb",
            BahaiHolyDay::AscensionOfBahaullah => "Ascension of Bahá’u’lláh",
            BahaiHolyDay::MartyrdomOfTheBab => "Martyrdom of the Báb",
            BahaiHolyDay::BirthOfTheBab => "Birth of the Báb",
            BahaiHolyDay::BirthOfBahaullah => "Birth of Bahá’u’lláh",
            BahaiHolyDay::DayOfTheCovenant => "Day of the Covenant",
            BahaiHolyDay::AscensionOfAbdulBaha => "Ascension of ‘Abdu’l-Bahá",
        }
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

    /// Name of the holy day in a language, by its language tag
    /// (`langid!("en")`). Only English so far; every language falls back to
    /// it.
    pub fn name(&self, _language: &LanguageIdentifier) -> &'static str {
        self.english()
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

    /// The Gregorian day on which the holy day ends in the Badí‘ `year`; it
    /// begins at sunset the evening before ("Conversions" in
    /// `docs/design.md`). [`BadiDateError::DateNotSupported`] outside the
    /// supported years.
    pub fn gregorian_date(&self, year: u16) -> Result<NaiveDate, BadiDateError> {
        let (month, day) = month_and_day_from_doy(year, self.day_of_year(year)?)?;
        Ok(NaiveDate::from(NaiveBadiDate::new(year, month, day)?))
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
