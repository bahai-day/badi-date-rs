//! Stepping through the Holy Days, Feasts, Ayyám-i-Há, the Fast and Naw-Rúz
//! of the next nine years, 184–192 BE (Naw-Rúz 2027 to 2036), forward and
//! back.
//!
//! The expected days come from the official sources, not from the crate
//! (`docs/sources/README.md`): Naw-Rúz, the Twin Holy Birthdays and
//! Ayyám-i-Há from the World Centre table; the other Holy Days from their
//! fixed Badí‘ dates in the letter of 10 July 2014, counted from the
//! official Naw-Rúz in months of 19 days. Results are compared as the
//! Gregorian day each date ends on.

use std::collections::BTreeSet;

use jiff::{ToSpan, civil::Date};

use crate::{
    BadiDate, BadiDateLike, BahaiEvent, BahaiHolyDay,
    test_support::{OfficialYear, official_years},
};

const FIRST: u16 = 184;
const LAST: u16 = 192;

fn official(year: u16) -> OfficialYear {
    official_years()
        .into_iter()
        .find(|official| official.year == year)
        .unwrap()
}

fn badi(day: Date) -> BadiDate {
    BadiDate::try_from(day).unwrap()
}

fn gregorian(date: &BadiDate) -> Date {
    Date::from(*date)
}

fn day_before(day: Date) -> Date {
    day - crate::test_support::days(1)
}

fn day_after(day: Date) -> Date {
    day + crate::test_support::days(1)
}

/// `day` of `month` (1–18) in the year that begins on the official `naw_ruz`.
fn in_month(naw_ruz: Date, month: u64, day: u64) -> Date {
    naw_ruz + crate::test_support::days((month - 1) * 19 + day - 1)
}

/// The Holy Days on fixed Badí‘ dates: month and day. The 9th and 12th days
/// of Riḍván count from its first, 13 Jalál.
const FIXED: [(BahaiHolyDay, u64, u64); 8] = [
    (BahaiHolyDay::Ridvan1st, 2, 13),
    (BahaiHolyDay::Ridvan9th, 3, 2),
    (BahaiHolyDay::Ridvan12th, 3, 5),
    (BahaiHolyDay::DeclarationOfTheBab, 4, 8),
    (BahaiHolyDay::AscensionOfBahaullah, 4, 13),
    (BahaiHolyDay::MartyrdomOfTheBab, 6, 17),
    (BahaiHolyDay::DayOfTheCovenant, 14, 4),
    (BahaiHolyDay::AscensionOfAbdulBaha, 14, 6),
];

/// Every Holy Day of 184–192 BE, in order.
fn holy_days() -> Vec<(Date, BahaiHolyDay)> {
    let mut days = Vec::new();
    for year in FIRST..=LAST {
        let official = official(year);
        days.push((official.naw_ruz, BahaiHolyDay::NawRuz));
        for (holy_day, month, day) in FIXED {
            days.push((in_month(official.naw_ruz, month, day), holy_day));
        }
        days.push((official.birth_bab, BahaiHolyDay::BirthOfTheBab));
        days.push((official.birth_bahaullah, BahaiHolyDay::BirthOfBahaullah));
    }
    days.sort();
    days
}

/// Every Feast of 184–192 BE, in order: the first of months 1–18, and of
/// ‘Alá’, the day after Ayyám-i-Há.
fn feasts() -> Vec<Date> {
    let mut days = Vec::new();
    for year in FIRST..=LAST {
        let official = official(year);
        for month in 1..=18 {
            days.push(in_month(official.naw_ruz, month, 1));
        }
        days.push(day_after(official.ayyamiha_end));
    }
    days
}

/// The day before Naw-Rúz 184, where stepping forward starts.
fn before_first() -> BadiDate {
    badi(day_before(official(FIRST).naw_ruz))
}

/// Naw-Rúz 193, where stepping back starts.
fn after_last() -> BadiDate {
    badi(official(LAST + 1).naw_ruz)
}

#[test]
fn step_forward_through_holy_days() {
    let expected = holy_days();
    let mut date = before_first();
    let mut got = Vec::new();
    for _ in &expected {
        date = date.next_holy_day().unwrap();
        got.push((gregorian(&date), date.holy_day().unwrap().holy_day()));
    }
    assert_eq!(got, expected);
}

#[test]
fn step_back_through_holy_days() {
    let mut expected = holy_days();
    expected.reverse();
    let mut date = after_last();
    let mut got = Vec::new();
    for _ in &expected {
        date = date.previous_holy_day().unwrap();
        got.push((gregorian(&date), date.holy_day().unwrap().holy_day()));
    }
    assert_eq!(got, expected);
}

// From the ordinary day before or after a Holy Day, the next or previous
// Holy Day is that one; the ordinary days themselves are no Holy Day.
#[test]
fn from_an_ordinary_day_to_a_holy_day() {
    let expected = holy_days();
    let holy: BTreeSet<Date> = expected.iter().map(|(day, _)| *day).collect();
    for (day, holy_day) in &expected {
        assert_eq!(
            badi(*day).holy_day().map(|c| c.holy_day()),
            Some(*holy_day),
            "{day}"
        );
        let before = day_before(*day);
        if !holy.contains(&before) {
            assert!(badi(before).holy_day().is_none(), "{before}");
            assert_eq!(gregorian(&badi(before).next_holy_day().unwrap()), *day);
        }
        let after = day_after(*day);
        if !holy.contains(&after) {
            assert!(badi(after).holy_day().is_none(), "{after}");
            assert_eq!(gregorian(&badi(after).previous_holy_day().unwrap()), *day);
        }
    }
}

#[test]
fn step_forward_through_feasts() {
    let expected = feasts();
    let mut date = before_first();
    let mut got = Vec::new();
    for _ in &expected {
        date = date.next_feast().unwrap();
        assert!(date.is_feast(), "{date}");
        got.push(gregorian(&date));
    }
    assert_eq!(got, expected);
}

#[test]
fn step_back_through_feasts() {
    let mut expected = feasts();
    expected.reverse();
    let mut date = after_last();
    let mut got = Vec::new();
    for _ in &expected {
        date = date.previous_feast().unwrap();
        got.push(gregorian(&date));
    }
    assert_eq!(got, expected);
}

// From each Holy Day, the next Feast is the first after it and the previous
// Feast the last before it; the current Feast is itself only on a Feast.
#[test]
fn from_a_holy_day_to_a_feast() {
    let feasts = feasts();
    for (day, holy_day) in holy_days() {
        let date = badi(day);
        let next = feasts.iter().find(|feast| **feast > day);
        let previous = feasts.iter().rev().find(|feast| **feast < day);
        let context = format!("{holy_day:?} {day}");
        if let Some(next) = next {
            assert_eq!(gregorian(&date.next_feast().unwrap()), *next, "{context}");
        }
        if let Some(previous) = previous {
            assert_eq!(
                gregorian(&date.previous_feast().unwrap()),
                *previous,
                "{context}"
            );
        }
        let current = date.previous_or_current_feast().unwrap();
        if feasts.contains(&day) {
            assert_eq!(gregorian(&current), day, "{context}");
        } else {
            assert_eq!(Some(&gregorian(&current)), previous, "{context}");
        }
    }
}

// The twelve days of Riḍván, 13 Jalál to 5 Jamál: Holy Days on the first,
// ninth and twelfth; the eighth, 1 Jamál, is the Feast of Jamál. Moving by
// days from the first lands on each.
#[test]
fn ridvan() {
    for year in FIRST..=LAST {
        let first = in_month(official(year).naw_ruz, 2, 13);
        let first_date = badi(first);
        for day in 1..=12_u16 {
            let gregorian_day = first + crate::test_support::days(u64::from(day) - 1);
            let date = badi(gregorian_day);
            let context = format!("{year}, day {day} of Riḍván, {gregorian_day}");
            let (month, day_of_month) = if day <= 7 {
                (2, 12 + day)
            } else {
                (3, day - 7)
            };
            assert_eq!(
                date.month(),
                crate::BadiMonth::try_from(month).unwrap(),
                "{context}"
            );
            assert_eq!(date.day(), day_of_month, "{context}");
            let holy_day = match day {
                1 => Some(BahaiHolyDay::Ridvan1st),
                9 => Some(BahaiHolyDay::Ridvan9th),
                12 => Some(BahaiHolyDay::Ridvan12th),
                _ => None,
            };
            assert_eq!(date.holy_day().map(|c| c.holy_day()), holy_day, "{context}");
            assert_eq!(date.is_feast(), day == 8, "{context}");
            assert_eq!(
                first_date.checked_add((i32::from(day) - 1).days()).unwrap(),
                date,
                "{context}"
            );
        }
    }
}

// Ayyám-i-Há has 4 or 5 days as the table says; the Feast of ‘Alá’ and the
// Fast begin the day after, and the Fast ends the day before Naw-Rúz.
#[test]
fn ayyamiha_and_the_fast() {
    let mut lengths = BTreeSet::new();
    for year in FIRST..=LAST {
        let official = official(year);
        let next_naw_ruz = official_years()
            .into_iter()
            .find(|next| next.year == year + 1)
            .unwrap()
            .naw_ruz;
        let start = official.ayyamiha_start;
        let end = official.ayyamiha_end;
        lengths.insert((end - start).get_days() + 1);

        let mulk_19 = badi(day_before(start));
        assert_eq!(mulk_19.events(), BTreeSet::new(), "{year}");
        let (first, events) = mulk_19.next_day_with_events().unwrap();
        assert_eq!(gregorian(&first), start, "{year}");
        assert_eq!(events, BTreeSet::from([BahaiEvent::AyyamIHa]));
        // The Feast of Mulk is the current Feast all through Ayyám-i-Há.
        let mulk_1 = in_month(official.naw_ruz, 18, 1);
        let mut day = start;
        while day <= end {
            let date = badi(day);
            assert_eq!(date.events(), BTreeSet::from([BahaiEvent::AyyamIHa]));
            assert_eq!(gregorian(&date.previous_feast().unwrap()), mulk_1);
            assert_eq!(
                gregorian(&date.previous_or_current_feast().unwrap()),
                mulk_1
            );
            assert_eq!(gregorian(&date.next_feast().unwrap()), day_after(end));
            day = day_after(day);
        }
        let ala_1 = badi(day_after(end));
        assert_eq!(
            ala_1.events(),
            BTreeSet::from([BahaiEvent::Feast, BahaiEvent::Fast])
        );
        let (last_of_ayyamiha, _) = ala_1.previous_day_with_events().unwrap();
        assert_eq!(gregorian(&last_of_ayyamiha), end, "{year}");
        let last_of_fast = badi(day_before(next_naw_ruz));
        assert_eq!(last_of_fast.events(), BTreeSet::from([BahaiEvent::Fast]));
        let (naw_ruz, events) = last_of_fast.next_day_with_events().unwrap();
        assert_eq!(gregorian(&naw_ruz), next_naw_ruz, "{year}");
        assert_eq!(
            events,
            BTreeSet::from([BahaiEvent::Feast, BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)])
        );
        assert_eq!(
            (end - gregorian(&last_of_fast)).get_days(),
            -19,
            "{year}: the Fast has 19 days"
        );
    }
    // Both lengths of Ayyám-i-Há occur in these years.
    assert_eq!(lengths, BTreeSet::from([4, 5]));
}

// From Naw-Rúz, from the day after it and from the day before the next, the
// next and previous Naw-Rúz are the official ones.
#[test]
fn step_through_naw_ruz() {
    for year in FIRST..=LAST {
        let this = official(year).naw_ruz;
        let next = official(year + 1).naw_ruz;
        let previous = official(year - 1).naw_ruz;
        let naw_ruz = badi(this);
        assert_eq!(gregorian(&naw_ruz.next_naw_ruz().unwrap()), next);
        assert_eq!(gregorian(&naw_ruz.previous_naw_ruz().unwrap()), previous);
        let after = badi(day_after(this));
        assert_eq!(gregorian(&after.previous_naw_ruz().unwrap()), this);
        let before_next = badi(day_before(next));
        assert_eq!(gregorian(&before_next.next_naw_ruz().unwrap()), next);
        assert_eq!(gregorian(&before_next.previous_naw_ruz().unwrap()), this);
    }
}
