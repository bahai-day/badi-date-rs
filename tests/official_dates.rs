//! Checks the crate against the official dates for 172–221 BE: Naw-Rúz, the
//! Twin Holy Birthdays, and Ayyám-i-Há. Source and method: `docs/README.md`.

use badi_date::{BadiDateLike, BadiMonth, BahaiHolyDay, NaiveBadiDate};
use chrono::{Days, NaiveDate};

mod common;
use common::official_years;

/// The Gregorian date on which a Badí‘ day ends (it begins the sunset before).
fn gregorian(date: &NaiveBadiDate) -> NaiveDate {
    NaiveDate::from(date.clone())
}

#[test]
fn matches_official_dates_172_to_221() {
    let mut years = Vec::new();
    let mut mismatches = Vec::new();
    for official in official_years() {
        let year = official.year;
        years.push(year);
        let new = |month, day| NaiveBadiDate::new(year, month, day).unwrap();
        let naw_ruz = new(BadiMonth::Month(1), 1);
        let holy_day = |hd: BahaiHolyDay| {
            gregorian(
                &naw_ruz
                    .with_year_and_doy(year, hd.day_of_year(year).unwrap())
                    .unwrap(),
            )
        };
        let got = [
            ("naw_ruz", gregorian(&naw_ruz), official.naw_ruz),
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
                gregorian(&new(BadiMonth::AyyamIHa, 1)),
                official.ayyamiha_start,
            ),
            (
                "ayyamiha_end",
                gregorian(&new(BadiMonth::Month(19), 1)) - Days::new(1),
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

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn badi(text: &str) -> NaiveBadiDate {
    NaiveBadiDate::try_from(day(text)).unwrap()
}

// From the fixed dates kept in the West until 171 BE (Naw-Rúz on 21 March,
// the Twin Holy Birthdays on 20 October and 12 November) to the dates of
// the World Centre table from 172 BE. Sources: `docs/README.md`.
#[test]
fn from_fixed_dates_to_the_table() {
    assert_eq!(
        badi("2014-03-21"),
        NaiveBadiDate::new(171, BadiMonth::Month(1), 1).unwrap()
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
    let from_172 = |days: u64| official_172.naw_ruz + Days::new(days);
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
        assert_eq!(gregorian(&date), want);
    }
    for want in expected.iter().rev().skip(1) {
        date = date.previous_holy_day().unwrap();
        assert_eq!(gregorian(&date), *want);
    }

    // Year 171 has 365 days, and its Ayyám-i-Há and Fast lead up to the
    // table's Naw-Rúz for 172: ‘Alá’ begins 19 days before it.
    let naw_ruz_171 = badi("2014-03-21");
    assert_eq!(
        gregorian(&naw_ruz_171.add_days(365).unwrap()),
        official_172.naw_ruz
    );
    assert_eq!(
        gregorian(&naw_ruz_171.next_naw_ruz().unwrap()),
        official_172.naw_ruz
    );
    assert_eq!(
        gregorian(&NaiveBadiDate::new(171, BadiMonth::Month(19), 1).unwrap()),
        official_172.naw_ruz - Days::new(19)
    );
}
