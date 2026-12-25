use icu_locale_core::{
    LanguageIdentifier,
    subtags::{Language, language},
};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use strum::VariantArray;

use crate::{
    BadiDate, BadiDateError,
    badi_year::{FIRST_TABLE_YEAR, birth_of_bab},
    names::in_language,
};

/// One of the eleven Bahá’í Holy Days, written in the order they fall in
/// the year, as The Bahá’í Calendar on bahai.org lists them:
/// <https://www.bahai.org/action/devotional-life/calendar>. Work is
/// suspended on nine of them ([`Self::work_suspended`]). Sorted in year
/// order.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, VariantArray,
)]
pub enum BahaiHolyDay {
    /// Naw-Rúz
    NawRuz,

    /// First Day of Riḍván
    Ridvan1st,

    /// Ninth Day of Riḍván
    Ridvan9th,

    /// Twelfth Day of Riḍván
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
    pub const ALL: &'static [BahaiHolyDay] = <Self as VariantArray>::VARIANTS;

    /// The day of the year (Naw-Rúz is 1) on which the Holy Day falls, the
    /// same every year except for the Twin Holy Birthdays from 172 BE.
    /// Source for the nine others: The Bahá’í Calendar, bahai.org,
    /// <https://www.bahai.org/action/devotional-life/calendar>; each year's
    /// Holy Days there fall on these days counted from that year's Naw-Rúz
    /// (183 BE in the test `all_holy_days_183`). The Twin Holy Birthdays'
    /// 214 and 237 are 20 October and 12 November counted from Naw-Rúz on
    /// 21 March, their Gregorian anniversaries before 172 BE (sources in
    /// `docs/sources/README.md`).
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

    /// The names by language, a row each, English first, in the order of
    /// [`Self::ALL`]. Adding a language is adding a row, with its source;
    /// the languages accepted and their sources are in `TRANSLATIONS.md`.
    const LANGUAGES: &'static [(Language, &'static [&'static str])] = &[
        // As The Bahá’í Calendar on bahai.org writes them:
        // <https://www.bahai.org/action/devotional-life/calendar>.
        (
            language!("en"),
            &[
                "Naw-Rúz",
                "First Day of Riḍván",
                "Ninth Day of Riḍván",
                "Twelfth Day of Riḍván",
                "Declaration of the Báb",
                "Ascension of Bahá’u’lláh",
                "Martyrdom of the Báb",
                "Birth of the Báb",
                "Birth of Bahá’u’lláh",
                "Day of the Covenant",
                "Ascension of ‘Abdu’l-Bahá",
            ],
        ),
    ];

    /// The Holy Day's place in [`Self::ALL`] and the name lists.
    const fn index(&self) -> usize {
        *self as usize
    }

    /// Whether this is one of the Twin Holy Birthdays in a year before
    /// 172 BE, when they kept their Gregorian anniversaries (20 October and
    /// 12 November) instead of following the moon.
    fn keeps_gregorian_anniversary(&self, year: u16) -> bool {
        matches!(
            self,
            BahaiHolyDay::BirthOfTheBab | BahaiHolyDay::BirthOfBahaullah
        ) && year < FIRST_TABLE_YEAR
    }

    /// The Holy Day's name in a language, by its language tag
    /// (`langid!("en")`), such as "Naw-Rúz" in English. Only English so
    /// far; a language the crate doesn't have falls back to it.
    pub fn name(&self, language: &LanguageIdentifier) -> &'static str {
        let (_, english) = &Self::LANGUAGES[0];
        in_language(Self::LANGUAGES, language).unwrap_or(english)[self.index()]
    }

    /// The day of the Badí‘ `year` (Naw-Rúz is 1) on which the Holy Day
    /// falls. [`BadiDateError::DateNotSupported`] for the Twin Holy
    /// Birthdays outside the supported years.
    pub fn day_of_year(&self, year: u16) -> Result<u16, BadiDateError> {
        match self {
            BahaiHolyDay::BirthOfTheBab if !self.keeps_gregorian_anniversary(year) => {
                birth_of_bab(year)
            }
            BahaiHolyDay::BirthOfBahaullah if !self.keeps_gregorian_anniversary(year) => {
                Ok(birth_of_bab(year)? + 1)
            }
            _ => Ok(self.fixed_day_of_year()),
        }
    }

    /// The Gregorian day on which the Holy Day ends in the Badí‘ `year`; it
    /// begins at sunset the evening before ("Conversions" in
    /// `docs/design.md`). [`BadiDateError::DateNotSupported`] outside the
    /// supported years.
    pub fn gregorian_date(&self, year: u16) -> Result<Date, BadiDateError> {
        Ok(Date::from(BadiDate::from_day_of_year(
            year,
            self.day_of_year(year)?,
        )?))
    }

    /// Whether work is to be suspended on this Holy Day: on all but the Day
    /// of the Covenant and the Ascension of ‘Abdu’l-Bahá.
    pub fn work_suspended(&self) -> bool {
        !matches!(
            self,
            BahaiHolyDay::DayOfTheCovenant | BahaiHolyDay::AscensionOfAbdulBaha
        )
    }

    /// The day of the year of each Holy Day in `year`, in order.
    pub(crate) fn days_of_year(year: u16) -> Result<Vec<(u16, BahaiHolyDay)>, BadiDateError> {
        Self::ALL
            .iter()
            .map(|holy_day| Ok((holy_day.day_of_year(year)?, *holy_day)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    // The Gregorian date of a Holy Day in a Badí‘ year: the day it ends on, as
    // printed calendars show it.

    use icu_locale_core::subtags::language;

    use crate::{
        BadiDate, BadiDateError, BadiDateLike, BadiMonth, BahaiHolyDay,
        test_support::official_years,
    };

    fn gregorian(text: &str) -> Date {
        text.parse().unwrap()
    }

    // All eleven in 183 B.E., from
    // https://www.bahai.org/action/devotional-life/calendar.
    #[test]
    fn all_holy_days_183() {
        let cases = [
            (BahaiHolyDay::NawRuz, "2026-03-21"),
            (BahaiHolyDay::Ridvan1st, "2026-04-21"),
            (BahaiHolyDay::Ridvan9th, "2026-04-29"),
            (BahaiHolyDay::Ridvan12th, "2026-05-02"),
            (BahaiHolyDay::DeclarationOfTheBab, "2026-05-24"),
            (BahaiHolyDay::AscensionOfBahaullah, "2026-05-29"),
            (BahaiHolyDay::MartyrdomOfTheBab, "2026-07-10"),
            (BahaiHolyDay::BirthOfTheBab, "2026-11-10"),
            (BahaiHolyDay::BirthOfBahaullah, "2026-11-11"),
            (BahaiHolyDay::DayOfTheCovenant, "2026-11-26"),
            (BahaiHolyDay::AscensionOfAbdulBaha, "2026-11-28"),
        ];
        for (holy_day, day) in cases {
            assert_eq!(
                holy_day.gregorian_date(183).unwrap(),
                gregorian(day),
                "{holy_day:?}"
            );
        }
        // `ALL` lists them in the order they fall in the year.
        assert_eq!(BahaiHolyDay::ALL, cases.map(|(holy_day, _)| holy_day));
    }

    // Every language's list has one name per Holy Day, and each Holy Day's
    // index is its own place in the lists: so looking a name up can't miss.
    #[test]
    fn every_list_has_one_name_per_holy_day() {
        let count = BahaiHolyDay::ALL.len();
        let mut indexes: Vec<usize> = BahaiHolyDay::ALL.iter().map(|day| day.index()).collect();
        indexes.sort_unstable();
        assert_eq!(indexes, (0..count).collect::<Vec<_>>());
        assert_eq!(BahaiHolyDay::LANGUAGES[0].0, language!("en"));
        for (language, names) in BahaiHolyDay::LANGUAGES {
            assert_eq!(names.len(), count, "{language}");
        }
    }

    // Naw-Rúz and the Twin Holy Birthdays in the World Centre table, 172–221 BE.
    #[test]
    fn world_centre_table() {
        for year in official_years() {
            let y = year.year;
            assert_eq!(
                BahaiHolyDay::NawRuz.gregorian_date(y).unwrap(),
                year.naw_ruz,
                "{y}"
            );
            assert_eq!(
                BahaiHolyDay::BirthOfTheBab.gregorian_date(y).unwrap(),
                year.birth_bab,
                "{y}"
            );
            assert_eq!(
                BahaiHolyDay::BirthOfBahaullah.gregorian_date(y).unwrap(),
                year.birth_bahaullah,
                "{y}"
            );
        }
    }

    // Before 172 BE the Twin Holy Birthdays kept their Gregorian anniversaries,
    // 20 October and 12 November. No other Holy Day uses that fallback, and
    // neither Twin Birthday does from 172 BE.
    #[test]
    fn twin_birthdays_before_172() {
        let twins = [BahaiHolyDay::BirthOfTheBab, BahaiHolyDay::BirthOfBahaullah];
        for &holy_day in BahaiHolyDay::ALL {
            assert_eq!(
                holy_day.keeps_gregorian_anniversary(171),
                twins.contains(&holy_day)
            );
            assert!(!holy_day.keeps_gregorian_anniversary(172), "{holy_day:?}");
        }
        assert_eq!(
            BahaiHolyDay::BirthOfTheBab.gregorian_date(171).unwrap(),
            gregorian("2014-10-20")
        );
        assert_eq!(
            BahaiHolyDay::BirthOfBahaullah.gregorian_date(171).unwrap(),
            gregorian("2014-11-12")
        );
    }

    // Outside 1–1155 BE, `DateNotSupported`.
    #[test]
    fn outside_the_range_is_err() {
        for year in [0, 1156] {
            assert!(
                matches!(
                    BahaiHolyDay::NawRuz.gregorian_date(year),
                    Err(BadiDateError::DateNotSupported)
                ),
                "{year}"
            );
        }
    }

    // Checks the crate against the official dates for 172–221 BE: Naw-Rúz, the
    // Twin Holy Birthdays, and Ayyám-i-Há. Source and method: `docs/sources/README.md`.

    /// The Gregorian date on which a Badí‘ day ends (it begins the sunset before).
    fn ends_on(date: &BadiDate) -> Date {
        Date::from(*date)
    }

    #[test]
    fn matches_official_dates_172_to_221() {
        let mut years = Vec::new();
        let mut mismatches = Vec::new();
        for official in official_years() {
            let year = official.year;
            years.push(year);
            let new = |month, day| BadiDate::new(year, month, day).unwrap();
            let naw_ruz = new(BadiMonth::Baha, 1);
            let holy_day = |hd: BahaiHolyDay| {
                ends_on(
                    &naw_ruz
                        .with_day_of_year(year, hd.day_of_year(year).unwrap())
                        .unwrap(),
                )
            };
            let got = [
                ("naw_ruz", ends_on(&naw_ruz), official.naw_ruz),
                (
                    "birth_bab",
                    holy_day(BahaiHolyDay::BirthOfTheBab),
                    official.birth_bab,
                ),
                (
                    "birth_bahaullah",
                    holy_day(BahaiHolyDay::BirthOfBahaullah),
                    official.birth_bahaullah,
                ),
                (
                    "ayyamiha_start",
                    ends_on(&new(BadiMonth::AyyamIHa, 1)),
                    official.ayyamiha_start,
                ),
                (
                    "ayyamiha_end",
                    ends_on(&new(BadiMonth::Ala, 1)) - crate::test_support::days(1),
                    official.ayyamiha_end,
                ),
            ];
            for (name, got, want) in got {
                if got != want {
                    mismatches.push(format!("{year} {name}: official {want}, crate {got}"));
                }
            }
        }
        assert_eq!(years, (172..=221).collect::<Vec<u16>>());
        assert!(mismatches.is_empty(), "\n{}", mismatches.join("\n"));
    }

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn badi(text: &str) -> BadiDate {
        BadiDate::try_from(day(text)).unwrap()
    }

    // From the fixed dates kept in the West until 171 BE (Naw-Rúz on 21 March,
    // the Twin Holy Birthdays on 20 October and 12 November) to the dates of
    // the World Centre table from 172 BE. Sources: `docs/sources/README.md`.
    #[test]
    fn from_fixed_dates_to_the_table() {
        assert_eq!(
            badi("2014-03-21"),
            BadiDate::new(171, BadiMonth::Baha, 1).unwrap()
        );
        assert_eq!(
            badi("2014-10-20").holy_day(),
            Some(BahaiHolyDay::BirthOfTheBab)
        );
        assert_eq!(
            badi("2014-11-12").holy_day(),
            Some(BahaiHolyDay::BirthOfBahaullah)
        );
        assert_eq!(badi("2014-11-13").holy_day(), None);

        // Stepping from the Birth of Bahá’u’lláh in 171 to the Birth of the
        // Báb in 172: the Day of the Covenant (4 Qawl) and the Ascension of
        // ‘Abdu’l-Bahá (6 Qawl) of 171, counted from Naw-Rúz on 21 March 2014,
        // then the Holy Days of 172 counted from the table's Naw-Rúz.
        let official_172 = official_years().into_iter().next().unwrap();
        assert_eq!(official_172.year, 172);
        let from_172 = |days: u64| official_172.naw_ruz + crate::test_support::days(days);
        let expected = [
            day("2014-11-26"),
            day("2014-11-28"),
            official_172.naw_ruz,
            from_172(31),
            from_172(39),
            from_172(42),
            from_172(64),
            from_172(69),
            from_172(111),
            official_172.birth_bab,
            official_172.birth_bahaullah,
        ];
        let mut date = badi("2014-11-12");
        for want in expected {
            date = date.next_holy_day().unwrap();
            assert_eq!(ends_on(&date), want);
        }
        for want in expected.iter().rev().skip(1) {
            date = date.previous_holy_day().unwrap();
            assert_eq!(ends_on(&date), *want);
        }

        // Year 171 has 365 days, and its Ayyám-i-Há and Fast lead up to the
        // table's Naw-Rúz for 172: ‘Alá’ begins 19 days before it.
        let naw_ruz_171 = badi("2014-03-21");
        assert_eq!(
            ends_on(&naw_ruz_171.add_days(365).unwrap()),
            official_172.naw_ruz
        );
        assert_eq!(
            ends_on(&naw_ruz_171.next_naw_ruz().unwrap()),
            official_172.naw_ruz
        );
        assert_eq!(
            ends_on(&BadiDate::new(171, BadiMonth::Ala, 1).unwrap()),
            official_172.naw_ruz - crate::test_support::days(19)
        );
    }
}
