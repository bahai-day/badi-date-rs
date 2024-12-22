mod holy_day_providing;
pub use holy_day_providing::*;
use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

use rust_i18n::t;

use crate::{HOLY_DAYS_FALLBACK, YEAR_SPECIFICS};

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
    /// English name of the holy day
    pub fn english(&self) -> String {
        self.name("en")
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

    /// Get the 1-based Badi day of the Badi year on which the holy day occurs in the given Badi `year`
    pub fn day_of_year(&self, year: u8) -> u16 {
        let day = *HOLY_DAYS_FALLBACK.get(self).unwrap();
        if [BahaiHolyDay::BirthOfTheBab, BahaiHolyDay::BirthOfBahaullah].contains(self) {
            return match YEAR_SPECIFICS.get(&year) {
                Some(specifics) => {
                    if self == &BahaiHolyDay::BirthOfTheBab {
                        specifics.birth_of_bab
                    } else {
                        specifics.birth_of_bab + 1
                    }
                }
                None => day,
            };
        }
        day
    }

    /// Whether work is to be suspended on this holy day
    pub fn work_suspended(&self) -> bool {
        ![
            BahaiHolyDay::DayOfTheCovenant,
            BahaiHolyDay::AscensionOfAbdulBaha,
        ]
        .contains(self)
    }

    pub(crate) fn holy_day_for_doy(year: u8, doy: u16) -> Option<BahaiHolyDay> {
        BahaiHolyDay::map_holy_days(year)
            .find(|(d, _)| *d == doy)
            .map(|(_, h)| h)
    }

    pub(crate) fn map_holy_days<'a>(year: u8) -> impl Iterator<Item = (u16, BahaiHolyDay)> + 'a {
        let specifics: Option<crate::YearSpecifics> = YEAR_SPECIFICS.get(&year).cloned();
        HOLY_DAYS_FALLBACK.iter().map(move |(k, v)| {
            let key = match &specifics {
                Some(specifics) => match k {
                    BahaiHolyDay::BirthOfTheBab => specifics.birth_of_bab,
                    BahaiHolyDay::BirthOfBahaullah => specifics.birth_of_bab + 1,
                    _ => *v,
                },
                None => *v,
            };
            (key, *k)
        })
    }

    pub(crate) fn holy_days_for_year(year: u8) -> BTreeMap<u16, BahaiHolyDay> {
        BahaiHolyDay::map_holy_days(year).collect()
    }
}
