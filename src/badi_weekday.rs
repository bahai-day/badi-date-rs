//! Named weekdays, like chrono's `Weekday`. Names, order and Gregorian days
//! from Wikipedia, "Bahá’í calendar", "Weekdays",
//! <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>: "The
//! Baháʼí week starts on Saturday, and ends on Friday."

use jiff::civil::Weekday;
use serde::{Deserialize, Serialize};
use strum::VariantArray;

use icu_locale_core::subtags::{Language, language};

use crate::{
    BadiDateError, Named,
    names::{Names, private::Sealed},
};

// The names in week order. Spelled as in Shoghi Effendi's transliteration
// (‘ for ‘ayn).

const TRANSLITERATION: [&str; 7] = [
    "Jalál",
    "Jamál",
    "Kamál",
    "Fiḍál",
    "‘Idál",
    "Istijlál",
    "Istiqlál",
];

const ENGLISH: [&str; 7] = [
    "Glory",
    "Beauty",
    "Perfection",
    "Grace",
    "Justice",
    "Majesty",
    "Independence",
];

const ARABIC: [&str; 7] = ["جلال", "جمال", "كمال", "فضال", "عدال", "استجلال", "استقلال"];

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

/// One of the 7 Badí‘ weekdays, in week order from [`Jalal`](Self::Jalal)
/// (Saturday, `1`) to [`Istiqlal`](Self::Istiqlal) (Friday, `7`).
///
/// A Badí‘ date's weekday matches the Gregorian day it ends on. Serialized by
/// variant name (such as `"Jalal"`). Use the [`Named`] trait for localized
/// names and meanings.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, VariantArray,
)]
#[repr(u8)]
pub enum BadiWeekday {
    /// Jalál (Glory), Saturday
    Jalal = 1,
    /// Jamál (Beauty), Sunday
    Jamal,
    /// Kamál (Perfection), Monday
    Kamal,
    /// Fiḍál (Grace), Tuesday
    Fidal,
    /// ‘Idál (Justice), Wednesday
    Idal,
    /// Istijlál (Majesty), Thursday
    Istijlal,
    /// Istiqlál (Independence), Friday
    Istiqlal,
}

/// The weekday with this number, 1–7. Otherwise
/// [`BadiDateError::WeekdayInvalid`].
impl TryFrom<u8> for BadiWeekday {
    type Error = BadiDateError;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        Self::ALL
            .iter()
            .find(|weekday| weekday.number() == number)
            .copied()
            .ok_or(BadiDateError::WeekdayInvalid(number))
    }
}

/// The Badí‘ weekday of a Gregorian day: Saturday is Jalál.
impl From<Weekday> for BadiWeekday {
    fn from(weekday: Weekday) -> Self {
        // 0–6 days after Saturday, so always one of the seven.
        Self::ALL[weekday.since(Weekday::Saturday) as usize]
    }
}

/// The Gregorian day of a Badí‘ weekday: Jalál is Saturday.
impl From<BadiWeekday> for Weekday {
    fn from(weekday: BadiWeekday) -> Self {
        Weekday::from_sunday_zero_offset(((weekday.number() + 5) % 7) as i8)
            .expect("a Badí‘ weekday must map to a Gregorian weekday")
    }
}

#[cfg(feature = "chrono-compat")]
impl From<chrono::Weekday> for BadiWeekday {
    fn from(weekday: chrono::Weekday) -> Self {
        // 0–6 days after Saturday, so always one of the seven.
        Self::ALL[weekday.days_since(chrono::Weekday::Sat) as usize]
    }
}

#[cfg(feature = "chrono-compat")]
impl From<BadiWeekday> for chrono::Weekday {
    fn from(weekday: BadiWeekday) -> Self {
        (1..weekday.number()).fold(chrono::Weekday::Sat, |day, _| day.succ())
    }
}

impl BadiWeekday {
    /// The seven weekdays in week order.
    pub const ALL: &'static [BadiWeekday] = <Self as VariantArray>::VARIANTS;

    /// The weekday's number, 1–7.
    pub const fn number(&self) -> u8 {
        *self as u8
    }
}

/// Names in week order, Jalál first.
impl Named for BadiWeekday {}

impl Sealed for BadiWeekday {
    const ALL: &'static [Self] = BadiWeekday::ALL;
    const LANGUAGES: &'static [(Language, Names)] = &LANGUAGES;
    const TRANSLITERATION: &'static [&'static str] = &TRANSLITERATION;

    fn index(self) -> usize {
        usize::from(self.number() - 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::{DateTestExt as _, TimeTestExt as _};
    use jiff::{
        ToSpan,
        civil::{Date, Time, Weekday},
    };
    // The weekday ("Weekday and Váḥid" in `docs/design.md`). Names, order and
    // Gregorian days from Wikipedia, "Bahá’í calendar", "Weekdays",
    // <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>: "The
    // Baháʼí week starts on Saturday, and ends on Friday", Jalál Saturday …
    // Istiqlál Friday. A Badí‘ date's weekday is that of the Gregorian day it
    // ends on.

    use crate::{BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMonth, BadiWeekday};

    // Wikipedia's table: each Badí‘ weekday and its Gregorian day.
    const TABLE: [(BadiWeekday, Weekday); 7] = [
        (BadiWeekday::Jalal, Weekday::Saturday),
        (BadiWeekday::Jamal, Weekday::Sunday),
        (BadiWeekday::Kamal, Weekday::Monday),
        (BadiWeekday::Fidal, Weekday::Tuesday),
        (BadiWeekday::Idal, Weekday::Wednesday),
        (BadiWeekday::Istijlal, Weekday::Thursday),
        (BadiWeekday::Istiqlal, Weekday::Friday),
    ];

    fn from_table(weekday: Weekday) -> BadiWeekday {
        TABLE
            .iter()
            .find(|(_, gregorian)| *gregorian == weekday)
            .map(|(badi, _)| *badi)
            .unwrap()
    }

    fn date(year: u16, month: BadiMonth, day: u16) -> BadiDate {
        BadiDate::new(year, month, day).unwrap()
    }

    #[test]
    fn weekdays_in_order() {
        let table: Vec<BadiWeekday> = TABLE.iter().map(|(badi, _)| *badi).collect();
        assert_eq!(BadiWeekday::ALL, table);
    }

    #[test]
    fn numbers() {
        assert_eq!(BadiWeekday::Jalal.number(), 1);
        assert_eq!(BadiWeekday::Idal.number(), 5);
        assert_eq!(BadiWeekday::Istiqlal.number(), 7);
        assert_eq!(BadiWeekday::try_from(1).unwrap(), BadiWeekday::Jalal);
        assert!(matches!(
            BadiWeekday::try_from(0),
            Err(BadiDateError::WeekdayInvalid(0))
        ));
        assert!(matches!(
            BadiWeekday::try_from(8),
            Err(BadiDateError::WeekdayInvalid(8))
        ));
        assert_eq!(
            BadiDateError::WeekdayInvalid(8).to_string(),
            "weekday 8 is not in the range 1–7",
        );
    }

    #[test]
    fn to_and_from_jiff_and_chrono() {
        for (badi, gregorian) in TABLE {
            assert_eq!(Weekday::from(badi), gregorian);
            assert_eq!(BadiWeekday::from(gregorian), badi);
        }
    }

    // Wikipedia: "Years in the Baháʼí calendar are counted from Thursday
    // 21 March 1844"; `cal 3 1844` also shows Thursday.
    #[test]
    fn first_day_of_the_era() {
        assert_eq!(date(1, BadiMonth::Baha, 1).weekday(), BadiWeekday::Istijlal);
    }

    // The World Centre table: Naw-Rúz 172 ends on 21 March 2015 and Naw-Rúz
    // 183 on 21 March 2026, both Saturdays; Ayyám-i-Há 183 runs 26 February to
    // 1 March 2027, so its first day ends on Friday 26 February and 1 ‘Alá’ on
    // Tuesday 2 March 2027 (weekdays from `date` on macOS).
    #[test]
    fn official_dates() {
        assert_eq!(date(172, BadiMonth::Baha, 1).weekday(), BadiWeekday::Jalal);
        assert_eq!(date(183, BadiMonth::Baha, 1).weekday(), BadiWeekday::Jalal);
        assert_eq!(
            date(183, BadiMonth::AyyamIHa, 1).weekday(),
            BadiWeekday::Istiqlal
        );
        assert_eq!(date(183, BadiMonth::Ala, 1).weekday(), BadiWeekday::Fidal);
    }

    // Every day from 1 January 2014 to the end of the World Centre table: its
    // last year, 221 BE, has Ayyám-i-Há end on 28 February 2065, so ‘Alá’ 19
    // ends on 19 March 2065. The Badí‘ date that ends on a Gregorian day has
    // that day's weekday, by Wikipedia's table.
    #[test]
    fn every_day_matches_its_gregorian_day() {
        let mut day = Date::from_ymd_opt(2014, 1, 1).unwrap();
        let last = Date::from_ymd_opt(2065, 3, 19).unwrap();
        assert_eq!(
            BadiDate::try_from(last).unwrap(),
            date(221, BadiMonth::Ala, 19)
        );
        while day <= last {
            let badi = BadiDate::try_from(day).unwrap();
            assert_eq!(badi.weekday(), from_table(day.weekday()), "{day}");
            day = day.tomorrow().unwrap();
        }
    }

    #[test]
    fn a_date_time_has_its_dates_weekday() {
        let noon = Time::from_hms_opt(12, 0, 0).unwrap();
        let date_time = BadiDateTime::new(date(183, BadiMonth::Baha, 1), noon);
        assert_eq!(date_time.weekday(), BadiWeekday::Jalal);
    }

    // A week later is the same weekday; a day later is the next.
    #[test]
    fn after_a_move() {
        let naw_ruz = date(183, BadiMonth::Baha, 1);
        assert_eq!(
            naw_ruz.checked_add(7.days()).unwrap().weekday(),
            BadiWeekday::Jalal
        );
        assert_eq!(
            naw_ruz.checked_add(1.day()).unwrap().weekday(),
            BadiWeekday::Jamal
        );
        assert_eq!(
            naw_ruz.checked_sub(1.day()).unwrap().weekday(),
            BadiWeekday::Istiqlal
        );
    }
}
