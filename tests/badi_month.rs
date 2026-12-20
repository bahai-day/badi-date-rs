//! Named months, like chrono's `Month`. Order and numbers from
//! <https://www.bahai.org/action/devotional-life/calendar>: "1.1 Bahá" to
//! "18.1 Mulk", then "Ayyám-i-Há" with no number, then "19.1 ‘Alá’".

use badi_date::{BadiDateError, BadiMonth, NaiveBadiDate};

// The 20 periods of the year in the order bahai.org lists them.
#[test]
fn all_in_year_order() {
    let names: Vec<&str> = BadiMonth::ALL
        .iter()
        .map(BadiMonth::transliteration)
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
    assert_eq!(BadiMonth::try_from(5), Ok(BadiMonth::Nur));
    assert_eq!(BadiMonth::try_from(19), Ok(BadiMonth::Ala));
    assert_eq!(BadiMonth::try_from(0), Ok(BadiMonth::AyyamIHa));
    assert_eq!(
        BadiMonth::try_from(20),
        Err(BadiDateError::MonthInvalid(20))
    );
}

// Saved by name, like chrono's "January".
#[test]
fn saved_by_name() {
    assert_eq!(
        serde_json::to_string(&BadiMonth::Jalal).unwrap(),
        "\"Jalal\""
    );
    let date = NaiveBadiDate::new(183, BadiMonth::AyyamIHa, 2).unwrap();
    let json = serde_json::to_string(&date).unwrap();
    assert_eq!(json, r#"{"year":183,"month":"AyyamIHa","day":2}"#);
    assert_eq!(serde_json::from_str::<NaiveBadiDate>(&json).unwrap(), date);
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

// Stepping through the year.
#[test]
fn next_and_previous() {
    assert_eq!(BadiMonth::Mulk.next(), Some(BadiMonth::AyyamIHa));
    assert_eq!(BadiMonth::AyyamIHa.next(), Some(BadiMonth::Ala));
    assert_eq!(BadiMonth::Ala.next(), None);
    assert_eq!(BadiMonth::Ala.previous(), Some(BadiMonth::AyyamIHa));
    assert_eq!(BadiMonth::Baha.previous(), None);
    assert_eq!(BadiMonth::first(), BadiMonth::Baha);
    assert_eq!(BadiMonth::last(), BadiMonth::Ala);
}

// The name with its English, as bahai.org lists the months: "Bahá
// (Splendour)" … "‘Alá’ (Loftiness)"; and Ayyám-i-Há's meaning, the
// intercalary days.
#[test]
fn names_with_their_english() {
    assert_eq!(BadiMonth::Baha.translit_english(), "Bahá (Splendour)");
    assert_eq!(BadiMonth::Ala.translit_english(), "‘Alá’ (Loftiness)");
    assert_eq!(
        BadiMonth::AyyamIHa.additional_meanings(),
        "intercalary days"
    );
    assert!(
        BadiMonth::ALL
            .iter()
            .all(|month| !month.additional_meanings().is_empty())
    );
}
