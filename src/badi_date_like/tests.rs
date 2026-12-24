//! The methods every date type shares ("Types" and "Arithmetic" in
//! `docs/design.md`), and their edges.

use crate::{BadiDateError, BadiDateLike, BadiMonth, BahaiHolyDay, DayChangeAction, NaiveBadiDate};

mod arithmetic_laws;
mod date_arithmetic;
mod nine_years;
mod shared_methods;

fn date(year: u16, month: u8, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
}

fn first_day() -> NaiveBadiDate {
    date(1, 1, 1)
}

// "Supported range" in docs/design.md: the last day of 1155 BE.
fn last_day() -> NaiveBadiDate {
    date(1155, 19, 19)
}

#[test]
fn is_feast() {
    assert!(!date(181, 19, 2).is_feast());
    assert!(date(181, 19, 1).is_feast());
    assert!(
        !NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 1)
            .unwrap()
            .is_feast()
    );
}

#[test]
fn previous_and_previous_or_current_feast() -> Result<(), BadiDateError> {
    let badi = date(181, 19, 2).previous_feast()?;
    assert_eq!(badi, date(181, 19, 1));
    assert_eq!(badi.previous_feast()?, date(181, 18, 1));

    let badi = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 2)?;
    assert_eq!(badi.previous_feast()?, date(181, 18, 1));
    assert_eq!(badi.previous_or_current_feast()?, date(181, 18, 1));

    let badi = date(181, 18, 1);
    assert_eq!(badi.previous_feast()?, date(181, 17, 1));
    assert_eq!(badi.previous_or_current_feast()?, date(181, 18, 1));
    Ok(())
}

#[test]
fn add_subtract_next_previous() -> Result<(), BadiDateError> {
    let ayyamiha = |year, day| NaiveBadiDate::new(year, BadiMonth::AyyamIHa, day).unwrap();
    let badi = date(181, 1, 2);
    assert_eq!(badi.next_day()?, date(181, 1, 3));
    assert_eq!(badi.add_days(-2)?, date(180, 19, 19));
    assert_eq!(badi.add_days(-2)?.add_days(2)?, badi);
    assert_eq!(badi.add_days(-21)?, ayyamiha(180, 4));
    assert_eq!(ayyamiha(180, 4).add_days(1)?, date(180, 19, 1));
    assert_eq!(date(180, 18, 19).add_days(5)?, date(180, 19, 1));
    assert_eq!(badi.next_month()?, date(181, 2, 2));
    assert_eq!(date(180, 18, 17).next_month()?, date(180, 19, 17));
    assert_eq!(
        date(180, 18, 17).add_months(2, DayChangeAction::Keep)?,
        date(181, 1, 17)
    );
    assert_eq!(date(180, 18, 17).next_feast()?, date(180, 19, 1));
    assert_eq!(date(180, 18, 1).next_feast()?, date(180, 19, 1));
    assert_eq!(date(180, 18, 17).previous_feast()?, date(180, 18, 1));
    assert_eq!(
        date(180, 18, 17).previous_feast()?.previous_feast()?,
        date(180, 17, 1)
    );
    Ok(())
}

// A month move goes through the nineteen months only ("A month is one of the
// nineteen" in DECISIONS.md): from Ayyám-i-Há it counts as the end of Mulk
// going forward and the start of ‘Alá’ going back, and never lands in it.
#[test]
fn month_moves_pass_over_ayyamiha() -> Result<(), BadiDateError> {
    use DayChangeAction::Keep;
    let ayyamiha_3 = NaiveBadiDate::new(183, BadiMonth::AyyamIHa, 3)?;
    assert_eq!(date(183, 18, 19).add_months(1, Keep)?, date(183, 19, 19));
    assert_eq!(ayyamiha_3.add_months(1, Keep)?, date(183, 19, 3));
    assert_eq!(ayyamiha_3.next_month()?, date(183, 19, 3));
    // Time4J's test moves Ayyám-i-Há 3 on by 3 months to Jalál of the next
    // year (BadiUnitTest.java); the day kept is the 3rd.
    assert_eq!(ayyamiha_3.add_months(3, Keep)?, date(184, 2, 3));
    assert_eq!(ayyamiha_3.add_months(-1, Keep)?, date(183, 18, 3));
    assert_eq!(ayyamiha_3.previous_month()?, date(183, 18, 3));
    assert_eq!(date(183, 19, 1).add_months(1, Keep)?, date(184, 1, 1));
    assert_eq!(date(184, 1, 1).add_months(-1, Keep)?, date(183, 19, 1));
    assert_eq!(date(183, 5, 7).add_months(19, Keep)?, date(184, 5, 7));
    assert_eq!(date(184, 5, 7).add_months(-19, Keep)?, date(183, 5, 7));
    assert_eq!(ayyamiha_3.add_months(19, Keep)?, date(184, 18, 3));
    assert_eq!(ayyamiha_3.add_months(-19, Keep)?, date(182, 19, 3));
    Ok(())
}

// From 2 Núr 181 BE (5 June 2024) forward through the Holy Days of the
// year to the Ascension of ‘Abdu’l-Bahá, and back to the Declaration of
// the Báb; from Ayyám-i-Há to Naw-Rúz and back.
#[test]
fn next_and_previous_holy_day() {
    let badi = date(181, 5, 2);
    let next = badi.next_holy_day().unwrap();
    assert_eq!(next, date(181, 6, 17)); // Martyrdom of the Báb
    assert_eq!(next.holy_day(), Some(BahaiHolyDay::MartyrdomOfTheBab));
    assert!(next.holy_day().unwrap().work_suspended());
    let next = next.next_holy_day().unwrap();
    assert_eq!(next, date(181, 12, 19)); // Birth of the Báb
    assert_eq!(next.holy_day(), Some(BahaiHolyDay::BirthOfTheBab));
    let next = next.next_holy_day().unwrap();
    assert_eq!(next, date(181, 13, 1)); // Birth of Bahá’u’lláh
    assert_eq!(next.holy_day(), Some(BahaiHolyDay::BirthOfBahaullah));
    assert_eq!(next.next_day().unwrap().holy_day(), None);
    let next = next.next_holy_day().unwrap().next_holy_day().unwrap();
    assert_eq!(next, date(181, 14, 6)); // Ascension of ‘Abdu’l-Bahá

    let previous = badi.previous_holy_day().unwrap();
    assert_eq!(previous, date(181, 4, 13)); // Ascension of Bahá’u’lláh
    let previous = previous.previous_holy_day().unwrap();
    assert_eq!(previous, date(181, 4, 8)); // Declaration of the Báb

    let badi = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 2).unwrap();
    let naw_ruz = badi.next_holy_day().unwrap();
    assert_eq!(naw_ruz, date(182, 1, 1));
    assert_eq!(naw_ruz.holy_day(), Some(BahaiHolyDay::NawRuz));
    let ascension = naw_ruz.previous_holy_day().unwrap();
    assert_eq!(ascension, date(181, 14, 6));
    assert_eq!(
        ascension.holy_day(),
        Some(BahaiHolyDay::AscensionOfAbdulBaha)
    );
    assert!(!ascension.holy_day().unwrap().work_suspended());
}

// Events and Holy Days at the ends of the supported range: an error, never
// a panic.
#[test]
fn events_and_holy_days_at_the_ends_of_the_range() {
    assert!(last_day().next_day_with_events().is_err());
    assert!(first_day().previous_day_with_events().is_err());
    let ascension = date(1155, 14, 6);
    assert_eq!(
        ascension.holy_day(),
        Some(BahaiHolyDay::AscensionOfAbdulBaha)
    );
    assert!(ascension.next_holy_day().is_err());
    assert!(first_day().previous_holy_day().is_err());
}

// Naw-Rúz and Feast moves at the ends of the range.
#[test]
fn naw_ruz_and_feast_moves_at_the_ends_of_the_range() {
    assert!(last_day().next_naw_ruz().is_err());
    assert_eq!(date(1154, 5, 5).next_naw_ruz().unwrap(), date(1155, 1, 1));
    assert_eq!(date(221, 5, 5).next_naw_ruz().unwrap(), date(222, 1, 1));
    assert!(first_day().previous_naw_ruz().is_err());
    assert_eq!(date(2, 1, 1).previous_naw_ruz().unwrap(), first_day());
    assert_eq!(
        first_day().previous_or_current_feast().unwrap(),
        first_day()
    );
    assert!(first_day().previous_feast().is_err());
    assert!(last_day().next_feast().is_err());
}

// The largest moves there are fail cleanly.
#[test]
fn extreme_moves_are_err() {
    assert!(first_day().add_days(i32::MAX).is_err());
    assert!(last_day().add_days(i32::MIN).is_err());
    assert!(
        first_day()
            .add_months(i32::MAX, DayChangeAction::Keep)
            .is_err()
    );
    assert!(
        last_day()
            .add_months(i32::MIN, DayChangeAction::Keep)
            .is_err()
    );
}
