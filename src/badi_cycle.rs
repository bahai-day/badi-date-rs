use crate::{
    BadiDateError, YearName,
    badi_year::{LAST_YEAR_SUPPORTED, check_year},
};

/// The number 19 has special significance in the Bahá’í Faith and in the Badí‘ calendar:
/// 19 months of 19 days each, 19 years per Váḥid, 19 Váḥids in a Kull-i-S͟hay’, and
/// other non-calendar roles ([Bahaipedia: Nineteen](https://bahaipedia.org/Nineteen)).
const NINETEEN: u16 = 19;

/// A Badí‘ year's position in the calendar's nested cycles:
///
/// - **Kull-i-S͟hay’** (`1..`): a 361-year cycle (19 Váḥids)
/// - **Váḥid** (`1..=19`): a 19-year cycle within a Kull-i-S͟hay’
/// - **Year in Váḥid** ([`YearName`]): one of the 19 named years (`Alif` to `Váḥid`)
///
/// For example, 183 BE is `Javáb` (year 12) of Váḥid 10 of Kull-i-S͟hay’ 1.
/// Values are ordered chronologically.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BadiCycle {
    kull_i_shay: u8,
    vahid: u8,
    year_in_vahid: YearName,
}

impl BadiCycle {
    /// Creates a `BadiCycle` from its Kull-i-S͟hay’, Váḥid (`1..=19`), and
    /// named year within the Váḥid.
    ///
    /// # Errors
    ///
    /// - [`BadiDateError::VahidInvalid`] if `vahid` is outside `1..=19`.
    /// - [`BadiDateError::DateNotSupported`] if the resulting year is outside
    ///   1–1155 BE.
    pub fn new(kull_i_shay: u8, vahid: u8, year_in_vahid: YearName) -> Result<Self, BadiDateError> {
        if !(1..=NINETEEN).contains(&u16::from(vahid)) {
            return Err(BadiDateError::VahidInvalid(vahid));
        }
        let cycle = Self {
            kull_i_shay,
            vahid,
            year_in_vahid,
        };
        if kull_i_shay == 0 || cycle.years_before_kull_i_shay() > u32::from(LAST_YEAR_SUPPORTED) {
            return Err(BadiDateError::DateNotSupported);
        }
        check_year(cycle.year(), LAST_YEAR_SUPPORTED)?;
        Ok(cycle)
    }

    /// Computes the cycle position for a Badí‘ year (`1..=1155`).
    ///
    /// # Errors
    ///
    /// Returns [`BadiDateError::DateNotSupported`] if `year` is outside 1–1155 BE.
    pub fn from_year(year: u16) -> Result<Self, BadiDateError> {
        check_year(year, LAST_YEAR_SUPPORTED)?;
        Ok(Self::for_supported_year(year))
    }

    /// The cycle of a year already checked to be supported. All three
    /// numbers are worked out here; each getter on `BadiDateLike` reads one,
    /// and the optimizer drops the work for the others.
    #[inline]
    pub(crate) const fn for_supported_year(year: u16) -> Self {
        let years_before = year.saturating_sub(1);
        let vahids_before = years_before / NINETEEN;
        Self {
            kull_i_shay: (vahids_before / NINETEEN + 1) as u8,
            vahid: (vahids_before % NINETEEN + 1) as u8,
            // 0–18, so always one of the nineteen.
            year_in_vahid: YearName::ALL[(years_before % NINETEEN) as usize],
        }
    }

    /// The years before this one's Kull-i-S͟hay’ starts.
    const fn years_before_kull_i_shay(&self) -> u32 {
        (self.kull_i_shay as u32 - 1) * (NINETEEN * NINETEEN) as u32
    }

    /// The Badí‘ year.
    pub const fn year(&self) -> u16 {
        (self.years_before_kull_i_shay()
            + (self.vahid as u32 - 1) * NINETEEN as u32
            + self.year_in_vahid.number() as u32) as u16
    }

    /// The Kull-i-S͟hay’ (361 years), from 1.
    pub const fn kull_i_shay(&self) -> u8 {
        self.kull_i_shay
    }

    /// The Váḥid (19 years) within the Kull-i-S͟hay’, 1–19.
    pub const fn vahid(&self) -> u8 {
        self.vahid
    }

    /// The named year within the Váḥid; its number, 1–19, is
    /// [`YearName::number`].
    pub const fn year_in_vahid(&self) -> YearName {
        self.year_in_vahid
    }
}

#[cfg(test)]
mod tests {
    //! The Kull-i-S͟hay’, the Váḥid and the named year in the Váḥid.
    //! Expected values from A. Bolhuis, "The First Kull-i-S͟hay’ of the
    //! Bahá’í Era", <https://bahai-library.com/bolhuis_kull_shay>: its table
    //! puts each Gregorian year of Naw-Rúz in a Váḥid (column 1–19) and a
    //! named year of the Váḥid (row 1–19, Alif to Váhid), and says "Nineteen
    //! cycles constitute a period called Kull-i-Shay".

    use crate::{BadiCycle, BadiDate, BadiDateError, BadiDateLike, BadiMonth, YearName};
    use std::assert_matches;

    fn parts(cycle: BadiCycle) -> (u8, u8, YearName) {
        (cycle.kull_i_shay(), cycle.vahid(), cycle.year_in_vahid())
    }

    // Table cells: (Badí‘ year, Gregorian year in the table, Váḥid column, row).
    // The Badí‘ year is the Gregorian year − 1843, as 1844 is year 1.
    const TABLE: [(u16, i32, u8, YearName); 7] = [
        (1, 1844, 1, YearName::Alif),
        (19, 1862, 1, YearName::Vahid),
        (20, 1863, 2, YearName::Alif),
        (172, 2015, 10, YearName::Alif),
        (183, 2026, 10, YearName::Javab),
        (343, 2186, 19, YearName::Alif),
        (361, 2204, 19, YearName::Vahid),
    ];

    // The table's rows, top to bottom.
    #[test]
    fn year_names_in_order() {
        use YearName::*;
        assert_eq!(
            YearName::ALL,
            [
                Alif, Ba, Ab, Dal, Bab, Vav, Abad, Jad, Baha, Hubb, Bahhaj, Javab, Ahad, Vahhab,
                Vidad, Badi, Bahi, Abha, Vahid,
            ]
        );
    }

    #[test]
    fn year_name_numbers() {
        assert_eq!(YearName::Alif.number(), 1);
        assert_eq!(YearName::Javab.number(), 12);
        assert_eq!(YearName::Vahid.number(), 19);
        assert_eq!(YearName::try_from(12).unwrap(), YearName::Javab);
        assert_matches!(
            YearName::try_from(0),
            Err(BadiDateError::YearInVahidInvalid(0))
        );
        assert_matches!(
            YearName::try_from(20),
            Err(BadiDateError::YearInVahidInvalid(20))
        );
        assert_eq!(
            BadiDateError::YearInVahidInvalid(0).to_string(),
            "year 0 of the Váḥid is not in the range 1–19",
        );
    }

    #[test]
    fn years_in_the_table() {
        for (year, gregorian, vahid, name) in TABLE {
            assert_eq!(i32::from(year) + 1843, gregorian);
            let cycle = BadiCycle::from_year(year).unwrap();
            assert_eq!(parts(cycle), (1, vahid, name), "{year} BE");
        }
    }

    // The table ends after 19 Váḥids; the next year starts the second
    // Kull-i-S͟hay’ at Váḥid 1, year Alif.
    #[test]
    fn second_kull_i_shay_starts_again() {
        let cycle = BadiCycle::from_year(362).unwrap();
        assert_eq!(parts(cycle), (2, 1, YearName::Alif));
    }

    // The last supported year, 1155 BE, is 1154 years after year 1:
    // 3 × 361 + 3 × 19 + 14, so Kull-i-S͟hay’ 4, Váḥid 4, year 15 (Vidád).
    #[test]
    fn last_supported_year() {
        assert_eq!(3 * 361 + 3 * 19 + 14, 1154);
        let cycle = BadiCycle::from_year(1155).unwrap();
        assert_eq!(parts(cycle), (4, 4, YearName::Vidad));
    }

    #[test]
    fn back_to_the_year() {
        for (year, _, vahid, name) in TABLE {
            assert_eq!(BadiCycle::new(1, vahid, name).unwrap().year(), year);
        }
        assert_eq!(BadiCycle::new(2, 1, YearName::Alif).unwrap().year(), 362);
        assert_eq!(BadiCycle::new(4, 4, YearName::Vidad).unwrap().year(), 1155);
    }

    #[test]
    fn every_supported_year_goes_there_and_back() {
        for year in 1..=1155 {
            let cycle = BadiCycle::from_year(year).unwrap();
            assert_eq!(cycle.year(), year);
            let (kull_i_shay, vahid, name) = parts(cycle);
            assert_eq!(BadiCycle::new(kull_i_shay, vahid, name).unwrap(), cycle);
        }
    }

    #[test]
    fn cycles_sort_in_year_order() {
        let mut cycles: Vec<BadiCycle> = [361, 20, 1, 362, 19]
            .into_iter()
            .map(|year| BadiCycle::from_year(year).unwrap())
            .collect();
        cycles.sort();
        let years: Vec<u16> = cycles.iter().map(BadiCycle::year).collect();
        assert_eq!(years, [1, 19, 20, 361, 362]);
    }

    #[test]
    fn years_outside_the_supported_range() {
        assert_matches!(
            BadiCycle::from_year(0),
            Err(BadiDateError::DateNotSupported)
        );
        assert_matches!(
            BadiCycle::from_year(1156),
            Err(BadiDateError::DateNotSupported)
        );
        assert_matches!(
            BadiCycle::new(0, 1, YearName::Alif),
            Err(BadiDateError::DateNotSupported)
        );
        // 1156 BE.
        assert_matches!(
            BadiCycle::new(4, 4, YearName::Badi),
            Err(BadiDateError::DateNotSupported)
        );
    }

    #[test]
    fn vahid_outside_1_to_19() {
        assert_matches!(
            BadiCycle::new(1, 0, YearName::Alif),
            Err(BadiDateError::VahidInvalid(0))
        );
        assert_matches!(
            BadiCycle::new(1, 20, YearName::Alif),
            Err(BadiDateError::VahidInvalid(20))
        );
        assert_eq!(
            BadiDateError::VahidInvalid(20).to_string(),
            "Váḥid 20 is not in the range 1–19",
        );
    }

    #[test]
    fn on_a_date() {
        let date = BadiDate::new(183, BadiMonth::Qawl, 5).unwrap();
        assert_eq!(date.kull_i_shay(), 1);
        assert_eq!(date.vahid(), 10);
        assert_eq!(date.year_in_vahid(), YearName::Javab);
        assert_eq!(
            date.cycle(),
            BadiCycle::new(1, 10, YearName::Javab).unwrap()
        );
        let last = BadiDate::new(1155, BadiMonth::Baha, 1).unwrap();
        assert_eq!(parts(last.cycle()), (4, 4, YearName::Vidad));
    }
}
