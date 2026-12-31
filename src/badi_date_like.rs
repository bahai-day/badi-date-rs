use std::collections::BTreeSet;

use jiff::{Span, ToSpan};

use crate::{
    BadiArithmetic, BadiCycle, BadiDate, BadiMonth, BadiWeekday, BahaiEvent, BahaiHolyDay,
    Commemoration, Error, YearName, badi_year::LAST_YEAR_CONFIRMED,
};

#[cfg(test)]
mod tests;

/// Shared date operations implemented by [`BadiDate`],
/// [`BadiDateTime`](crate::BadiDateTime), and [`BadiMoment`](crate::BadiMoment).
///
/// Provides access to date components (year, month, day, weekday, cycles),
/// Bahá’í observances (Feasts, Holy Days, events), and date arithmetic.
///
/// # Adding and subtracting
///
/// Add and subtract [Jiff's own units](jiff::ToSpan). They are Badí‘ units
/// unless the method's name says `gregorian`:
///
/// ```
/// use badi_date::{BadiDate, BadiDateLike, BadiMonth};
/// use jiff::ToSpan;
///
/// // 10 Mulk 183, which ends on 16 February 2027.
/// let date = BadiDate::new(183, BadiMonth::Mulk, 10)?;
///
/// // A Badí‘ month: 10 ‘Alá’, passing over Ayyám-i-Há.
/// assert_eq!(date + 1.month(), BadiDate::new(183, BadiMonth::Ala, 10)?);
///
/// // A Gregorian month: 16 March 2027, which is 15 ‘Alá’.
/// assert_eq!(
///     date.checked_add_gregorian(1.month())?,
///     BadiDate::new(183, BadiMonth::Ala, 15)?,
/// );
/// # Ok::<(), badi_date::Error>(())
/// ```
///
/// - **Day, week:** 1 day, 7 days. Days of Ayyám-i-Há count.
/// - **Month:** the same day of the next of the nineteen months. It is not a
///   number of days, and passes over Ayyám-i-Há. From Ayyám-i-Há, a month on
///   is ‘Alá’ and a month back is Mulk.
/// - **Year:** the same day of the next year. 5 Ayyám-i-Há becomes
///   4 Ayyám-i-Há in a year that has only 4.
///
/// Adding months works the same way in
/// [Noda Time](https://github.com/nodatime/nodatime). It is slightly different
/// in [Time4J](https://github.com/MenoData/Time4J), where a month back from
/// Ayyám-i-Há is 19 S͟haraf instead of Mulk.
///
/// `+` and `-` panic if the result is outside 1–1155 BE;
/// [`checked_add`](Self::checked_add) and [`checked_sub`](Self::checked_sub)
/// return an error instead.
///
/// # Behavior on each type
///
/// - On [`BadiDate`]: moves directly to the new date. Hours count only in
///   whole days of 24, as on [`jiff::civil::Date`].
/// - On [`BadiDateTime`](crate::BadiDateTime): days and larger units keep the
///   same wall-clock time. Hours and smaller units move the clock, and the date
///   changes at 18:00, as there is no location to give the sunset: 17:00 on
///   10 Mulk and 2 hours is 19:00 on 11 Mulk. 24 hours are 1 day.
/// - On [`BadiMoment`](crate::BadiMoment): keeps the same [`Location`](crate::Location)
///   and the same proportional position within the Badí‘ day (between its
///   starting sunset and ending sunset). Hours and smaller units are exact
///   time. If the location's clock skipped the day the new date would end on
///   (for example, Samoa on 30 December 2011), it moves to the next date that
///   happens there.
///
/// All fallible move methods return [`Error::DateNotSupported`] if the
/// result falls outside 1–1155 BE.
pub trait BadiDateLike: Clone {
    /// The iterator returned by [`series`](Self::series).
    type Series: Iterator<Item = Self>;

    /// Returns an iterator over values separated by `period`, starting with
    /// `self` and then adding `period` multiplied by each successive step.
    ///
    /// Positive periods run forward and negative periods backward. A zero
    /// period repeats `self` indefinitely. On [`BadiDate`], a period shorter
    /// than a day may repeat dates, as on [`jiff::civil::Date`]. A
    /// [`BadiMoment`](crate::BadiMoment) series skips duplicate instants when
    /// its location's clock skipped a civil date.
    ///
    /// Each value is calculated from the starting value in constant work and
    /// memory. Iteration ends when the next value exceeds the supported
    /// calendar or [`Span`] limits. Use [`next_day`](Self::next_day) and
    /// [`previous_day`](Self::previous_day) instead for cursor-style browsing.
    fn series(&self, period: Span) -> Self::Series;

    /// Returns the underlying [`BadiDate`].
    fn date(&self) -> BadiDate;

    /// Returns a copy of `self` moved to `date`.
    ///
    /// # Errors
    ///
    /// For [`BadiMoment`](crate::BadiMoment), returns
    /// [`Error::CalculationFailed`] if the sunset calculation fails.
    fn with_date(&self, date: BadiDate) -> Result<Self, Error>;

    /// Adds Jiff's units, read in the Badí‘ calendar, such as `1.month()`:
    /// what each unit means is under
    /// [Adding and subtracting](Self#adding-and-subtracting).
    ///
    /// Years and months are added first, then weeks and days, then hours and
    /// smaller units, as in Jiff.
    ///
    /// ```
    /// use badi_date::{BadiDate, BadiDateLike, BadiMonth};
    /// use jiff::ToSpan;
    ///
    /// let date = BadiDate::new(183, BadiMonth::Mulk, 19)?;
    /// assert_eq!(date.checked_add(1.day())?, BadiDate::new(183, BadiMonth::AyyamIHa, 1)?);
    /// assert_eq!(date.checked_add(1.year())?, BadiDate::new(184, BadiMonth::Mulk, 19)?);
    /// assert!(date.checked_add(1000.years()).is_err());
    /// # Ok::<(), badi_date::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if the result is outside
    /// 1–1155 BE.
    fn checked_add<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error>;

    /// Subtracts Jiff's units, read in the Badí‘ calendar: the same as
    /// [`Self::checked_add`] with the amount negated.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_add`].
    fn checked_sub<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        self.checked_add(amount.into().negated())
    }

    /// Adds Jiff's units, read in the **Gregorian** calendar: Jiff does the
    /// adding, and the answer becomes a Badí‘ date again.
    ///
    /// A [`BadiDate`] or [`BadiDateTime`](crate::BadiDateTime) counts from the
    /// Gregorian day it ends on. A [`BadiMoment`](crate::BadiMoment) counts
    /// from its own Gregorian day and keeps its clock time.
    ///
    /// ```
    /// use badi_date::{BadiDate, BadiDateLike, BadiMonth};
    /// use jiff::ToSpan;
    ///
    /// // Naw-Rúz 184 is 21 March 2027. A Gregorian month later is 21 April.
    /// let naw_ruz = BadiDate::new(184, BadiMonth::Baha, 1)?;
    /// let later = naw_ruz.checked_add_gregorian(1.month())?;
    /// assert_eq!(later, BadiDate::new(184, BadiMonth::Jalal, 13)?);
    /// # Ok::<(), badi_date::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_add`].
    fn checked_add_gregorian<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error>;

    /// Subtracts Jiff's units, read in the **Gregorian** calendar: the same as
    /// [`Self::checked_add_gregorian`] with the amount negated.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_add`].
    fn checked_sub_gregorian<A: Into<BadiArithmetic>>(&self, amount: A) -> Result<Self, Error> {
        self.checked_add_gregorian(amount.into().negated())
    }

    /// Moves to the first day of this month, or of Ayyám-i-Há.
    fn first_of_month(&self) -> Self {
        self.with_day(1).expect("every month has a first day")
    }

    /// Moves to the last day of this month: day 19, or day 4 or 5 of
    /// Ayyám-i-Há.
    fn last_of_month(&self) -> Self {
        self.month()
            .number_of_days(self.year())
            .and_then(|last| self.with_day(last))
            .expect("every month has a last day")
    }

    /// Returns the Bahá’í Era (BE) year (`1..=1155`).
    ///
    /// Year 1 BE began at sunset on 20 March 1844.
    fn year(&self) -> u16 {
        self.date().year()
    }

    /// Returns the month (or [`BadiMonth::AyyamIHa`]).
    fn month(&self) -> BadiMonth {
        self.date().month()
    }

    /// Returns the 1-based day of the month (`1..=19`, or `1..=4` / `1..=5`
    /// during Ayyám-i-Há).
    fn day(&self) -> u16 {
        self.date().day()
    }

    /// Returns the 1-based day of the year, where Naw-Rúz (1 Bahá) is `1`.
    fn day_of_year(&self) -> u16 {
        self.date().day_of_year()
    }

    /// Returns the Badí‘ weekday (matching the Gregorian day this date ends
    /// on, from [`BadiWeekday::Jalal`] / Saturday to [`BadiWeekday::Istiqlal`] / Friday).
    fn weekday(&self) -> BadiWeekday {
        self.date().weekday()
    }

    /// Returns the year's [`BadiCycle`] (Kull-i-S͟hay’, Váḥid, and named year
    /// within the Váḥid).
    fn cycle(&self) -> BadiCycle {
        BadiCycle::for_supported_year(self.year())
    }

    /// Returns the 1-based Kull-i-S͟hay’ (361-year cycle) number.
    fn kull_i_shay(&self) -> u8 {
        self.cycle().kull_i_shay()
    }

    /// Returns the 1-based Váḥid (19-year cycle) number within the Kull-i-S͟hay’ (`1..=19`).
    fn vahid(&self) -> u8 {
        self.cycle().vahid()
    }

    /// Returns the named year within the Váḥid (`Alif` through `Váḥid`).
    fn year_in_vahid(&self) -> YearName {
        self.cycle().year_in_vahid()
    }

    /// Returns `true` if this year's dates are confirmed: years 1–171 BE use
    /// the historical fixed Gregorian dates observed in the West, and years
    /// 172–221 BE match the Bahá’í World Centre table (through 2064 CE).
    ///
    /// Years after 221 BE are calculated with the same astronomical rules but
    /// are unconfirmed.
    fn is_confirmed(&self) -> bool {
        self.year() <= LAST_YEAR_CONFIRMED
    }

    /// Returns `true` if this date is a Nineteen Day Feast (day 1 of any of
    /// the 19 months; Ayyám-i-Há has no Feast).
    fn is_feast(&self) -> bool {
        self.day() == 1 && self.month() != BadiMonth::AyyamIHa
    }

    /// Returns `true` if this date is one of the 9 Holy Days on which work is
    /// suspended (see [`BahaiHolyDay::work_suspended`]).
    fn is_work_suspended(&self) -> bool {
        self.holy_day()
            .is_some_and(|c| c.holy_day().work_suspended())
    }

    /// Moves to the same month and day in `year`.
    ///
    /// # Errors
    ///
    /// - [`Error::DateNotSupported`] if `year` is outside 1–1155 BE.
    /// - [`Error::DayInvalid`] if that date does not exist in `year`
    ///   (for example, 5 Ayyám-i-Há in a 4-day Ayyám-i-Há year).
    fn with_year(&self, year: u16) -> Result<Self, Error> {
        self.with_year_month_day(year, self.month(), self.day())
    }

    /// Moves to the same year and day in `month`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DayInvalid`] if `month` does not have this day
    /// (for example, day 19 in [`BadiMonth::AyyamIHa`]).
    fn with_month(&self, month: BadiMonth) -> Result<Self, Error> {
        self.with_year_month_day(self.year(), month, self.day())
    }

    /// Moves to `day` in the same year and month.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DayInvalid`] if `day` is not valid for this month.
    fn with_day(&self, day: u16) -> Result<Self, Error> {
        self.with_year_month_day(self.year(), self.month(), day)
    }

    /// Moves to the given `year`, `month`, and `day`.
    ///
    /// # Errors
    ///
    /// Same as [`BadiDate::new`] and [`Self::with_date`].
    fn with_year_month_day(&self, year: u16, month: BadiMonth, day: u16) -> Result<Self, Error> {
        self.with_date(BadiDate::new(year, month, day)?)
    }

    /// Moves to the given `year` and 1-based `day_of_year` (Naw-Rúz is `1`).
    ///
    /// # Errors
    ///
    /// Same as [`BadiDate::from_day_of_year`] and [`Self::with_date`].
    fn with_day_of_year(&self, year: u16, day_of_year: u16) -> Result<Self, Error> {
        self.with_date(BadiDate::from_day_of_year(year, day_of_year)?)
    }

    /// Returns the next Nineteen Day Feast (day 1 of the next month, skipping
    /// Ayyám-i-Há).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if the next Feast is past 1155 BE.
    fn next_feast(&self) -> Result<Self, Error> {
        self.with_date(self.date().next_month()?.first_of_month())
    }

    /// Returns the previous Nineteen Day Feast (day 1 of this month if past
    /// day 1, otherwise day 1 of the previous month, skipping Ayyám-i-Há).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called on 1 Bahá 1 BE.
    fn previous_feast(&self) -> Result<Self, Error> {
        if self.is_feast() || self.month() == BadiMonth::AyyamIHa {
            self.with_date(self.date().previous_month()?.first_of_month())
        } else {
            self.with_day(1)
        }
    }

    /// Returns `self` if this date is a Feast, otherwise [`Self::previous_feast`].
    fn previous_or_current_feast(&self) -> Result<Self, Error> {
        if self.is_feast() {
            Ok(self.clone())
        } else {
            self.previous_feast()
        }
    }

    /// Returns the next Naw-Rúz (1 Bahá of the following year).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called in 1155 BE.
    fn next_naw_ruz(&self) -> Result<Self, Error> {
        self.with_year_month_day(self.year() + 1, BadiMonth::Baha, 1)
    }

    /// Returns the previous Naw-Rúz (1 Bahá of this year if after Naw-Rúz,
    /// otherwise 1 Bahá of the previous year).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called on 1 Bahá 1 BE.
    fn previous_naw_ruz(&self) -> Result<Self, Error> {
        // Year 0 is not supported, so from 1 Bahá 1 BE this is an error.
        let year = if self.day_of_year() > 1 {
            self.year()
        } else {
            self.year() - 1
        };
        self.with_year_month_day(year, BadiMonth::Baha, 1)
    }

    /// Moves forward by one Badí‘ month: `self.checked_add(1.month())`.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_add`].
    fn next_month(&self) -> Result<Self, Error> {
        self.with_date(self.date().plus_years_and_months(0, 1)?)
    }

    /// Moves backward by one Badí‘ month: `self.checked_sub(1.month())`.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_sub`].
    fn previous_month(&self) -> Result<Self, Error> {
        self.with_date(self.date().plus_years_and_months(0, -1)?)
    }

    /// Moves forward by one day: `self.checked_add(1.day())`.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_add`].
    fn next_day(&self) -> Result<Self, Error> {
        self.with_date(self.date().plus_days(1)?)
    }

    /// Moves backward by one day: `self.checked_sub(1.day())`.
    ///
    /// # Errors
    ///
    /// Same as [`Self::checked_sub`].
    fn previous_day(&self) -> Result<Self, Error> {
        self.with_date(self.date().plus_days(-1)?)
    }

    /// Returns the [`Commemoration`] for the Holy Day on this date, or `None`
    /// if it is not a Holy Day.
    ///
    /// On a [`BadiDate`] or [`BadiDateTime`](crate::BadiDateTime),
    /// [`Commemoration::moment`] is `None` (no location). On a
    /// [`BadiMoment`](crate::BadiMoment), the moment is filled in for rules
    /// that have a set time ([`CommemorationRule::StandardTime`](crate::CommemorationRule::StandardTime)
    /// and [`CommemorationRule::AfterSunset`](crate::CommemorationRule::AfterSunset)).
    fn holy_day(&self) -> Option<Commemoration> {
        BahaiHolyDay::ALL
            .iter()
            .find(|holy_day| {
                holy_day
                    .day_of_year(self.year())
                    .is_ok_and(|day_of_year| day_of_year == self.day_of_year())
            })
            .map(|holy_day| Commemoration::without_moment(*holy_day))
    }

    /// Returns the next Holy Day after this date (in this year, or Naw-Rúz of
    /// the next year).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if no Holy Day follows
    /// within 1–1155 BE.
    fn next_holy_day(&self) -> Result<Self, Error> {
        let year = self.year();
        let next = BahaiHolyDay::days_of_year(year)?
            .into_iter()
            .find(|(day_of_year, _)| *day_of_year > self.day_of_year());
        match next {
            Some((day_of_year, _)) => self.with_day_of_year(year, day_of_year),
            None => self.next_naw_ruz(),
        }
    }

    /// Returns the previous Holy Day before this date (in this year, or the
    /// Ascension of ‘Abdu’l-Bahá of the previous year).
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called on 1 Bahá 1 BE.
    fn previous_holy_day(&self) -> Result<Self, Error> {
        let year = self.year();
        let previous = BahaiHolyDay::days_of_year(year)?
            .into_iter()
            .rfind(|(day_of_year, _)| *day_of_year < self.day_of_year());
        match previous {
            Some((day_of_year, _)) => self.with_day_of_year(year, day_of_year),
            None => {
                // Year 0 is not supported, so from 1 BE this is an error.
                let year = year - 1;
                let last = BahaiHolyDay::AscensionOfAbdulBaha.day_of_year(year)?;
                self.with_day_of_year(year, last)
            }
        }
    }

    /// Returns all Bahá’í events on this date (Feast, Fast, Ayyám-i-Há, or
    /// Holy Day), sorted in [`BahaiEvent`] order. Empty if there are none.
    fn events(&self) -> BTreeSet<BahaiEvent> {
        let mut events: BTreeSet<BahaiEvent> = BTreeSet::new();
        if let Some(c) = self.holy_day() {
            events.insert(BahaiEvent::HolyDay(c.holy_day()));
        }
        if self.is_feast() {
            events.insert(BahaiEvent::Feast);
        }
        match self.month() {
            BadiMonth::AyyamIHa => {
                events.insert(BahaiEvent::AyyamIHa);
            }
            BadiMonth::Ala => {
                events.insert(BahaiEvent::Fast);
            }
            _ => {}
        }
        events
    }

    /// Returns the next date that has at least one [`BahaiEvent`], along with
    /// its events.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called on the last
    /// supported date (19 ‘Alá’ 1155 BE).
    fn next_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), Error> {
        // The search runs on the date alone; only the day found is moved to.
        let (date, events) = first_with_events(self.date().iter_days().skip(1))?;
        Ok((self.with_date(date)?, events))
    }

    /// Returns the previous date that has at least one [`BahaiEvent`], along
    /// with its events.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DateNotSupported`] if called on the first
    /// supported date (1 Bahá 1 BE).
    fn previous_day_with_events(&self) -> Result<(Self, BTreeSet<BahaiEvent>), Error> {
        // The search runs on the date alone; only the day found is moved to.
        let (date, events) = first_with_events(self.date().series(-1.day()).skip(1))?;
        Ok((self.with_date(date)?, events))
    }
}

/// An iterator over periodic [`BadiDate`] or
/// [`BadiDateTime`](crate::BadiDateTime) values, created by
/// [`BadiDateLike::series`].
///
/// It is exhausted when the next value would exceed the limits of a [`Span`]
/// or the supported calendar.
#[derive(Clone, Debug)]
pub struct BadiDateSeries<T> {
    start: T,
    period: Span,
    step: i64,
}

impl<T> BadiDateSeries<T> {
    pub(crate) fn new(start: T, period: Span) -> Self {
        Self {
            start,
            period,
            step: 0,
        }
    }
}

impl<T: BadiDateLike> Iterator for BadiDateSeries<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let span = self.period.checked_mul(self.step).ok()?;
        self.step = self.step.checked_add(1)?;
        self.start.checked_add(span).ok()
    }
}

impl<T: BadiDateLike> std::iter::FusedIterator for BadiDateSeries<T> {}

/// The first of `days` with Bahá’í events, and its events;
/// [`Error::DateNotSupported`] if the supported days end first.
fn first_with_events(
    mut days: impl Iterator<Item = BadiDate>,
) -> Result<(BadiDate, BTreeSet<BahaiEvent>), Error> {
    days.find_map(|day| {
        let events = day.events();
        (!events.is_empty()).then_some((day, events))
    })
    .ok_or(Error::DateNotSupported)
}
