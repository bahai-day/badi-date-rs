// Rules: "Types" and "Equality and order" in docs/design.md.

use badi_date::{BadiDateLike, BadiMonth, NaiveBadiDate};

fn date(year: u16, month: BadiMonth, day: u16) -> NaiveBadiDate {
    NaiveBadiDate::new(year, month, day).unwrap()
}

// "Supported range" in docs/design.md: no last supported year, so years go
// past 255.
#[test]
fn year_is_u16() {
    let year: u16 = date(183, BadiMonth::Month(1), 1).year();
    assert_eq!(year, 183);
}

// "Supported range": confirmed by the World Centre table up to 221 BE;
// later years are calculated and unconfirmed.
#[test]
fn confirmed_up_to_221() {
    assert!(date(1, BadiMonth::Month(1), 1).is_confirmed());
    assert!(date(221, BadiMonth::Month(19), 19).is_confirmed());
    assert!(!date(222, BadiMonth::Month(1), 1).is_confirmed());
    assert!(!date(1155, BadiMonth::Month(19), 19).is_confirmed());
}

// "Supported range": 1155 BE is the last year; nothing after it.
#[test]
fn last_supported_year_is_1155() {
    assert!(NaiveBadiDate::new(1155, BadiMonth::AyyamIHa, 1).is_ok());
    assert!(matches!(
        NaiveBadiDate::new(1156, BadiMonth::Month(1), 1),
        Err(badi_date::BadiDateError::DateNotSupported)
    ));
}

#[test]
fn equal_when_same_date() {
    assert_eq!(
        date(183, BadiMonth::Month(4), 8),
        date(183, BadiMonth::Month(4), 8)
    );
    assert_ne!(
        date(183, BadiMonth::Month(4), 8),
        date(183, BadiMonth::Month(4), 9)
    );
}

#[test]
fn ordered_by_year_then_month_then_day() {
    assert!(date(182, BadiMonth::Month(19), 19) < date(183, BadiMonth::Month(1), 1));
    assert!(date(183, BadiMonth::Month(2), 19) < date(183, BadiMonth::Month(3), 1));
    assert!(date(183, BadiMonth::Month(3), 1) < date(183, BadiMonth::Month(3), 2));
}

#[test]
fn ayyam_i_ha_between_mulk_and_ala() {
    let mulk = date(183, BadiMonth::Month(18), 19);
    let ayyam_i_ha = date(183, BadiMonth::AyyamIHa, 1);
    let ala = date(183, BadiMonth::Month(19), 1);
    assert!(mulk < ayyam_i_ha);
    assert!(ayyam_i_ha < ala);
}

// The builders at their edges, as chrono's `test_date_with_fields`. Ayyám-i-Há
// has 5 days in 182 and 187 BE and 4 in 183 BE (World Centre table), so 182
// and 187 have 366 days and 183 has 365.
#[test]
fn with_fields_at_their_edges() {
    let ayyamiha = BadiMonth::AyyamIHa;
    let d = date(182, ayyamiha, 5);
    assert!(d.with_year(183).is_err());
    assert_eq!(d.with_year(187).unwrap(), date(187, ayyamiha, 5));
    assert_eq!(d.with_year(182).unwrap(), d);
    assert!(d.with_year(0).is_err());
    assert!(d.with_year(1156).is_err());
    assert!(d.with_year(u16::MAX).is_err());

    assert!(d.with_day(0).is_err());
    assert_eq!(d.with_day(1).unwrap(), date(182, ayyamiha, 1));
    assert!(d.with_day(6).is_err());
    assert!(d.with_day(u16::MAX).is_err());
    assert!(date(183, ayyamiha, 1).with_day(5).is_err());

    assert_eq!(
        d.with_month(BadiMonth::Month(1)).unwrap(),
        date(182, BadiMonth::Month(1), 5)
    );
    for month in [0, 20, u8::MAX] {
        assert!(d.with_month(BadiMonth::Month(month)).is_err(), "{month}");
    }
    let mulk_19 = date(183, BadiMonth::Month(18), 19);
    assert!(mulk_19.with_month(ayyamiha).is_err());
    assert_eq!(
        mulk_19.with_month(BadiMonth::Month(19)).unwrap(),
        date(183, BadiMonth::Month(19), 19)
    );

    assert_eq!(
        d.with_year_and_doy(182, 1).unwrap(),
        date(182, BadiMonth::Month(1), 1)
    );
    assert_eq!(
        d.with_year_and_doy(182, 342).unwrap(),
        date(182, BadiMonth::Month(18), 19)
    );
    assert_eq!(
        d.with_year_and_doy(182, 343).unwrap(),
        date(182, ayyamiha, 1)
    );
    assert_eq!(
        d.with_year_and_doy(182, 366).unwrap(),
        date(182, BadiMonth::Month(19), 19)
    );
    assert_eq!(
        d.with_year_and_doy(183, 365).unwrap(),
        date(183, BadiMonth::Month(19), 19)
    );
    assert!(d.with_year_and_doy(183, 366).is_err());
    assert!(d.with_year_and_doy(182, 367).is_err());
    assert!(d.with_year_and_doy(182, 0).is_err());
    assert!(d.with_year_and_doy(182, u16::MAX).is_err());
}
