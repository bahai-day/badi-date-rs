//! Dates saved in each form of `badi_date::serde`. The expected texts are what
//! the other libraries write for the same two dates, or what their own tests
//! expect; each form's source is in `src/serde.rs`.

#![cfg(feature = "serde")]

use std::assert_matches;

use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

/// A program's own type, with one date saved in the named form.
macro_rules! saved_in {
    ($name:ident, $form:literal) => {
        #[derive(Debug, Deserialize, PartialEq, Serialize)]
        #[serde(transparent)]
        struct $name(#[serde(with = $form)] BadiDate);

        impl From<BadiDate> for $name {
            fn from(date: BadiDate) -> Self {
                Self(date)
            }
        }
    };
}

saved_in!(Text, "badi_date::serde::text");
saved_in!(Js, "badi_date::serde::js");
saved_in!(Py, "badi_date::serde::py");
saved_in!(Noda, "badi_date::serde::noda");
saved_in!(Java, "badi_date::serde::java");
saved_in!(Cs, "badi_date::serde::cs");
saved_in!(Rb, "badi_date::serde::rb");

/// 2 Ayyám-i-Há and 1 ‘Alá’ 182 are saved as these texts and read back, and
/// so is every day of 182 to 186 BE, and of the first and last years.
fn check<T>(ayyam_i_ha: &str, ala: &str)
where
    T: DeserializeOwned + From<BadiDate> + PartialEq + Serialize + std::fmt::Debug,
{
    for (month, day, json) in [
        (BadiMonth::AyyamIHa, 2, ayyam_i_ha),
        (BadiMonth::Ala, 1, ala),
    ] {
        let date = BadiDate::new(182, month, day).unwrap();
        assert_eq!(serde_json::to_string(&T::from(date)).unwrap(), json);
        assert_eq!(serde_json::from_str::<T>(json).unwrap(), T::from(date));
    }
    let mut days = 0;
    for year in [1, 182, 183, 184, 185, 186, 1155] {
        let first = BadiDate::new(year, BadiMonth::Baha, 1).unwrap();
        for date in first.iter_days().take_while(|date| date.year() == year) {
            let json = serde_json::to_string(&T::from(date)).unwrap();
            assert_eq!(
                serde_json::from_str::<T>(&json).unwrap(),
                T::from(date),
                "{json}"
            );
            days += 1;
        }
    }
    assert!(days >= 7 * 365);
}

fn refuses<T: DeserializeOwned + std::fmt::Debug>(texts: &[&str]) {
    for json in texts {
        assert_matches!(serde_json::from_str::<T>(json), Err(_), "{json}");
    }
}

/// Each form's own text with one part spoiled in turn: missing, not a number,
/// or too long; and JSON that is not text at all.
#[test]
fn every_spoiled_part_is_refused() {
    refuses::<Text>(&["null", "[]", r#""""#, r#""-19-01""#, r#""182-19-0x""#]);
    refuses::<Py>(&["182", r#""""#, r#""x-19-01""#, r#""0182-x-01""#]);
    refuses::<Noda>(&[
        "182",
        r#""x-19-01 (Badi)""#,
        r#""0182-x-01 (Badi)""#,
        r#""0182-19-x (Badi)""#,
        r#""0182-19 (Badi)""#,
        r#""0182-20-01 (Badi)""#,
    ]);
    refuses::<Java>(&[
        "182",
        r#""Bahai-x-10-11-19-1""#,
        r#""Bahai-1-x-11-19-1""#,
        r#""Bahai-1-10-x-19-1""#,
        r#""Bahai-1-10-11""#,
        r#""Bahai-1-10-11-19""#,
        r#""Bahai-1-10-11-x-1""#,
        r#""Bahai-1-10-11-20-1""#,
        r#""Bahai-1-10-11-19-x""#,
    ]);
    refuses::<Cs>(&["182", r#""182-x-1""#]);
    refuses::<Rb>(&[
        "182",
        r#""x.19.1""#,
        r#""182""#,
        r#""182.x.1""#,
        r#""182.20.1""#,
        r#""182.19""#,
        r#""182.19.x""#,
    ]);
}

#[test]
fn text() {
    check::<Text>(r#""182-00-02""#, r#""182-19-01""#);
    refuses::<Text>(&[r#""182-20-02""#, r#""182-00-06""#, r#""182.19.1""#, "182"]);
}

#[test]
fn text_is_the_default() {
    check::<BadiDate>(r#""182-00-02""#, r#""182-19-01""#);
}

#[test]
fn js() {
    check::<Js>(
        r#"{"year":182,"month":20,"day":2}"#,
        r#"{"year":182,"month":19,"day":1}"#,
    );
    refuses::<Js>(&[
        r#"{"year":182,"month":0,"day":2}"#,
        r#"{"year":182,"month":21,"day":2}"#,
        r#"{"year":182,"month":20,"day":6}"#,
        r#"{"year":182,"month":19}"#,
        r#""182-19-01""#,
    ]);
    // Swift writes the keys in any order.
    let date = BadiDate::new(182, BadiMonth::AyyamIHa, 2).unwrap();
    assert_eq!(
        serde_json::from_str::<Js>(r#"{"month":20,"day":2,"year":182}"#).unwrap(),
        Js(date)
    );
}

#[test]
fn py() {
    check::<Py>(r#""0182-00-02""#, r#""0182-19-01""#);
    refuses::<Py>(&[r#""0182-20-02""#, r#""0182-19""#]);
}

#[test]
fn noda() {
    check::<Noda>(r#""0182-18-21 (Badi)""#, r#""0182-19-01 (Badi)""#);
    refuses::<Noda>(&[
        r#""0182-18-25 (Badi)""#,
        r#""0182-17-20 (Badi)""#,
        r#""0182-00-02 (Badi)""#,
        r#""0182-19-01""#,
        r#""0182-10-01 (ISO)""#,
    ]);
}

#[test]
fn java() {
    check::<Java>(r#""Bahai-1-10-11-Ayyam-i-Ha-2""#, r#""Bahai-1-10-11-19-1""#);
    refuses::<Java>(&[
        r#""Bahai-1-10-11-0-2""#,
        r#""Bahai-1-20-11-19-1""#,
        r#""Bahai-1-10-20-19-1""#,
        r#""1-10-11-19-1""#,
    ]);
}

#[test]
fn cs() {
    check::<Cs>(r#""182-0-2""#, r#""182-19-1""#);
    refuses::<Cs>(&[r#""182-20-2""#, r#""182-19""#]);
}

#[test]
fn rb() {
    check::<Rb>(r#""182.-1.2""#, r#""182.19.1""#);
    refuses::<Rb>(&[r#""182.0.2""#, r#""182.-2.2""#, r#""182-19-1""#]);
}
