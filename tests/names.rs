//! Names by language, chosen by an ICU4X language tag. English names and
//! transliterations as on
//! <https://www.bahai.org/action/devotional-life/calendar>.

use badi_date::{BadiMonth, BahaiHolyDay, langid};

// The 19 months' English names on bahai.org, in year order.
#[test]
fn month_names_in_english() {
    let english: Vec<&str> = BadiMonth::ALL
        .iter()
        .filter(|month| **month != BadiMonth::AyyamIHa)
        .map(|month| month.name(&langid!("en")))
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
    assert_eq!(BadiMonth::Jalal.name(&langid!("en-GB")), "Glory");
}

// Arabic script.
#[test]
fn month_names_in_arabic() {
    assert_eq!(BadiMonth::Jalal.name(&langid!("ar")), "جلال");
    assert_eq!(BadiMonth::Ala.name(&langid!("ar")), "علاء");
}

// A language with no list falls back to the transliteration.
#[test]
fn months_fall_back_to_the_transliteration() {
    assert_eq!(BadiMonth::Jalal.name(&langid!("de")), "Jalál");
    assert_eq!(BadiMonth::AyyamIHa.name(&langid!("de")), "Ayyám-i-Há");
}

// The names are fixed text in the library, not built on each call.
#[test]
fn names_are_static() {
    let month: &'static str = BadiMonth::Qawl.name(&langid!("en"));
    let transliteration: &'static str = BadiMonth::Qawl.transliteration();
    let holy_day: &'static str = BahaiHolyDay::NawRuz.name(&langid!("en"));
    assert_eq!(
        (month, transliteration, holy_day),
        ("Speech", "Qawl", "Naw-Rúz")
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
