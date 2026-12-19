use std::collections::BTreeSet;

use crate::{
    BadiCycle, BadiDateError, BadiMonth, BadiWeekday, BahaiEvent, BahaiHolyDay, DayChangeAction,
    LAST_YEAR_CONFIRMED, LAST_YEAR_SUPPORTED, NaiveBadiDate, YearName,
    badi_date::{
        badi_date_ops::{next_year, previous_year},
        util::month_and_day_from_doy,
    },
    badi_year::{days_before_year, year_and_day_of_year},
};

/// The methods shared by [`NaiveBadiDate`],
/// [`NaiveBadiDateTime`][`crate::NaiveBadiDateTime`] and
/// [`BadiDateTime`][`crate::BadiDateTime`], like chrono's `Datelike`
/// ("Types" in `docs/design.md`): the parts of the date, Feasts, Holy Days,
/// events, and moves to another date.
///
/// A move on a `NaiveBadiDateTime` keeps the clock time. A move on a
/// `BadiDateTime` keeps the `Location` and the share of the day, so it
/// lands on the new date, unless that date never happens at the location
/// ([`BadiDateError::DateNeverHappens`]; "Arithmetic" in `docs/design.md`).
/// Each move returns [`BadiDateError::DateNotSupported`] if the result
/// would fall outside the supported years.
pub trait BadiDateLike: Clone {
    /// The Badí‘ date.
    fn date(&self) -> NaiveBadiDate;

    /// The same value on another Badí‘ date.
    fn with_date(&self, date: NaiveBadiDate) -> Result<Self, BadiDateError>;

    /// The Bahá’í Era/Badi year [1 - 1155 supported] (year 1 starts 21 March 1844)
    fn year(&self) -> u16 {
        self.date().year
    }

    /// The Badi month [1 - 19] or Ayyám-i-Há
    fn month(&self) -> BadiMonth {
        self.date().month
    }

    /// The Badi day [1 - min(19, Ayyám-i-Há days for the year)]
    fn day(&self) -> u16 {
        self.date().day
    }

    /// The day of the current year (starting with 1 on Naw-Rúz)
    fn day_of_year(&self) -> u16 {
        self.date().day_of_year
    }

    /// The weekday: that of the Gregorian day the date ends on, Jalál
    /// (Saturday) … Istiqlál (Friday)
    fn weekday(&self) -> BadiWeekday {
        self.date().weekday
    }

    /// The year's place in the cycles: Kull-i-S͟hay’, Váḥid and year in the
    /// Váḥid
    fn cycle(&self) -> BadiCycle {
        BadiCycle::of_year(self.year())
    }

    /// The Kull-i-S͟hay’ (361 years), from 1
    fn kull_i_shay(&self) -> u8 {
        self.cycle().kull_i_shay()
    }

    /// The Váḥid (19 years) within the Kull-i-S͟hay’ [1 - 19]
    fn vahid(&self) -> u8 {
        self.cycle().vahid()
    }

    /// The named year within the Váḥid, Alif … Váḥid
    fn year_in_vahid(&self) -> YearName {
        self.cycle().year_in_vahid()
    }

    /// Whether the World Centre has published the dates of this year
    /// (up to 221 BE). Later years are calculated by the same rules and are
    /// unconfirmed.
    fn is_confirmed(&self) -> bool {
        self.year() <= LAST_YEAR_CONFIRMED
    }

    /// Whether the current date is a Feast day
    fn is_feast(&self) -> bool {
        self.day() == 1 && self.month() != BadiMonth::AyyamIHa
    }

    /// Whether work is suspended on this date: one of the nine Holy Days
    /// ([`BahaiHolyDay::work_suspended`][`crate::BahaiHolyDay::work_suspended`])
    fn is_work_suspended(&self) -> bool {
        self.holy_day()
            .is_some_and(|holy_day| holy_day.work_suspended())
    }

    /// Returns a copy with the given `year` (checks input for validity)
    fn with_year(&self, year: u16) -> Result<Self, BadiDateError> {
        self.with_ymd(year, self.month(), self.day())
    }

    /// Returns a copy with the given `month` (checks input for validity)
    fn with_month(&self, month: BadiMonth) -> Result<Self, BadiDateError> {
        self.with_ymd(self.year(), month, self.day())
    }

    /// Returns a copy with the given `day` (checks input for validity)
    fn with_day(&self, day: u16) -> Result<Self, BadiDateError> {
        self.with_ymd(self.year(), self.month(), day)
    }

    /// Returns a copy with the given `year`, `month`, and `day` (checks input for validity)
    fn with_ymd(&self, year: u16, month: BadiMonth, day: u16) -> Result<Self, BadiDateError> {
        self.with_date(NaiveBadiDate::new(year, month, day)?)
    }

    /// Returns a copy with the given `year` and **1-based** `day_of_year` (checks input for validity)
    fn with_year_and_doy(&self, year: u16, day_of_year: u16) -> Result<Self, BadiDateError> {
        let (month, day) = month_and_day_from_doy(year, day_of_year)?;
        self.with_ymd(year, month, day)
    }

    /// The next Feast (day 1 of the next [`BadiMonth`]; **skips** [`BadiMonth::AyyamIHa`])
    fn next_feast(&self) -> Result<Self, BadiDateError> {
        self.add_months(1, DayChangeAction::FirstInMonth, true)
    }

    /// The previous Feast (day 1 of [`BadiMonth::Month`] -- `self.month` is kept if `self.day` > 1), **skips** [`BadiMonth::AyyamIHa`])
    /// If `self.day` == 1, returns the previous month's Feast.
    fn previous_feast(&self) -> Result<Self, BadiDateError> {
        if self.is_feast() || self.month() == BadiMonth::AyyamIHa {
            self.add_months(-1, DayChangeAction::FirstInMonth, true)
        } else {
            self.with_day(1)
        }
    }

    /// The previous Feast (day 1 of [`BadiMonth::Month`] -- `self.month` is kept if `self.day` > 1), **skips** [`BadiMonth::AyyamIHa`])
    /// If `self.day` == 1, returns `self`.
    fn previous_or_current_feast(&self) -> Result<Self, BadiDateError> {
        if self.is_feast() {
            Ok(self.clone())
        } else {
            self.previous_feast()
        }
    }

    /// The next Naw-Rúz (day 1 of `BadiMonth::Baha` of the next `year`)
    fn next_naw_ruz(&self) -> Result<Self, BadiDateError> {
        self.with_ymd(next_year(self.year())?, BadiMonth::Baha, 1)
    }

    /// The previous Naw-Rúz (day 1 of `BadiMonth::Baha` -- `self.year` is kept if `self` > current Naw-Rúz)
    fn previous_naw_ruz(&self) -> Result<Self, BadiDateError> {
        let year = if self.day_of_year() > 1 {
            self.year()
        } else {
            previous_year(self.year())?
        };
        self.with_ymd(year, BadiMonth::Baha, 1)
    }

    /// Returns a copy with number of days added (subtracted if negative) (increments `month` and `year` accordingly; **includes** [`BadiMonth::AyyamIHa`])
    fn add_days(&self, days: i32) -> Result<Self, BadiDateError> {
        let count =
            days_before_year(self.year())? + i64::from(self.day_of_year()) - 1 + i64::from(days);
        let (year, day_of_year) = year_and_day_of_year(count)?;
        self.with_year_and_doy(year, day_of_year)
    }

    /// Add (subtract if months negative) number of `months`
    /// * `day_change_action` - determines the resulting day (see [`DayChangeAction`])
    /// * `skip_ayyamiha` - whether to skip over the "month" of Ayyám-i-Há
    fn add_months(
        &self,
        months: i32,
        day_change_action: DayChangeAction,
        skip_ayyamiha: bool,
    ) -> Result<Self, BadiDateError> {
        if months == 0 {
            return Ok(self.clone());
        }
        // Count months from the start of 0 BE: 20 a year (Ayyám-i-Há is the
        // 19th), or 19 when skipping it. Skipping from Ayyám-i-Há, it counts
        // as Mulk going forward and as ‘Alá’ going back.
        let per_year: i64 = if skip_ayyamiha { 19 } else { 20 };
        let index: i64 = match self.month() {
            BadiMonth::AyyamIHa if skip_ayyamiha && months > 0 => 17,
            BadiMonth::AyyamIHa => 18,
            BadiMonth::Ala => per_year - 1,
            month => i64::from(month.number()) - 1,
        };
        let count = i64::from(self.year()) * per_year + index + i64::from(months);
        let year = u16::try_from(count.div_euclid(per_year))
            .ok()
            .filter(|year| (1..=LAST_YEAR_SUPPORTED).contains(year))
            .ok_or(BadiDateError::DateNotSupported)?;
        let month = match count.rem_euclid(per_year) {
            index if index < 18 => BadiMonth::try_from(index as u8 + 1)?,
            18 if !skip_ayyamiha => BadiMonth::AyyamIHa,
            _ => BadiMonth::Ala,
        };
        let length = month.number_of_days(year)?;
        let day = match day_change_action {
            DayChangeAction::Keep => self.day().min(length),
            DayChangeAction::FirstInMonth => 1,
            DayChangeAction::LastInMonth => length,
        };
        self.with_ymd(year, month, day)
    }

    /// Add (subtract if negative) a number of `years`, keeping the month and
    /// day. 5 Ayyám-i-Há becomes 4 Ayyám-i-Há in a year that has 4.
    fn add_years(&self, years: i32) -> Result<Self, BadiDateError> {
        let year = u16::try_from(i64::from(self.year()) + i64::from(years))
            .ok()
            .filter(|year| (1..=LAST_YEAR_SUPPORTED).contains(year))
            .ok_or(BadiDateError::DateNotSupported)?;
        let month = self.month();
        let day = self.day().min(month.number_of_days(year)?);
        self.with_ymd(year, month, day)
    }

    /// Convenience method to goto next Badi month
    fn next_month(&self, skip_ayyamiha: bool) -> Result<Self, BadiDateError> {
        self.add_months(1, DayChangeAction::Keep, skip_ayyamiha)
    }

    /// Convenience method to goto previous Badi month
    fn previous_month(&self, skip_ayyamiha: bool) -> Result<Self, BadiDateError> {
        self.add_months(-1, DayChangeAction::Keep, skip_ayyamiha)
    }

    /// Convenience method to goto next Badi day
    fn next_day(&self) -> Result<Self, BadiDateError> {
        self.add_days(1)
    }

    /// Convenience method to goto previous Badi day
    fn previous_day(&self) -> Result<Self, BadiDateError> {
        self.add_days(-1)
    }

    /// Gets the holy day for `self.day` if it is a holy day
    fn holy_day(&self) -> Option<BahaiHolyDay> {
        let self_doy = self.day_of_year();
        BahaiHolyDay::map_holy_days(self.year())
            .ok()?
            .into_iter()
            .find(|(doy, _)| *doy == self_doy)
            .map(|(_, holy_day)| holy_day)
    }

    /// Gets the next holy day, if within the supported date range
    fn next_holy_day(&self) -> Result<Self, BadiDateError> {
        for year in [Some(self.year()), self.year().checked_add(1)]
            .into_iter()
            .flatten()
        {
            let after_day = if year == self.year() {
                self.day_of_year()
            } else {
                0
            };
            if let Some((day_of_year, _holy_day)) = BahaiHolyDay::map_holy_days(year)?
                .into_iter()
                .find(|(day_of_year, _)| *day_of_year > after_day)
            {
                return self.with_year_and_doy(year, day_of_year);
            }
        }
        Err(BadiDateError::DateNotSupported)
    }

    /// Gets the previous holy day, if within the supported date range
    fn previous_holy_day(&self) -> Result<Self, BadiDateError> {
        for year in [Some(self.year()), self.year().checked_sub(1)]
            .into_iter()
            .flatten()
        {
            let before_day = if year == self.year() {
                self.day_of_year()
            } else {
                366
            };
            if let Some((day_of_year, _holy_day)) = BahaiHolyDay::map_holy_days(year)?
                .into_iter()
                .rfind(|(day_of_year, _)| *day_of_year < before_day)
            {
                return self.with_year_and_doy(year, day_of_year);
            }
        }
        Err(BadiDateError::DateNotSupported)
    }

    /// Gets the event(s) for `self.day` if there is one
    fn events(&self) -> Option<BTreeSet<BahaiEvent>> {
        let mut events: BTreeSet<BahaiEvent> = BTreeSet::new();
        if let Some(holy_day) = self.holy_day() {
            events.insert(BahaiEvent::HolyDay(holy_day));
        }
        match self.month() {
            BadiMonth::AyyamIHa => {
                events.insert(BahaiEvent::AyyamIHa);
            }
            month => {
                if self.day() == 1 {
                    events.insert(BahaiEvent::Feast);
                }
                if month == BadiMonth::Ala {
                    events.insert(BahaiEvent::Fast);
                }
            }
        };
        if events.is_empty() {
            None
        } else {
            Some(events)
        }
    }

    /// Gets the next day with Bahá’í event(s) and the event(s) on that day.
    fn next_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), BadiDateError> {
        // The search runs on the date alone; only the day found is moved to.
        let mut next_day = self.date().add_days(1)?;
        for _ in 0..2 {
            let year = next_day.year();
            let events = BahaiEvent::events_for_year(year)?.split_off(&next_day.day_of_year());
            if let Some((doy, events)) = events.first_key_value() {
                return Ok((self.with_year_and_doy(year, *doy)?, events.clone()));
            }
            next_day = next_day.next_naw_ruz()?;
        }
        Err(BadiDateError::DateNotSupported)
    }

    /// Gets the previous day with Bahá’í event(s) and the event(s) on that day.
    fn previous_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), BadiDateError> {
        // The search runs on the date alone; only the day found is moved to.
        let mut prev_day = self.date().add_days(-1)?;
        for _ in 0..2 {
            let year = prev_day.year();
            let mut events = BahaiEvent::events_for_year(year)?;
            events.split_off(&prev_day.day_of_year().saturating_add(1));
            if let Some((doy, events)) = events.last_key_value() {
                return Ok((self.with_year_and_doy(year, *doy)?, events.clone()));
            }
            prev_day = prev_day.with_year_and_doy(year, 1)?.add_days(-1)?;
        }
        Err(BadiDateError::DateNotSupported)
    }
}

#[cfg(test)]
mod tests {
    use crate::{BadiDateLike, BadiMonth, BahaiHolyDay, NaiveBadiDate};

    #[test]
    fn test_is_feast() {
        let badi = NaiveBadiDate::new(181, BadiMonth::Ala, 2).unwrap();
        assert!(!badi.is_feast());

        let badi = NaiveBadiDate::new(181, BadiMonth::Ala, 1).unwrap();
        assert!(badi.is_feast());

        let badi = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 1).unwrap();
        assert!(!badi.is_feast());
    }

    #[test]
    fn next_and_previous_holy_day() {
        // 2 Nur 181 B.E. / 5 June 2024
        let badi = NaiveBadiDate::new(181, BadiMonth::Nur, 2).unwrap();
        let next_holy_day: NaiveBadiDate = badi.next_holy_day().unwrap();
        assert_eq!(
            next_holy_day,
            // Martyrdom of the Báb
            NaiveBadiDate::new(181, BadiMonth::Rahmat, 17).unwrap(),
        );
        assert_eq!(
            next_holy_day.holy_day(),
            Some(BahaiHolyDay::MartyrdomOfTheBab)
        );
        assert!(next_holy_day.holy_day().unwrap().work_suspended());
        let next_holy_day: NaiveBadiDate = next_holy_day.next_holy_day().unwrap();
        assert_eq!(
            next_holy_day,
            // Birth of the Báb
            NaiveBadiDate::new(181, BadiMonth::Ilm, 19).unwrap(),
        );
        assert_eq!(next_holy_day.holy_day(), Some(BahaiHolyDay::BirthOfTheBab));
        let next_holy_day: NaiveBadiDate = next_holy_day.next_holy_day().unwrap();
        assert_eq!(
            next_holy_day,
            // Birth of Bahá’u’lláh
            NaiveBadiDate::new(181, BadiMonth::Qudrat, 1).unwrap(),
        );
        assert_eq!(
            next_holy_day.holy_day(),
            Some(BahaiHolyDay::BirthOfBahaullah)
        );
        let next_day = next_holy_day.next_day().unwrap();
        assert_eq!(next_day.holy_day(), None);
        let next_holy_day: NaiveBadiDate = next_holy_day
            .next_holy_day()
            .unwrap()
            .next_holy_day()
            .unwrap();
        assert_eq!(
            next_holy_day,
            // Ascension of ‘Abdu’l-Bahá
            NaiveBadiDate::new(181, BadiMonth::Qawl, 6).unwrap(),
        );
        let prev_holy_day = badi.previous_holy_day().unwrap();
        assert_eq!(
            prev_holy_day,
            // Ascension of Bahá’u’lláh
            NaiveBadiDate::new(181, BadiMonth::Azamat, 13).unwrap(),
        );
        let prev_holy_day = prev_holy_day.previous_holy_day().unwrap();
        assert_eq!(
            prev_holy_day,
            // Declaration of the Báb
            NaiveBadiDate::new(181, BadiMonth::Azamat, 8).unwrap(),
        );

        let badi = NaiveBadiDate::new(181, BadiMonth::AyyamIHa, 2).unwrap();
        let next_holy_day: NaiveBadiDate = badi.next_holy_day().unwrap();
        assert_eq!(
            next_holy_day,
            // Naw-Rúz
            NaiveBadiDate::new(182, BadiMonth::Baha, 1).unwrap(),
        );
        assert_eq!(next_holy_day.holy_day(), Some(BahaiHolyDay::NawRuz),);

        let previous_holy_day: NaiveBadiDate = next_holy_day.previous_holy_day().unwrap();
        assert_eq!(
            previous_holy_day,
            // Ascension of ‘Abdu’l-Bahá
            NaiveBadiDate::new(181, BadiMonth::Qawl, 6).unwrap(),
        );
        assert_eq!(
            previous_holy_day.holy_day(),
            Some(BahaiHolyDay::AscensionOfAbdulBaha),
        );
        assert!(!previous_holy_day.holy_day().unwrap().work_suspended(),);
    }
}
