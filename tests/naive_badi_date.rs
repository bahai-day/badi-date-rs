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
