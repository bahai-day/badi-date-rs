//! Names of the months, weekdays and years of a Váḥid, from fixed lists in
//! the code: each type keeps one table, a row per language.
//!
//! Each name has three forms: the name as
//! the language writes it, Shoghi Effendi's transliteration, and the
//! meaning in the language. Only the language counts, not the region.

use icu_locale_core::{LanguageIdentifier, subtags::Language};

/// One language's row in a name table: each value's name as the language
/// writes it, and its meaning, in the order of [`private::Sealed::index`].
pub struct Names {
    /// The names as the language writes them.
    pub name: &'static [&'static str],
    /// The meanings in the language.
    pub meaning: &'static [&'static str],
}

/// The row for `language` in a table of `(language, row)` pairs, if the
/// crate has that language. Only the language counts, not the region.
pub(crate) fn in_language<T>(
    table: &'static [(Language, T)],
    language: &LanguageIdentifier,
) -> Option<&'static T> {
    table
        .iter()
        .find(|(row_language, _)| *row_language == language.language)
        .map(|(_, row)| row)
}

/// The value in `all` whose number, from `number_of`, is `number`.
pub(crate) fn with_number<T: Copy>(
    all: &[T],
    number: u8,
    number_of: impl Fn(&T) -> u8,
) -> Option<T> {
    all.iter().find(|value| number_of(value) == number).copied()
}

/// The part of [`Named`] only the crate can implement, so every name list
/// is the crate's own and checked by its tests.
pub(crate) mod private {
    use icu_locale_core::subtags::Language;

    use super::Names;

    /// Sealed: only the crate's month, weekday and year types implement it.
    pub trait Sealed: Copy + 'static {
        /// Every value, in order: the type's own `ALL`.
        const ALL: &'static [Self];

        /// The names by language: a row per language the crate has. The
        /// first row is English, whose meanings are the fallback.
        const LANGUAGES: &'static [(Language, Names)];

        /// Shoghi Effendi's transliteration of each value's name, in the
        /// order of [`Self::index`]; the same in every language.
        const TRANSLITERATION: &'static [&'static str];

        /// The value's place in the name lists.
        fn index(self) -> usize;
    }
}

/// Localized names, transliterations, and meanings for [`BadiMonth`](crate::BadiMonth),
/// [`BadiWeekday`](crate::BadiWeekday), and [`YearName`](crate::YearName).
///
/// Built-in languages are English (`langid!("en")`) and Arabic (`langid!("ar")`).
/// For any other language tag, [`name`](Self::name) falls back to the
/// transliteration and [`meaning`](Self::meaning) falls back to English.
pub trait Named: private::Sealed + PartialEq {
    /// Returns Shoghi Effendi's standard transliteration of the Arabic name
    /// (for example, `"Jalál"`).
    fn transliteration(self) -> &'static str {
        Self::TRANSLITERATION[self.index()]
    }

    /// Returns the name as written in `language` (for example, `"Jalál"` in
    /// English, `"جلال"` in Arabic). Falls back to [`Self::transliteration`]
    /// for unsupported languages.
    fn name(self, language: &LanguageIdentifier) -> &'static str {
        in_language(Self::LANGUAGES, language)
            .map_or_else(|| self.transliteration(), |row| row.name[self.index()])
    }

    /// Returns the meaning of the name in `language` (for example, `"Glory"`
    /// for Jalál in English, or the Arabic word itself in Arabic). Falls back
    /// to English for unsupported languages.
    fn meaning(self, language: &LanguageIdentifier) -> &'static str {
        let (_, english) = &Self::LANGUAGES[0];
        in_language(Self::LANGUAGES, language)
            .unwrap_or(english)
            .meaning[self.index()]
    }
}

#[cfg(test)]
mod tests {
    //! Names by language, chosen by an ICU4X language tag. English names and
    //! transliterations as on
    //! <https://www.bahai.org/action/devotional-life/calendar>.

    use icu_locale_core::subtags::language;

    use crate::{BadiMonth, BadiWeekday, BahaiHolyDay, Named, YearName, langid};

    // The 19 months' English names on bahai.org, in year order: in English the
    // name is the transliteration.
    #[test]
    fn month_names_in_english() {
        let names: Vec<&str> = BadiMonth::ALL
            .iter()
            .filter(|month| **month != BadiMonth::AyyamIHa)
            .map(|month| month.name(&langid!("en")))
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
                "‘Alá’",
            ]
        );
    }

    // The 19 months' English meanings on bahai.org, in year order.
    #[test]
    fn month_meanings_in_english() {
        let english: Vec<&str> = BadiMonth::ALL
            .iter()
            .filter(|month| **month != BadiMonth::AyyamIHa)
            .map(|month| month.meaning(&langid!("en")))
            .collect();
        assert_eq!(
            english,
            [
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
            ]
        );
    }

    // Only the language counts: British English is English.
    #[test]
    fn region_is_ignored() {
        assert_eq!(BadiMonth::Jalal.name(&langid!("en-GB")), "Jalál");
        assert_eq!(BadiMonth::Jalal.meaning(&langid!("en-GB")), "Glory");
    }

    // Arabic script. The meaning in Arabic is the Arabic word itself, as in
    // badiDate (`src/locale/ar.ts`: `monthL = month`).
    #[test]
    fn month_names_in_arabic() {
        assert_eq!(BadiMonth::Jalal.name(&langid!("ar")), "جلال");
        assert_eq!(BadiMonth::Ala.name(&langid!("ar")), "علاء");
        assert_eq!(BadiMonth::Ala.meaning(&langid!("ar")), "علاء");
    }

    // A language the crate doesn't have gives the transliteration for the name
    // and English for the meaning.
    #[test]
    fn months_in_a_language_the_crate_does_not_have() {
        for language in [langid!("de"), langid!("ja")] {
            assert_eq!(BadiMonth::Jalal.name(&language), "Jalál");
            assert_eq!(BadiMonth::Jalal.meaning(&language), "Glory");
            assert_eq!(BadiMonth::AyyamIHa.name(&language), "Ayyám-i-Há");
            assert_eq!(BadiMonth::AyyamIHa.meaning(&language), "The Days of Há");
        }
    }

    // The names are fixed text in the library, not built on each call.
    #[test]
    fn names_are_static() {
        let month: &'static str = BadiMonth::Qawl.name(&langid!("en"));
        let meaning: &'static str = BadiMonth::Qawl.meaning(&langid!("en"));
        let transliteration: &'static str = BadiMonth::Qawl.transliteration();
        let holy_day: &'static str = BahaiHolyDay::NawRuz.name(&langid!("en"));
        assert_eq!(
            (month, meaning, transliteration, holy_day),
            ("Qawl", "Speech", "Qawl", "Naw-Rúz")
        );
    }

    // The eleven Holy Days in English as on bahai.org; other languages fall
    // back to English.
    #[test]
    fn holy_day_names() {
        let cases = [
            (BahaiHolyDay::NawRuz, "Naw-Rúz"),
            (BahaiHolyDay::Ridvan1st, "First Day of Riḍván"),
            (BahaiHolyDay::Ridvan9th, "Ninth Day of Riḍván"),
            (BahaiHolyDay::Ridvan12th, "Twelfth Day of Riḍván"),
            (BahaiHolyDay::DeclarationOfTheBab, "Declaration of the Báb"),
            (
                BahaiHolyDay::AscensionOfBahaullah,
                "Ascension of Bahá’u’lláh",
            ),
            (BahaiHolyDay::MartyrdomOfTheBab, "Martyrdom of the Báb"),
            (BahaiHolyDay::BirthOfTheBab, "Birth of the Báb"),
            (BahaiHolyDay::BirthOfBahaullah, "Birth of Bahá’u’lláh"),
            (BahaiHolyDay::DayOfTheCovenant, "Day of the Covenant"),
            (
                BahaiHolyDay::AscensionOfAbdulBaha,
                "Ascension of ‘Abdu’l-Bahá",
            ),
        ];
        for (holy_day, english) in cases {
            assert_eq!(holy_day.name(&langid!("en")), english);
            assert_eq!(holy_day.name(&langid!("de")), english);
        }
    }

    // Weekdays and the years of a Váḥid: transliteration, English and Arabic
    // script from Wikipedia, "Bahá’í calendar", "Weekdays" and "Years in a
    // Váḥid", <https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar>,
    // spelled as in Shoghi Effendi's transliteration (‘ for ‘ayn, ’ for hamza).
    // The year meanings match A. Bolhuis, "The First Kull-i-S͟hay’ of the Bahá’í
    // Era", <https://bahai-library.com/bolhuis_kull_shay>.

    #[test]
    fn weekday_names() {
        let cases = [
            (BadiWeekday::Jalal, "Jalál", "Glory", "جلال"),
            (BadiWeekday::Jamal, "Jamál", "Beauty", "جمال"),
            (BadiWeekday::Kamal, "Kamál", "Perfection", "كمال"),
            (BadiWeekday::Fidal, "Fiḍál", "Grace", "فضال"),
            (BadiWeekday::Idal, "‘Idál", "Justice", "عدال"),
            (BadiWeekday::Istijlal, "Istijlál", "Majesty", "استجلال"),
            (BadiWeekday::Istiqlal, "Istiqlál", "Independence", "استقلال"),
        ];
        assert_eq!(cases.len(), BadiWeekday::ALL.len());
        for (weekday, transliteration, english, arabic) in cases {
            assert_eq!(weekday.transliteration(), transliteration);
            assert_eq!(weekday.meaning(&langid!("en")), english);
            assert_eq!(weekday.name(&langid!("en-GB")), transliteration);
            assert_eq!(weekday.meaning(&langid!("en-GB")), english);
            assert_eq!(weekday.name(&langid!("ar")), arabic);
            assert_eq!(weekday.meaning(&langid!("ar")), arabic);
            assert_eq!(weekday.name(&langid!("ja")), transliteration);
            assert_eq!(weekday.meaning(&langid!("ja")), english);
        }
    }

    #[test]
    fn year_names() {
        let cases = [
            (YearName::Alif, "Alif", "A", "أ"),
            (YearName::Ba, "Bá’", "B", "ب"),
            (YearName::Ab, "Ab", "Father", "أب"),
            (YearName::Dal, "Dál", "D", "د"),
            (YearName::Bab, "Báb", "Gate", "باب"),
            (YearName::Vav, "Váv", "V", "و"),
            (YearName::Abad, "Abad", "Eternity", "أبد"),
            (YearName::Jad, "Jád", "Generosity", "جاد"),
            (YearName::Baha, "Bahá", "Splendour", "بهاء"),
            (YearName::Hubb, "Ḥubb", "Love", "حب"),
            (YearName::Bahhaj, "Bahháj", "Delightful", "بهاج"),
            (YearName::Javab, "Javáb", "Answer", "جواب"),
            (YearName::Ahad, "Aḥad", "Single", "احد"),
            (YearName::Vahhab, "Vahháb", "Bountiful", "وهاب"),
            (YearName::Vidad, "Vidád", "Affection", "وداد"),
            (YearName::Badi, "Badí‘", "Beginning", "بديع"),
            (YearName::Bahi, "Bahí", "Luminous", "بهي"),
            (YearName::Abha, "Abhá", "Most Luminous", "ابهى"),
            (YearName::Vahid, "Váḥid", "Unity", "واحد"),
        ];
        assert_eq!(cases.len(), YearName::ALL.len());
        for (year, transliteration, english, arabic) in cases {
            assert_eq!(year.transliteration(), transliteration);
            assert_eq!(year.name(&langid!("en")), transliteration);
            assert_eq!(year.meaning(&langid!("en")), english);
            assert_eq!(year.name(&langid!("ar")), arabic);
            assert_eq!(year.meaning(&langid!("ar")), arabic);
            assert_eq!(year.name(&langid!("ja")), transliteration);
            assert_eq!(year.meaning(&langid!("ja")), english);
        }
    }

    // Every name list has one entry per value, in every language the crate
    // has, and each value's index is its own place in the lists: so looking
    // a name up can't miss.
    #[test]
    fn every_list_has_one_entry_per_value() {
        fn check<N: Named>() {
            let count = N::ALL.len();
            let mut indexes: Vec<usize> = N::ALL.iter().map(|value| value.index()).collect();
            indexes.sort_unstable();
            assert_eq!(indexes, (0..count).collect::<Vec<_>>());
            assert_eq!(N::TRANSLITERATION.len(), count);
            assert_eq!(N::LANGUAGES[0].0, language!("en"));
            for (language, names) in N::LANGUAGES {
                assert_eq!(names.name.len(), count, "{language}");
                assert_eq!(names.meaning.len(), count, "{language}");
            }
        }
        check::<BadiMonth>();
        check::<BadiWeekday>();
        check::<YearName>();
    }

    // The new names are fixed text in the library too.
    #[test]
    fn weekday_and_year_names_are_static() {
        let weekday: &'static str = BadiWeekday::Jalal.meaning(&langid!("en"));
        let year: &'static str = YearName::Javab.name(&langid!("en"));
        assert_eq!((weekday, year), ("Glory", "Javáb"));
    }
}
