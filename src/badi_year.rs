//! What changes from one Badí' year to the next: the Gregorian day of
//! Naw-Rúz, the days of Ayyám-i-Há, and the day of the Birth of the Báb
//! ("Naw-Rúz and the Twin Holy Birthdays" and "Supported range" in
//! `docs/design.md`).
//!
//! Each is computed once per year and kept.

use std::{
    collections::HashMap,
    sync::{LazyLock, RwLock},
};

use chrono::{DateTime, Days, NaiveDate, TimeDelta, Utc};
use chrono_tz::Asia::Tehran;

use crate::{
    BadiDateError, Coordinates, LAST_YEAR_SUPPORTED, YEAR_ZERO_IN_GREGORIAN,
    astronomy::{march_equinox, next_new_moon},
    badi_date::util::get_sunset,
};

type Result<T> = std::result::Result<T, BadiDateError>;

/// The first year set by the Universal House of Justice letter of 10 July
/// 2014; earlier years keep fixed Gregorian dates.
pub(crate) const FIRST_YEAR_COMPUTED: u16 = 172;

/// Day of the year of 20 October, counted from 21 March.
const BIRTH_OF_BAB_BEFORE_172: u16 = 214;

/// Ayyám-i-Há comes after 18 months of 19 days, and 'Alá' after it.
const DAYS_IN_YEAR_WITHOUT_AYYAMIHA: i64 = 19 * 19;

/// Fewer days than any gap between new moons.
const LEAST_DAYS_TO_NEXT_NEW_MOON: TimeDelta = TimeDelta::days(28);

type Cache<T> = LazyLock<RwLock<HashMap<u16, T>>>;

static NAW_RUZ: Cache<NaiveDate> = LazyLock::new(Default::default);

static BIRTH_OF_BAB: Cache<u16> = LazyLock::new(Default::default);

/// The kept value for `year`, or computes and keeps it. A poisoned lock
/// only means computing again.
fn cached<T: Copy>(
    cache: &Cache<T>,
    year: u16,
    compute: impl FnOnce(u16) -> Result<T>,
) -> Result<T> {
    if let Some(value) = cache.read().ok().and_then(|map| map.get(&year).copied()) {
        return Ok(value);
    }
    let value = compute(year)?;
    if let Ok(mut map) = cache.write() {
        map.insert(year, value);
    }
    Ok(value)
}

fn check_year(year: u16, last: u16) -> Result<()> {
    if (1..=last).contains(&year) {
        Ok(())
    } else {
        Err(BadiDateError::DateNotSupported)
    }
}

fn gregorian_year(year: u16) -> i32 {
    YEAR_ZERO_IN_GREGORIAN + i32::from(year)
}

/// The Gregorian day on which Naw-Rúz of `year` ends; it begins at sunset
/// the evening before. Up to `LAST_YEAR_SUPPORTED + 1`, whose Naw-Rúz ends
/// the last supported year.
pub(crate) fn naw_ruz(year: u16) -> Result<NaiveDate> {
    check_year(year, LAST_YEAR_SUPPORTED + 1)?;
    cached(&NAW_RUZ, year, |year| {
        if year < FIRST_YEAR_COMPUTED {
            return NaiveDate::from_ymd_opt(gregorian_year(year), 3, 21)
                .ok_or(BadiDateError::DateNotSupported);
        }
        tehran_badi_date(march_equinox(gregorian_year(year))?)
    })
}

/// The number of days of Ayyám-i-Há in `year`: those left before the next
/// Naw-Rúz.
pub(crate) fn ayyamiha_days(year: u16) -> Result<u16> {
    check_year(year, LAST_YEAR_SUPPORTED)?;
    let days = (naw_ruz(year + 1)? - naw_ruz(year)?).num_days() - DAYS_IN_YEAR_WITHOUT_AYYAMIHA;
    match days {
        4 | 5 => Ok(days as u16),
        _ => Err(BadiDateError::CalculationFailed(format!(
            "{days} days of Ayyám-i-Há in {year} BE"
        ))),
    }
}

/// The day of the year of the Birth of the Báb: the day after the Badí' day,
/// in Ṭihrán, of the eighth new moon after Naw-Rúz ends.
pub(crate) fn birth_of_bab(year: u16) -> Result<u16> {
    check_year(year, LAST_YEAR_SUPPORTED)?;
    if year < FIRST_YEAR_COMPUTED {
        return Ok(BIRTH_OF_BAB_BEFORE_172);
    }
    cached(&BIRTH_OF_BAB, year, |year| {
        let naw_ruz = naw_ruz(year)?;
        let mut new_moon = next_new_moon(tehran_sunset(naw_ruz)?)?;
        for _ in 1..8 {
            // New moons are at least 29.27 days apart (JPL DE440,
            // 1850–2149), so the search can start 28 days on.
            new_moon = next_new_moon(new_moon + LEAST_DAYS_TO_NEXT_NEW_MOON)?;
        }
        let birth = tehran_badi_date(new_moon)?
            .checked_add_days(Days::new(1))
            .ok_or(BadiDateError::DateNotSupported)?;
        u16::try_from((birth - naw_ruz).num_days() + 1).map_err(|_| {
            BadiDateError::CalculationFailed(format!("Birth of the Báb in {year} BE: {birth}"))
        })
    })
}

fn tehran_sunset(date: NaiveDate) -> Result<DateTime<Utc>> {
    Ok(get_sunset(&Some(Coordinates::TEHRAN), Tehran, date)?.with_timezone(&Utc))
}

/// The Gregorian day on which the Badí' day in Ṭihrán that holds `moment`
/// ends. A moment at sunset belongs to the day that begins then.
fn tehran_badi_date(moment: DateTime<Utc>) -> Result<NaiveDate> {
    let date = moment.with_timezone(&Tehran).date_naive();
    if moment < tehran_sunset(date)? {
        Ok(date)
    } else {
        date.succ_opt().ok_or(BadiDateError::DateNotSupported)
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{ayyamiha_days, birth_of_bab, naw_ruz};
    use crate::BadiDateError;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    // "The rule" in docs/design.md: the 2026 equinox comes 1 s after
    // sunset in Ṭihrán, so Naw-Rúz 183 is 21 March.
    #[test]
    fn naw_ruz_183_is_21_march_2026() {
        assert_eq!(naw_ruz(183).unwrap(), day(2026, 3, 21));
    }

    // World Centre table: Naw-Rúz 173 on 20 March 2016.
    #[test]
    fn naw_ruz_173_is_20_march_2016() {
        assert_eq!(naw_ruz(173).unwrap(), day(2016, 3, 20));
    }

    // "Supported range": before 172 BE, Naw-Rúz is 21 March.
    #[test]
    fn naw_ruz_before_172_is_21_march() {
        assert_eq!(naw_ruz(1).unwrap(), day(1844, 3, 21));
        assert_eq!(naw_ruz(171).unwrap(), day(2014, 3, 21));
    }

    // "Supported range": Naw-Rúz 1156 ends 1155 BE and still computes;
    // nothing after it does.
    #[test]
    fn naw_ruz_range() {
        assert!(naw_ruz(1156).is_ok());
        assert!(matches!(
            naw_ruz(1157),
            Err(BadiDateError::DateNotSupported)
        ));
        assert!(matches!(naw_ruz(0), Err(BadiDateError::DateNotSupported)));
    }

    // Ayyám-i-Há fills the days up to the next Naw-Rúz. World Centre
    // table: 4 days in 173 BE, 5 in 174 BE; 171 BE ends at Naw-Rúz 172 on
    // 21 March 2015 (4 days, February 2015 has 28). 168 BE has February
    // 2012 (5 days).
    #[test]
    fn ayyamiha_days_follow_the_next_naw_ruz() {
        assert_eq!(ayyamiha_days(173).unwrap(), 4);
        assert_eq!(ayyamiha_days(174).unwrap(), 5);
        assert_eq!(ayyamiha_days(171).unwrap(), 4);
        assert_eq!(ayyamiha_days(170).unwrap(), 4);
        assert_eq!(ayyamiha_days(168).unwrap(), 5);
        assert!(ayyamiha_days(1155).is_ok());
        assert!(matches!(
            ayyamiha_days(1156),
            Err(BadiDateError::DateNotSupported)
        ));
    }

    // World Centre table: the Birth of the Báb on 21 October 2017 (174 BE)
    // and 12 November 2034 (191 BE; a new moon during Naw-Rúz is not counted).
    #[test]
    fn birth_of_bab_from_the_eighth_new_moon() {
        let day_of_year = |naw_ruz: NaiveDate, date: NaiveDate| {
            u16::try_from((date - naw_ruz).num_days() + 1).unwrap()
        };
        assert_eq!(
            birth_of_bab(174).unwrap(),
            day_of_year(day(2017, 3, 20), day(2017, 10, 21))
        );
        assert_eq!(
            birth_of_bab(191).unwrap(),
            day_of_year(day(2034, 3, 20), day(2034, 11, 12))
        );
    }

    // "Supported range": before 172 BE, 20 October.
    #[test]
    fn birth_of_bab_before_172_is_20_october() {
        assert_eq!(birth_of_bab(171).unwrap(), 214);
    }
}
