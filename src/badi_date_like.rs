use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    BadiCycle, BadiDateError, BadiMonth, BadiWeekday, BahaiEvent, BahaiHolyDay, NaiveBadiDate,
    YearName,
    badi_year::{LAST_YEAR_CONFIRMED, LAST_YEAR_SUPPORTED, days_before_year, year_and_day_of_year},
};

#[cfg(test)]
mod tests;

/// The day a move by months lands on in the new month
/// ([`BadiDateLike::add_months`]).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum DayChangeAction {
    /// The same day, or the new month's last if it has fewer days: 19 Mulk
    /// moved on to Ayyám-i-Há lands on its last day, the 4th or 5th.
    #[default]
    Keep,
    /// The new month's first day.
    FirstInMonth,
    /// The new month's last day.
    LastInMonth,
}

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

    /// The year of the Bahá’í Era (BE), 1–1155: 1 BE begins with the
    /// Naw-Rúz that ends on 21 March 1844.
    fn year(&self) -> u16 {
        self.date().year()
    }

    /// The month, or Ayyám-i-Há.
    fn month(&self) -> BadiMonth {
        self.date().month()
    }

    /// The day of the month, 1–19; in Ayyám-i-Há, 1–4 or 1–5.
    fn day(&self) -> u16 {
        self.date().day()
    }

    /// The day of the year, from 1 on Naw-Rúz.
    fn day_of_year(&self) -> u16 {
        self.date().day_of_year()
    }

    /// The weekday: that of the Gregorian day the date ends on, Jalál
    /// (Saturday) … Istiqlál (Friday).
    fn weekday(&self) -> BadiWeekday {
        self.date().weekday()
    }

    /// The year's place in the cycles: Kull-i-S͟hay’, Váḥid and year in the
    /// Váḥid.
    fn cycle(&self) -> BadiCycle {
        BadiCycle::for_supported_year(self.year())
    }

    /// The Kull-i-S͟hay’ (361 years), from 1.
    fn kull_i_shay(&self) -> u8 {
        self.cycle().kull_i_shay()
    }

    /// The Váḥid (19 years) within the Kull-i-S͟hay’, 1–19.
    fn vahid(&self) -> u8 {
        self.cycle().vahid()
    }

    /// The named year within the Váḥid, Alif … Váḥid.
    fn year_in_vahid(&self) -> YearName {
        self.cycle().year_in_vahid()
    }

    /// Whether the World Centre has published the dates of this year
    /// (up to 221 BE). Later years are calculated by the same rules and are
    /// unconfirmed.
    fn is_confirmed(&self) -> bool {
        self.year() <= LAST_YEAR_CONFIRMED
    }

    /// Whether the date is a Feast: the first day of a month (Ayyám-i-Há has
    /// none).
    fn is_feast(&self) -> bool {
        self.day() == 1 && self.month() != BadiMonth::AyyamIHa
    }

    /// Whether work is suspended on this date: one of the nine Holy Days
    /// ([`BahaiHolyDay::work_suspended`][`crate::BahaiHolyDay::work_suspended`]).
    fn is_work_suspended(&self) -> bool {
        self.holy_day()
            .is_some_and(|holy_day| holy_day.work_suspended())
    }

    /// The same month and day in `year`. An error if that date does not
    /// exist, such as 5 Ayyám-i-Há in a year with 4.
    fn with_year(&self, year: u16) -> Result<Self, BadiDateError> {
        self.with_ymd(year, self.month(), self.day())
    }

    /// The same year and day in `month`. An error if that date does not
    /// exist, such as 19 Ayyám-i-Há.
    fn with_month(&self, month: BadiMonth) -> Result<Self, BadiDateError> {
        self.with_ymd(self.year(), month, self.day())
    }

    /// The same year and month on `day`. An error if the month has no such
    /// day.
    fn with_day(&self, day: u16) -> Result<Self, BadiDateError> {
        self.with_ymd(self.year(), self.month(), day)
    }

    /// The date `year`, `month`, `day`, checked as by
    /// [`NaiveBadiDate::new`].
    fn with_ymd(&self, year: u16, month: BadiMonth, day: u16) -> Result<Self, BadiDateError> {
        self.with_date(NaiveBadiDate::new(year, month, day)?)
    }

    /// The date from its year and day of the year (Naw-Rúz is 1), checked
    /// as by [`NaiveBadiDate::from_yo`].
    fn with_yo(&self, year: u16, day_of_year: u16) -> Result<Self, BadiDateError> {
        self.with_date(NaiveBadiDate::from_yo(year, day_of_year)?)
    }

    /// The next Feast: the first day of the next month, passing over
    /// Ayyám-i-Há.
    fn next_feast(&self) -> Result<Self, BadiDateError> {
        self.add_months(1, DayChangeAction::FirstInMonth, true)
    }

    /// The previous Feast: the first day of this month if this date is later
    /// in it, else of the month before; passing over Ayyám-i-Há.
    fn previous_feast(&self) -> Result<Self, BadiDateError> {
        if self.is_feast() || self.month() == BadiMonth::AyyamIHa {
            self.add_months(-1, DayChangeAction::FirstInMonth, true)
        } else {
            self.with_day(1)
        }
    }

    /// The previous Feast, or this date if it is one
    /// ([`Self::previous_feast`]).
    fn previous_or_current_feast(&self) -> Result<Self, BadiDateError> {
        if self.is_feast() {
            Ok(self.clone())
        } else {
            self.previous_feast()
        }
    }

    /// The next Naw-Rúz: 1 Bahá of the next year.
    fn next_naw_ruz(&self) -> Result<Self, BadiDateError> {
        self.with_ymd(self.year() + 1, BadiMonth::Baha, 1)
    }

    /// The previous Naw-Rúz: 1 Bahá of this year if this date is later in
    /// it, else of the year before.
    fn previous_naw_ruz(&self) -> Result<Self, BadiDateError> {
        // Year 0 is not supported, so from 1 Bahá 1 BE this is an error.
        let year = if self.day_of_year() > 1 {
            self.year()
        } else {
            self.year() - 1
        };
        self.with_ymd(year, BadiMonth::Baha, 1)
    }

    /// `days` days later, or earlier if negative, counting the days of
    /// Ayyám-i-Há.
    fn add_days(&self, days: i32) -> Result<Self, BadiDateError> {
        let count =
            days_before_year(self.year())? + i64::from(self.day_of_year()) - 1 + i64::from(days);
        let (year, day_of_year) = year_and_day_of_year(count)?;
        self.with_yo(year, day_of_year)
    }

    /// `months` months later, or earlier if negative. `day_change_action`
    /// picks the day in the new month ([`DayChangeAction`]). With
    /// `skip_ayyamiha`, Ayyám-i-Há is not counted as a month: from Mulk, one
    /// month on is ‘Alá’; without it, Ayyám-i-Há.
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

    /// `years` years later, or earlier if negative, on the same month and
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

    /// One month later, keeping the day ([`Self::add_months`] with
    /// [`DayChangeAction::Keep`]).
    fn next_month(&self, skip_ayyamiha: bool) -> Result<Self, BadiDateError> {
        self.add_months(1, DayChangeAction::Keep, skip_ayyamiha)
    }

    /// One month earlier, keeping the day ([`Self::add_months`] with
    /// [`DayChangeAction::Keep`]).
    fn previous_month(&self, skip_ayyamiha: bool) -> Result<Self, BadiDateError> {
        self.add_months(-1, DayChangeAction::Keep, skip_ayyamiha)
    }

    /// The next day.
    fn next_day(&self) -> Result<Self, BadiDateError> {
        self.add_days(1)
    }

    /// The previous day.
    fn previous_day(&self) -> Result<Self, BadiDateError> {
        self.add_days(-1)
    }

    /// The Holy Day on this date, if any.
    fn holy_day(&self) -> Option<BahaiHolyDay> {
        let self_doy = self.day_of_year();
        BahaiHolyDay::days_of_year(self.year())
            .expect("a valid Badí‘ date must have Holy Days in its supported year")
            .into_iter()
            .find(|(doy, _)| *doy == self_doy)
            .map(|(_, holy_day)| holy_day)
    }

    /// The next Holy Day: the next one this year, or Naw-Rúz of the next
    /// year. [`BadiDateError::DateNotSupported`] after the last one in the
    /// supported years.
    fn next_holy_day(&self) -> Result<Self, BadiDateError> {
        let year = self.year();
        let next = BahaiHolyDay::days_of_year(year)?
            .into_iter()
            .find(|(day_of_year, _)| *day_of_year > self.day_of_year());
        match next {
            Some((day_of_year, _)) => self.with_yo(year, day_of_year),
            None => self.next_naw_ruz(),
        }
    }

    /// The previous Holy Day: the last one before this date this year, or
    /// the last of the year before, the Ascension of ‘Abdu’l-Bahá (6 Qawl;
    /// the Twin Holy Birthdays fall no later than mid-November, before it).
    /// [`BadiDateError::DateNotSupported`] before the first one in the
    /// supported years.
    fn previous_holy_day(&self) -> Result<Self, BadiDateError> {
        let year = self.year();
        let previous = BahaiHolyDay::days_of_year(year)?
            .into_iter()
            .rfind(|(day_of_year, _)| *day_of_year < self.day_of_year());
        match previous {
            Some((day_of_year, _)) => self.with_yo(year, day_of_year),
            None => {
                // Year 0 is not supported, so from 1 BE this is an error.
                let year = year - 1;
                let last = BahaiHolyDay::AscensionOfAbdulBaha.day_of_year(year)?;
                self.with_yo(year, last)
            }
        }
    }

    /// The Bahá’í events on this date, in their order ([`BahaiEvent`]);
    /// empty on a day with none.
    fn events(&self) -> BTreeSet<BahaiEvent> {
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
        events
    }

    /// The next day with Bahá’í events, and its events. There is always one
    /// in the year of the day after this one: its last day, 19 ‘Alá’, is a
    /// day of the Fast. [`BadiDateError::DateNotSupported`] from the last
    /// supported day.
    fn next_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), BadiDateError> {
        // The search runs on the date alone; only the day found is moved to.
        let next = self.date().add_days(1)?;
        let year = next.year();
        let events = BahaiEvent::events_for_year(year)?;
        let (day_of_year, events) = events
            .range(next.day_of_year()..)
            .next()
            .expect("19 ‘Alá’ is an event day later in the next day’s year");
        Ok((self.with_yo(year, *day_of_year)?, events.clone()))
    }

    /// The previous day with Bahá’í events, and its events. There is always
    /// one in the year of the day before this one: its first day is
    /// Naw-Rúz. [`BadiDateError::DateNotSupported`] from the first
    /// supported day.
    fn previous_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), BadiDateError> {
        // The search runs on the date alone; only the day found is moved to.
        let previous = self.date().add_days(-1)?;
        let year = previous.year();
        let events = BahaiEvent::events_for_year(year)?;
        let (day_of_year, events) = events
            .range(..=previous.day_of_year())
            .next_back()
            .expect("Naw-Rúz is an event day earlier in the previous day’s year");
        Ok((self.with_yo(year, *day_of_year)?, events.clone()))
    }
}
