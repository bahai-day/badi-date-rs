//! Holy Days before 172 BE (2015). The West kept each on a fixed Gregorian
//! day: *The Bahá’í World*, volume 17, "Bahá’í Calendar, Festivals and Dates
//! of Historical Significance", p. 386, with the ninth and twelfth days of
//! Riḍván counted from its first, 21 April. The Declaration of the Báb,
//! 23 May, and His Martyrdom, 9 July, were 7 ‘Aẓamat and 16 Raḥmat by that
//! chapter's first days of the months (17 May and 24 June, p. 388). From
//! 172 BE they are 8 ‘Aẓamat and 17 Raḥmat (the Universal House of Justice,
//! letter of 10 July 2014).

use badi_date::{
    BadiDate, BadiDateLike, BadiMonth, BahaiHolyDay, HolyDayProviding, LocalBadiDate, ToDateTime,
};
use chrono::NaiveDate;
use chrono_tz::UTC;

/// Each Holy Day with its Gregorian month and day before 172 BE.
const BEFORE_172: [(BahaiHolyDay, u32, u32); 11] = [
    (BahaiHolyDay::NawRuz, 3, 21),
    (BahaiHolyDay::Ridvan1st, 4, 21),
    (BahaiHolyDay::Ridvan9th, 4, 29),
    (BahaiHolyDay::Ridvan12th, 5, 2),
    (BahaiHolyDay::DeclarationOfTheBab, 5, 23),
    (BahaiHolyDay::AscensionOfBahaullah, 5, 29),
    (BahaiHolyDay::MartyrdomOfTheBab, 7, 9),
    (BahaiHolyDay::BirthOfTheBab, 10, 20),
    (BahaiHolyDay::BirthOfBahaullah, 11, 12),
    (BahaiHolyDay::DayOfTheCovenant, 11, 26),
    (BahaiHolyDay::AscensionOfAbdulBaha, 11, 28),
];

/// The Gregorian date on which a Badí‘ day ends (it begins the sunset before).
fn gregorian(date: &LocalBadiDate) -> NaiveDate {
    date.midnight().date_naive()
}

// 1844, 1900, 2000 and 2014.
#[test]
fn holy_days_before_172_keep_their_gregorian_days() {
    for year in [1_u8, 57, 157, 171] {
        let gregorian_year = 1843 + i32::from(year);
        let naw_ruz = LocalBadiDate::new(year, BadiMonth::Month(1), 1, UTC, None).unwrap();
        for (holy_day, month, day) in BEFORE_172 {
            let date = naw_ruz
                .with_year_and_doy(year, holy_day.day_of_year(year))
                .unwrap();
            assert_eq!(
                gregorian(&date),
                NaiveDate::from_ymd_opt(gregorian_year, month, day).unwrap(),
                "{holy_day:?} {year}"
            );
            assert_eq!(date.holy_day(), Some(holy_day), "{holy_day:?} {year}");
        }
    }
}

// The day in the month before 172 BE and from it, and stepping to each
// from the Holy Day before it and back from the one after it.
#[test]
fn the_declaration_and_the_martyrdom_move_a_day_in_172() {
    for (holy_day, month, before, from) in [
        (BahaiHolyDay::DeclarationOfTheBab, 4, 7, 8),
        (BahaiHolyDay::MartyrdomOfTheBab, 6, 16, 17),
    ] {
        let on = |year, day| BadiDate::new(year, BadiMonth::Month(month), day).unwrap();
        assert_eq!(on(171, before).holy_day(), Some(holy_day));
        assert_eq!(on(171, from).holy_day(), None);
        assert_eq!(on(172, before).holy_day(), None);
        assert_eq!(on(172, from).holy_day(), Some(holy_day));
        for (year, day) in [(171, before), (172, from)] {
            let first_of_month = on(year, 1);
            assert_eq!(first_of_month.next_holy_day().unwrap(), on(year, day));
            let last_of_month = on(year, 19);
            let previous = last_of_month.previous_holy_day().unwrap();
            // After the Declaration comes the Ascension of Bahá’u’lláh, on
            // 13 ‘Aẓamat in both years.
            let expected = if holy_day == BahaiHolyDay::DeclarationOfTheBab {
                on(year, 13)
            } else {
                on(year, day)
            };
            assert_eq!(previous, expected, "{holy_day:?} {year}");
        }
    }
}
