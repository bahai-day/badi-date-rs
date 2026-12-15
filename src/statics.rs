use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, NaiveTime, TimeZone};
use chrono_tz::{Asia::Tehran, Tz};
use lazy_static::lazy_static;

use crate::BahaiHolyDay;

pub(crate) const YEAR_ONE_IN_GREGORIAN: i32 = 1844;
pub(crate) const YEAR_ZERO_IN_GREGORIAN: i32 = YEAR_ONE_IN_GREGORIAN - 1;
pub(crate) const LAST_YEAR_SUPPORTED: u8 = 221;
pub(crate) const LAST_GREGORIAN_YEAR_SUPPORTED: i32 =
    YEAR_ONE_IN_GREGORIAN + LAST_YEAR_SUPPORTED as i32;
pub(crate) const AYYAMIHA_DAY_1: u16 = 343;
pub(crate) const AYYAMIHA_DAY_0: u16 = AYYAMIHA_DAY_1 - 1;

/// The specific details for a given Badi year.
#[derive(Debug, Clone)]
pub(crate) struct YearSpecifics {
    /// Determines whether Ayyám-i-Há has 4 or 5 days.
    pub(crate) leapday: bool,

    /// Determines whether Naw-Rúz is on March 21st or 20th.
    pub(crate) naw_ruz_on_march_21: bool,

    /// The day of the year of the celebration of the Birth of The Báb.
    pub(crate) birth_of_bab: u16,
}

impl YearSpecifics {
    /// birth_of_bab, leap_day, naw_ruz_on_march_21
    fn new(birth_of_bab: u16, leapday: bool, naw_ruz_on_march_21: bool) -> YearSpecifics {
        YearSpecifics {
            birth_of_bab,
            leapday,
            naw_ruz_on_march_21,
        }
    }
}

lazy_static! {
    /// Maps a Holy Day to its fallback value (if not altered in YEAR_SPECIFICS).
    /// https://github.com/Soroosh/badi_date/blob/main/lib/bahai_holyday.dart
    pub(crate) static ref HOLY_DAYS_FALLBACK: BTreeMap<BahaiHolyDay, u16> = {
        let mut map = BTreeMap::new();
        map.insert(BahaiHolyDay::NawRuz, 1);
        map.insert(BahaiHolyDay::Ridvan1st, 32);
        map.insert(BahaiHolyDay::Ridvan9th, 40);
        map.insert(BahaiHolyDay::Ridvan12th, 43);
        map.insert(BahaiHolyDay::DeclarationOfTheBab, 65);
        map.insert(BahaiHolyDay::AscensionOfBahaullah, 70);
        map.insert(BahaiHolyDay::MartyrdomOfTheBab, 112);
        map.insert(BahaiHolyDay::BirthOfTheBab, 214);
        map.insert(BahaiHolyDay::BirthOfBahaullah, 237);
        map.insert(BahaiHolyDay::DayOfTheCovenant, 251);
        map.insert(BahaiHolyDay::AscensionOfAbdulBaha, 253);
        map
    };
    pub(crate) static ref START_OF_DAY_FALLBACK: NaiveTime =
        NaiveTime::from_hms_opt(18, 0, 0).unwrap();

    /// Maps a Badi year to its specific details.
    /// Official dates for 172–221 BE; source and check in `docs/README.md`,
    /// tested by `tests/official_dates.rs`.
    pub(crate) static ref YEAR_SPECIFICS: HashMap<u8, YearSpecifics> = {
        let mut map = HashMap::new();
        map.insert(172, YearSpecifics::new(238, false, true));
        map.insert(173, YearSpecifics::new(227, false, false));
        map.insert(174, YearSpecifics::new(216, true, false));
        map.insert(175, YearSpecifics::new(234, false, true));
        map.insert(176, YearSpecifics::new(223, false, true));
        map.insert(177, YearSpecifics::new(213, false, false));
        map.insert(178, YearSpecifics::new(232, true, false));
        map.insert(179, YearSpecifics::new(220, false, true));
        map.insert(180, YearSpecifics::new(210, false, true));
        map.insert(181, YearSpecifics::new(228, false, false));
        map.insert(182, YearSpecifics::new(217, true, false));
        map.insert(183, YearSpecifics::new(235, false, true));
        map.insert(184, YearSpecifics::new(224, false, true));
        map.insert(185, YearSpecifics::new(214, false, false));
        map.insert(186, YearSpecifics::new(233, false, false));
        map.insert(187, YearSpecifics::new(223, true, false));
        map.insert(188, YearSpecifics::new(211, false, true));
        map.insert(189, YearSpecifics::new(230, false, false));
        map.insert(190, YearSpecifics::new(219, false, false));
        map.insert(191, YearSpecifics::new(238, true, false));
        map.insert(192, YearSpecifics::new(226, false, true));
        map.insert(193, YearSpecifics::new(215, false, false));
        map.insert(194, YearSpecifics::new(234, false, false));
        map.insert(195, YearSpecifics::new(224, true, false));
        map.insert(196, YearSpecifics::new(213, false, true));
        map.insert(197, YearSpecifics::new(232, false, false));
        map.insert(198, YearSpecifics::new(221, false, false));
        map.insert(199, YearSpecifics::new(210, true, false));
        map.insert(200, YearSpecifics::new(228, false, true));
        map.insert(201, YearSpecifics::new(217, false, false));
        map.insert(202, YearSpecifics::new(236, false, false));
        map.insert(203, YearSpecifics::new(225, true, false));
        map.insert(204, YearSpecifics::new(214, false, true));
        map.insert(205, YearSpecifics::new(233, false, false));
        map.insert(206, YearSpecifics::new(223, false, false));
        map.insert(207, YearSpecifics::new(212, true, false));
        map.insert(208, YearSpecifics::new(230, false, true));
        map.insert(209, YearSpecifics::new(219, false, false));
        map.insert(210, YearSpecifics::new(237, false, false));
        map.insert(211, YearSpecifics::new(227, true, false));
        map.insert(212, YearSpecifics::new(215, false, true));
        map.insert(213, YearSpecifics::new(234, false, false));
        map.insert(214, YearSpecifics::new(224, false, false));
        map.insert(215, YearSpecifics::new(213, false, false));
        map.insert(216, YearSpecifics::new(232, true, false));
        map.insert(217, YearSpecifics::new(220, false, false));
        map.insert(218, YearSpecifics::new(209, false, false));
        map.insert(219, YearSpecifics::new(228, false, false));
        map.insert(220, YearSpecifics::new(218, true, false));
        map.insert(221, YearSpecifics::new(236, false, false));
        map
    };
    pub(crate) static ref FIRST_GREGORIAN_DATE_SUPPORTED: DateTime<Tz> = Tehran
        .with_ymd_and_hms(YEAR_ONE_IN_GREGORIAN, 3, 21, 0, 0, 0)
        .unwrap();
    pub(crate) static ref LAST_GREGORIAN_DATE_SUPPORTED: DateTime<Tz> = Tehran
        .with_ymd_and_hms(LAST_GREGORIAN_YEAR_SUPPORTED, 3, 19, 0, 0, 0)
        .unwrap();
}
