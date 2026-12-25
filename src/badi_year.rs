//! What changes from one Badí‘ year to the next: the Gregorian day of
//! Naw-Rúz, the days of Ayyám-i-Há, and the day of the Birth of the Báb
//! ("Naw-Rúz and the Twin Holy Birthdays" and "Supported range" in
//! `docs/design.md`).
//!
//! Read from the year table (`src/year_table.rs`), generated from the
//! astronomy by `tools/year-table/`.

use jiff::civil::Date;

use crate::{
    BadiDateError,
    year_table::{BIRTH_OF_BAB_DAY_OF_YEAR, NAW_RUZ_DAY_IN_MARCH},
};

/// The first year set by the Universal House of Justice letter of 10 July
/// 2014; earlier years keep fixed Gregorian dates.
pub(crate) use crate::year_table::FIRST_TABLE_YEAR;

type Result<T> = std::result::Result<T, BadiDateError>;

/// Naw-Rúz of 1 BE was in 1844, so a Badí‘ year's Gregorian year is this
/// plus the year.
const YEAR_ZERO_IN_GREGORIAN: i32 = 1843;

/// The last year in the World Centre table ("Supported range" in `docs/design.md`).
pub(crate) const LAST_YEAR_CONFIRMED: u16 = 221;

/// The last whole year the astronomy reaches ("Supported range" in `docs/design.md`).
pub(crate) const LAST_YEAR_SUPPORTED: u16 = 1155;

/// Day of the year of 20 October, counted from 21 March: before 172 BE the
/// Twin Holy Birthdays kept their Gregorian anniversaries (sources in
/// `docs/sources/README.md`).
const BIRTH_OF_BAB_BEFORE_172: u16 = 214;

/// Day of the year of 12 November, counted from 21 March.
const BIRTH_OF_BAHAULLAH_BEFORE_172: u16 = 237;

/// Ayyám-i-Há comes after 18 months of 19 days, and ‘Alá’ after it.
const DAYS_IN_YEAR_WITHOUT_AYYAMIHA: i64 = 19 * 19;

/// The entry for `year` in a table that starts at `FIRST_TABLE_YEAR`.
const fn table_entry<T: Copy>(table: &[T], year: u16) -> T {
    assert!(
        year >= FIRST_TABLE_YEAR,
        "year table entries are requested only from FIRST_TABLE_YEAR onward"
    );
    let index = (year - FIRST_TABLE_YEAR) as usize;
    assert!(
        index < table.len(),
        "year tables must cover every supported year"
    );
    table[index]
}

/// The day in March on which Naw-Rúz of `year` ends; `year` is 1 to
/// `LAST_YEAR_SUPPORTED + 1`.
const fn naw_ruz_day_in_march(year: u16) -> u8 {
    if year < FIRST_TABLE_YEAR {
        21
    } else {
        table_entry(&NAW_RUZ_DAY_IN_MARCH, year)
    }
}

/// The leap days in the Gregorian years 1 to `year`.
const fn leap_days(year: i64) -> i64 {
    year / 4 - year / 100 + year / 400
}

/// Days from Naw-Rúz 1 BE to Naw-Rúz of `year`, which is 1 to
/// `LAST_YEAR_SUPPORTED + 1`: whole years of 365 days, the leap days between
/// them, and the difference between the two days in March. By arithmetic, as
/// Jiff's date subtraction is not `const`.
pub(crate) const fn days_to_naw_ruz(year: u16) -> i64 {
    let first = YEAR_ZERO_IN_GREGORIAN as i64 + 1;
    let gregorian = YEAR_ZERO_IN_GREGORIAN as i64 + year as i64;
    365 * (gregorian - first) + leap_days(gregorian) - leap_days(first)
        + naw_ruz_day_in_march(year) as i64
        - naw_ruz_day_in_march(1) as i64
}

/// The number of days of Ayyám-i-Há in `year`, which is 1 to
/// `LAST_YEAR_SUPPORTED`: those left before the next Naw-Rúz, as the
/// Kitáb-i-Aqdas, ¶16, sets them (quotes: `docs/sources/README.md`).
pub(crate) const fn ayyamiha_days_in(year: u16) -> u16 {
    let days = days_to_naw_ruz(year + 1) - days_to_naw_ruz(year) - DAYS_IN_YEAR_WITHOUT_AYYAMIHA;
    assert!(
        days == 4 || days == 5,
        "the year table must give 4 or 5 days of Ayyám-i-Há"
    );
    days as u16
}

pub(crate) fn check_year(year: u16, last: u16) -> Result<()> {
    if (1..=last).contains(&year) {
        Ok(())
    } else {
        Err(BadiDateError::DateNotSupported)
    }
}

/// The Gregorian day on which Naw-Rúz of `year` ends; it begins at sunset
/// the evening before. Up to 1156 BE, whose Naw-Rúz ends the last supported
/// year; other years return [`BadiDateError::DateNotSupported`].
pub(crate) fn naw_ruz(year: u16) -> Result<Date> {
    check_year(year, LAST_YEAR_SUPPORTED + 1)?;
    Ok(Date::new(
        (YEAR_ZERO_IN_GREGORIAN + i32::from(year)) as i16,
        3,
        naw_ruz_day_in_march(year) as i8,
    )
    .expect("the year table must contain valid dates in March"))
}

/// The last supported Gregorian day, on which 19 ‘Alá’ of the last supported
/// year ends.
pub(crate) fn last_day() -> Result<Date> {
    naw_ruz(LAST_YEAR_SUPPORTED + 1)?
        .yesterday()
        .map_err(BadiDateError::from_jiff_range)
}

/// [`ayyamiha_days_in`] for any `year`.
/// [`BadiDateError::DateNotSupported`] outside the supported years.
pub(crate) fn ayyamiha_days(year: u16) -> Result<u16> {
    check_year(year, LAST_YEAR_SUPPORTED)?;
    Ok(ayyamiha_days_in(year))
}

/// The day of the year of the Birth of the Báb: the day after the Badí‘ day,
/// in Ṭihrán, of the eighth new moon after Naw-Rúz ends.
pub(crate) fn birth_of_bab(year: u16) -> Result<u16> {
    check_year(year, LAST_YEAR_SUPPORTED)?;
    if year < FIRST_TABLE_YEAR {
        return Ok(BIRTH_OF_BAB_BEFORE_172);
    }
    Ok(table_entry(&BIRTH_OF_BAB_DAY_OF_YEAR, year))
}

/// The day of the year of the Birth of Bahá’u’lláh: the day after the Birth
/// of the Báb.
pub(crate) fn birth_of_bahaullah(year: u16) -> Result<u16> {
    let birth_of_bab = birth_of_bab(year)?;
    if year < FIRST_TABLE_YEAR {
        return Ok(BIRTH_OF_BAHAULLAH_BEFORE_172);
    }
    Ok(birth_of_bab + 1)
}

/// [`days_to_naw_ruz`] for any `year`. [`BadiDateError::DateNotSupported`]
/// outside 1 to `LAST_YEAR_SUPPORTED + 1`.
pub(crate) fn days_before_year(year: u16) -> Result<i64> {
    check_year(year, LAST_YEAR_SUPPORTED + 1)?;
    Ok(days_to_naw_ruz(year))
}

/// The year and day of the year (Naw-Rúz is day 1) of the day `days` after
/// Naw-Rúz 1 BE.
pub(crate) fn year_and_day_of_year(days: i64) -> Result<(u16, u16)> {
    if days < 0 || days >= days_before_year(LAST_YEAR_SUPPORTED + 1)? {
        return Err(BadiDateError::DateNotSupported);
    }
    // Years average 365.2425 days, and Naw-Rúz never falls after 21 March,
    // so the guess is never past the year (`the_year_guess_is_never_too_high`
    // checks every day); the loop walks forward to it.
    let guess = (days * 10_000 / 3_652_425 + 1).clamp(1, i64::from(LAST_YEAR_SUPPORTED));
    let mut year = u16::try_from(guess).expect("the checked day count gives a supported year");
    while days_before_year(year + 1)? <= days {
        year += 1;
    }
    let day_of_year = u16::try_from(days - days_before_year(year)? + 1)
        .expect("a day within a Badí‘ year fits in u16");
    Ok((year, day_of_year))
}

#[cfg(test)]
mod tests {
    use crate::test_support::DateTestExt as _;
    use jiff::civil::Date;

    use super::{ayyamiha_days, birth_of_bab, naw_ruz};
    use crate::BadiDateError;

    fn day(year: i32, month: u32, day: u32) -> Date {
        Date::from_ymd_opt(year, month, day).unwrap()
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
        let day_of_year =
            |naw_ruz: Date, date: Date| u16::try_from((date - naw_ruz).get_days() + 1).unwrap();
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

    // "How the crate computes them": one entry per year for 172–1155 BE,
    // and Naw-Rúz 1156 too.
    #[test]
    fn year_table_covers_the_supported_range() {
        use super::LAST_YEAR_SUPPORTED;
        use crate::year_table::{BIRTH_OF_BAB_DAY_OF_YEAR, FIRST_TABLE_YEAR, NAW_RUZ_DAY_IN_MARCH};
        assert_eq!(FIRST_TABLE_YEAR, 172);
        let years = usize::from(LAST_YEAR_SUPPORTED - FIRST_TABLE_YEAR + 1);
        assert_eq!(BIRTH_OF_BAB_DAY_OF_YEAR.len(), years);
        assert_eq!(NAW_RUZ_DAY_IN_MARCH.len(), years + 1);
    }

    // `year_and_day_of_year` guesses the year as days / 365.2425 + 1 and
    // corrects it. The guess is never past the year: Naw-Rúz never falls
    // after 21 March, so the days before a year never run ahead of the
    // Gregorian average. Every day of the supported range, with the year
    // found by counting.
    #[test]
    fn the_year_guess_is_never_too_high() {
        use super::{LAST_YEAR_SUPPORTED, days_before_year};
        let last = days_before_year(LAST_YEAR_SUPPORTED + 1).unwrap();
        let mut year = 1;
        for days in 0..last {
            while days_before_year(year + 1).unwrap() <= days {
                year += 1;
            }
            let guess = days * 10_000 / 3_652_425 + 1;
            assert!(
                guess <= i64::from(year),
                "{days}: guess {guess}, year {year}"
            );
        }
    }

    // Every supported year has 4 or 5 days of Ayyám-i-Há, read from the
    // table at once.
    #[test]
    fn every_year_reads_quickly() {
        let start = std::time::Instant::now();
        for year in 1..=super::LAST_YEAR_SUPPORTED {
            assert!(matches!(ayyamiha_days(year), Ok(4 | 5)), "{year}");
            assert!(birth_of_bab(year).is_ok(), "{year}");
        }
        assert!(start.elapsed().as_millis() < 100, "{:?}", start.elapsed());
    }
}
