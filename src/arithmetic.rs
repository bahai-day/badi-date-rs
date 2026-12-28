//! Adding and subtracting Jiff's units:
//! what the arithmetic methods of [`BadiDateLike`] take, the moves on the
//! calendar, and the `+` and `-` operators.

use std::{
    ops::{Add, AddAssign, Sub, SubAssign},
    time::Duration as UnsignedDuration,
};

use jiff::{
    SignedDuration, Span, SpanRelativeTo, Timestamp, ZonedDateTime,
    civil::{Date, DateTime},
};

use crate::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth,
    badi_year::{days_before_year, year_and_day_of_year},
};

/// What [`BadiDateLike::checked_add`] and its companions take: a Jiff
/// [`Span`], such as `1.month()`, a [`SignedDuration`] or a
/// [`std::time::Duration`].
///
/// This is the counterpart to Jiff's [`DateArithmetic`](jiff::civil::DateArithmetic).
/// You never need to name it: pass the Jiff value itself.
#[derive(Clone, Copy, Debug)]
pub struct BadiArithmetic(Amount);

#[derive(Clone, Copy, Debug)]
enum Amount {
    Span(Span),
    Duration(SignedDuration),
}

impl From<Span> for BadiArithmetic {
    fn from(span: Span) -> Self {
        Self(Amount::Span(span))
    }
}

impl From<SignedDuration> for BadiArithmetic {
    fn from(duration: SignedDuration) -> Self {
        Self(Amount::Duration(duration))
    }
}

/// A duration too long for a [`SignedDuration`] becomes the longest one,
/// which is past the end of the calendar just the same.
impl From<UnsignedDuration> for BadiArithmetic {
    fn from(duration: UnsignedDuration) -> Self {
        SignedDuration::try_from(duration)
            .unwrap_or(SignedDuration::MAX)
            .into()
    }
}

impl From<&Span> for BadiArithmetic {
    fn from(span: &Span) -> Self {
        (*span).into()
    }
}

impl From<&SignedDuration> for BadiArithmetic {
    fn from(duration: &SignedDuration) -> Self {
        (*duration).into()
    }
}

impl From<&UnsignedDuration> for BadiArithmetic {
    fn from(duration: &UnsignedDuration) -> Self {
        (*duration).into()
    }
}

impl BadiArithmetic {
    /// The same amount the other way. The shortest [`SignedDuration`] has no
    /// exact opposite; the longest is as far past the calendar.
    pub(crate) fn negated(self) -> Self {
        Self(match self.0 {
            Amount::Span(span) => Amount::Span(-span),
            Amount::Duration(duration) => {
                Amount::Duration(duration.checked_neg().unwrap_or(SignedDuration::MAX))
            }
        })
    }

    /// The hours and smaller units alone. A duration is all time.
    fn time(self) -> Amount {
        match self.0 {
            Amount::Span(span) => Amount::Span(span.years(0).months(0).weeks(0).days(0)),
            duration => duration,
        }
    }

    /// The years, months, weeks and days alone. A duration has none.
    pub(crate) fn calendar(self) -> Self {
        Self(Amount::Span(match self.0 {
            Amount::Span(span) => Span::new()
                .years(span.get_years())
                .months(span.get_months())
                .weeks(span.get_weeks())
                .days(span.get_days()),
            Amount::Duration(_) => Span::new(),
        }))
    }

    pub(crate) fn has_time(self) -> bool {
        match self.time() {
            Amount::Span(span) => !span.is_zero(),
            Amount::Duration(duration) => !duration.is_zero(),
        }
    }

    /// The whole 24-hour days in the hours and smaller units.
    pub(crate) fn whole_days_of_time(self) -> Result<i64, BadiDateError> {
        let duration = match self.time() {
            Amount::Span(span) => span.to_duration(SpanRelativeTo::days_are_24_hours())?,
            Amount::Duration(duration) => duration,
        };
        Ok(duration.as_hours() / 24)
    }

    /// `date` moved by the years, months, weeks and days, in the Badí‘
    /// calendar. In Jiff's order: years and months together, then weeks and
    /// days.
    pub(crate) fn move_date(self, date: BadiDate) -> Result<BadiDate, BadiDateError> {
        let Amount::Span(span) = self.0 else {
            return Ok(date);
        };
        date.plus_years_and_months(span.get_years().into(), span.get_months().into())?
            .plus_days(i64::from(span.get_weeks()) * 7 + i64::from(span.get_days()))
    }

    /// `timestamp` moved by the hours and smaller units, as exact time.
    pub(crate) fn move_timestamp(self, timestamp: Timestamp) -> Result<Timestamp, BadiDateError> {
        match self.time() {
            Amount::Span(span) => timestamp.checked_add(span),
            Amount::Duration(duration) => timestamp.checked_add(duration),
        }
        // Jiff's overflow is not a range error to it, but is one here.
        .map_err(|_| BadiDateError::DateNotSupported)
    }

    /// `civil` moved by the hours and smaller units, on a clock that never
    /// changes.
    pub(crate) fn move_clock(self, civil: DateTime) -> Result<DateTime, BadiDateError> {
        match self.time() {
            Amount::Span(span) => civil.checked_add(span),
            Amount::Duration(duration) => civil.checked_add(duration),
        }
        .map_err(|_| BadiDateError::DateNotSupported)
    }

    /// `date` moved in the Gregorian calendar, by Jiff.
    pub(crate) fn move_gregorian_date(self, date: Date) -> Result<Date, BadiDateError> {
        match self.0 {
            Amount::Span(span) => date.checked_add(span),
            Amount::Duration(duration) => date.checked_add(duration),
        }
        .map_err(|_| BadiDateError::DateNotSupported)
    }

    /// `moment` moved in the Gregorian calendar, by Jiff.
    pub(crate) fn move_gregorian_moment(
        self,
        moment: &ZonedDateTime,
    ) -> Result<ZonedDateTime, BadiDateError> {
        match self.0 {
            Amount::Span(span) => moment.checked_add(span),
            Amount::Duration(duration) => moment.checked_add(duration),
        }
        .map_err(|_| BadiDateError::DateNotSupported)
    }
}

impl BadiDate {
    /// The date `days` later, or earlier if negative.
    pub(crate) fn plus_days(self, days: i64) -> Result<Self, BadiDateError> {
        let count = days_before_year(self.year())? + i64::from(self.day_of_year()) - 1 + days;
        let (year, day_of_year) = year_and_day_of_year(count)?;
        Self::from_day_of_year(year, day_of_year)
    }

    /// The date `years` and `months` later, or earlier if negative.
    ///
    /// Months go through the nineteen, passing over Ayyám-i-Há: from
    /// Ayyám-i-Há, one month on is ‘Alá’ and one month back is Mulk. The day
    /// stays the same, but 5 Ayyám-i-Há becomes 4 in a year that has 4.
    pub(crate) fn plus_years_and_months(
        self,
        years: i64,
        months: i64,
    ) -> Result<Self, BadiDateError> {
        let years = i64::from(self.year()) + years;
        let (year, month) = if months == 0 {
            (years, self.month())
        } else {
            // Count months from the start of 0 BE, 19 a year (‘Alá’ is the
            // 19th). Ayyám-i-Há is not one of them: so that one month on is
            // ‘Alá’ and one month back is Mulk, it stands at Mulk's number
            // going forward and at ‘Alá’'s going back.
            let index = match self.month() {
                BadiMonth::AyyamIHa if months > 0 => 17,
                BadiMonth::AyyamIHa => 18,
                month => i64::from(month.number()) - 1,
            };
            let count = years * 19 + index + months;
            (
                count.div_euclid(19),
                BadiMonth::try_from(count.rem_euclid(19) as u8 + 1)?,
            )
        };
        let year = u16::try_from(year).map_err(|_| BadiDateError::DateNotSupported)?;
        let day = self.day().min(month.number_of_days(year)?);
        Self::new(year, month, day)
    }
}

/// `+`, `-`, `+=` and `-=` with each of Jiff's amounts, as Jiff has them: the
/// `checked_` method, and a panic on its error.
macro_rules! operators {
    ($type:ty, $amount:ty) => {
        operators!(@plus_minus $type, $type, $amount);

        /// Panics when [`BadiDateLike::checked_add`] would return an error.
        impl AddAssign<$amount> for $type {
            fn add_assign(&mut self, amount: $amount) {
                *self = &*self + amount;
            }
        }

        /// Panics when [`BadiDateLike::checked_sub`] would return an error.
        impl SubAssign<$amount> for $type {
            fn sub_assign(&mut self, amount: $amount) {
                *self = &*self - amount;
            }
        }

        operators!(@plus_minus &$type, $type, $amount);
    };
    (@plus_minus $left:ty, $type:ty, $amount:ty) => {
        /// Panics when [`BadiDateLike::checked_add`] would return an error.
        impl Add<$amount> for $left {
            type Output = $type;

            fn add(self, amount: $amount) -> $type {
                self.checked_add(amount).expect("cannot add to the date")
            }
        }

        /// Panics when [`BadiDateLike::checked_sub`] would return an error.
        impl Sub<$amount> for $left {
            type Output = $type;

            fn sub(self, amount: $amount) -> $type {
                self.checked_sub(amount)
                    .expect("cannot subtract from the date")
            }
        }
    };
}

operators!(BadiDate, Span);
operators!(BadiDate, SignedDuration);
operators!(BadiDate, UnsignedDuration);
operators!(BadiDateTime, Span);
operators!(BadiDateTime, SignedDuration);
operators!(BadiDateTime, UnsignedDuration);
operators!(BadiMoment, Span);
operators!(BadiMoment, SignedDuration);
operators!(BadiMoment, UnsignedDuration);
