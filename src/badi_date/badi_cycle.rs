use crate::{BadiDateError, LAST_YEAR_SUPPORTED, YearName, badi_year::check_year};

/// Years in a Váḥid, and Váḥids in a Kull-i-S͟hay’.
const NINETEEN: u16 = 19;

/// A year's place in the cycles: its Kull-i-S͟hay’, its Váḥid within the
/// Kull-i-S͟hay’, and its named year within the Váḥid ("Weekday and Váḥid"
/// in `docs/design.md`). 183 BE is Javáb, year 12 of Váḥid 10 of
/// Kull-i-S͟hay’ 1.
///
/// Cycles sort in year order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BadiCycle {
    kull_i_shay: u8,
    vahid: u8,
    year_in_vahid: YearName,
}

impl BadiCycle {
    /// The cycle from its three parts. Returns
    /// [`BadiDateError::VahidInvalid`] for a Váḥid outside 1–19, and
    /// [`BadiDateError::DateNotSupported`] if the year is outside the
    /// supported range.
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

    /// The cycle of a Badí‘ year. Returns
    /// [`BadiDateError::DateNotSupported`] outside the supported years.
    pub fn from_year(year: u16) -> Result<Self, BadiDateError> {
        check_year(year, LAST_YEAR_SUPPORTED)?;
        Ok(Self::of_year(year))
    }

    /// The cycle of a year already checked to be supported. All three
    /// numbers are worked out here; each getter on `BadiDateLike` reads one,
    /// and the optimizer drops the work for the others.
    #[inline]
    pub(crate) const fn of_year(year: u16) -> Self {
        let years_before = year.saturating_sub(1);
        let vahids_before = years_before / NINETEEN;
        Self {
            kull_i_shay: (vahids_before / NINETEEN + 1) as u8,
            vahid: (vahids_before % NINETEEN + 1) as u8,
            // years_before % 19 + 1 is always 1–19, so the fallback is
            // never reached.
            year_in_vahid: match YearName::from_repr((years_before % NINETEEN + 1) as u8) {
                Some(name) => name,
                None => YearName::Vahid,
            },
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
