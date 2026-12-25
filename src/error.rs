use wherror::Error;

use crate::{BadiDate, BadiMonth, badi_year::LAST_YEAR_SUPPORTED};

/// Error returned from trying to construct a [`BadiDateLike`][`crate::BadiDateLike`] with invalid parameters
///
/// More errors may be added, so a `match` needs a `_` arm:
///
/// ```compile_fail
/// use badi_date::BadiDateError;
/// fn name(error: BadiDateError) -> &'static str {
///     match error {
///         BadiDateError::DayInvalid { .. } => "day",
///         BadiDateError::MonthInvalid(_) => "month",
///         BadiDateError::DayOfYearInvalid { .. } => "day of year",
///         BadiDateError::WeekdayInvalid(_) => "weekday",
///         BadiDateError::VahidInvalid(_) => "Váḥid",
///         BadiDateError::YearInVahidInvalid(_) => "year in Váḥid",
///         BadiDateError::GregorianMonthInvalid(_) => "Gregorian month",
///         BadiDateError::DateTextInvalid(_) => "date text",
///         BadiDateError::DateNotSupported => "range",
///         BadiDateError::DateNeverHappens(_) => "never happens",
///         BadiDateError::LatitudeInvalid => "latitude",
///         BadiDateError::LongitudeInvalid => "longitude",
///         BadiDateError::TimeZoneHasNoLocation(_) => "time zone",
///         BadiDateError::TimeZoneConversion { .. } => "time zone conversion",
///         #[cfg(feature = "chrono-compat")]
///         BadiDateError::ChronoTzConversion { .. } => "Chrono-Tz conversion",
///         BadiDateError::LeapSecondNotSupported => "leap second",
///         BadiDateError::Jiff(_) => "Jiff",
///         BadiDateError::CalculationFailed(_) => "calculation",
///         BadiDateError::SolarPositioning(_) => "solar positioning",
///     }
/// }
/// ```
///
/// Third-party failures retain their original values. Inspect them with
/// [`std::error::Error::source`], without depending on this crate's error
/// derive implementation:
///
/// ```
/// use std::error::Error as _;
/// use badi_date::BadiDateError;
///
/// let error = BadiDateError::from(solar_positioning::Error::InvalidLatitude {
///     value: 91.0,
/// });
/// assert!(error.source().is_some());
/// assert!(matches!(error, BadiDateError::SolarPositioning(_)));
/// ```
#[cfg_attr(
    not(feature = "unstable-format"),
    doc = "The errors of formatting and reading text come only with the
`unstable-format` feature:

```compile_fail
let _ = badi_date::BadiDateError::TextIncomplete;
```"
)]
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum BadiDateError {
    // The calendar
    /// The day is not in the month
    #[error("day {day} is not in {name}, which has days 1–{days_in_month}", name = .month.description())]
    DayInvalid {
        /// The month
        month: BadiMonth,

        /// The day that was passed in
        day: u16,

        /// The number of days in the month
        days_in_month: u16,
    },

    /// The month number is not 1–19
    #[error("month {0} is not in the range 1–19")]
    MonthInvalid(u8),

    /// The day of the year is not in the given Badí‘ year
    #[error("day of year {day_of_year} is not in the range 1–{days_in_year}")]
    DayOfYearInvalid {
        /// The day of the year that was passed in
        day_of_year: u16,

        /// The number of days in that Badí‘ year
        days_in_year: u16,
    },

    /// The weekday number is not 1–7
    #[error("weekday {0} is not in the range 1–7")]
    WeekdayInvalid(u8),

    /// The Váḥid number is not 1–19
    #[error("Váḥid {0} is not in the range 1–19")]
    VahidInvalid(u8),

    /// The year of the Váḥid is not 1–19
    #[error("year {0} of the Váḥid is not in the range 1–19")]
    YearInVahidInvalid(u8),

    /// The Gregorian month number is not 1–12
    #[error("Gregorian month {0} is not in the range 1–12")]
    GregorianMonthInvalid(u32),

    /// Text is not a date in the form YYY-MM-DD, such as "183-14-05"
    #[error("{0:?} is not a date in the form YYY-MM-DD")]
    DateTextInvalid(String),

    // The range
    /// The date passed in is not in the supported range
    #[error("the date is not supported: years must be 1–{LAST_YEAR_SUPPORTED} BE")]
    DateNotSupported,

    /// A `BadiMoment` move lands on a date that never happens at its
    /// location: the location's clock skipped the day the date would end on,
    /// as Samoa's skipped Friday 30 December 2011 ("When a day begins" in
    /// `docs/design.md`)
    #[error("{0} never happens at this location: its clock skipped the day it ends on")]
    DateNeverHappens(BadiDate),

    // The location
    /// The latitude is not from -90 to 90
    #[error("latitude must be from -90 to 90")]
    LatitudeInvalid,

    /// The longitude is not from -180 to 180
    #[error("longitude must be from -180 to 180")]
    LongitudeInvalid,

    /// The time zone has no location, such as UTC or a fixed offset
    #[error("time zone {0} has no location")]
    TimeZoneHasNoLocation(String),

    /// A Chrono-Tz time zone cannot be loaded by Jiff
    #[error("time zone {name} cannot be converted")]
    TimeZoneConversion {
        /// The IANA time zone name
        name: String,

        /// Jiff's failure to load the zone
        #[source]
        source: jiff::Error,
    },

    /// A Jiff time zone cannot be represented by Chrono-Tz
    #[cfg(feature = "chrono-compat")]
    #[error("time zone {name} cannot be converted to Chrono-Tz")]
    ChronoTzConversion {
        /// The zone's IANA name, or its debug representation when unnamed
        name: String,

        /// Chrono-Tz's parse failure, or `None` when the zone has no IANA name
        #[source]
        source: Option<chrono_tz::ParseError>,
    },

    /// Chrono's 23:59:60 cannot be represented without loss by Jiff
    #[error("leap seconds are not supported; choose a lossy conversion before calling this crate")]
    LeapSecondNotSupported,

    /// A Jiff failure with no more specific Badí‘ domain meaning
    #[error(transparent)]
    Jiff(#[from] jiff::Error),

    // The calculation
    /// An astronomical calculation, such as a sunset, failed
    #[error("astronomical calculation failed: {0}")]
    CalculationFailed(String),

    /// A failure reported by `solar-positioning`
    #[error("astronomical calculation failed: {0}")]
    SolarPositioning(#[from] solar_positioning::Error),

    // Formatting and reading text (`unstable-format`)
    /// A format string holds a code that formatting doesn't have
    /// (`docs/format.md`), such as `%b` or a lone `%`
    #[cfg(feature = "unstable-format")]
    #[error("format code {0} is not supported")]
    FormatCodeInvalid(String),

    /// A date's format string holds a time code, such as `%H`
    #[cfg(feature = "unstable-format")]
    #[error("format code {0} is for a time, and a date's format holds no time")]
    FormatTimeCodeInDate(String),

    /// A date's or a wall-clock date-time's format string holds a time zone
    /// code, such as `%Z`
    #[cfg(feature = "unstable-format")]
    #[error("format code {0} is for a time zone, and this format holds no time zone")]
    FormatZoneCodeWithoutZone(String),

    /// Text read with a format doesn't fit it, at this position (in bytes)
    #[cfg(feature = "unstable-format")]
    #[error("the text doesn't fit the format at position {0}")]
    TextNotMatching(usize),

    /// Text read with a format doesn't give a whole date or time
    #[cfg(feature = "unstable-format")]
    #[error("the text doesn't give a whole date or time")]
    TextIncomplete,

    /// Parts of text read with a format disagree, such as a weekday that
    /// isn't the date's
    #[cfg(feature = "unstable-format")]
    #[error("parts of the text disagree")]
    TextConflicting,

    /// Text is left over after the format, from this position (in bytes)
    #[cfg(feature = "unstable-format")]
    #[error("text is left over after the format, from position {0}")]
    TextTooLong(usize),
}

impl BadiDateError {
    /// Classifies an expected range failure, preserving any other Jiff error.
    pub(crate) fn from_jiff_range(error: jiff::Error) -> Self {
        if error.is_range() {
            Self::DateNotSupported
        } else {
            Self::Jiff(error)
        }
    }
}

#[cfg(test)]
mod tests {
    //! Errors retain their domain meaning and third-party sources.

    use std::error::Error as _;

    use jiff::{civil::Date, tz::TimeZone};

    use crate::{BadiDate, BadiDateError, BadiMonth, Coordinates};

    #[test]
    fn errors_are_cloneable_and_keep_domain_meaning() {
        let error = BadiDate::new(181, BadiMonth::Baha, 20).unwrap_err();
        assert!(matches!(
            error.clone(),
            BadiDateError::DayInvalid {
                month: BadiMonth::Baha,
                day: 20,
                days_in_month: 19,
            }
        ));
        assert!(matches!(
            BadiDate::new(1156, BadiMonth::Baha, 1),
            Err(BadiDateError::DateNotSupported)
        ));
        assert!(matches!(
            Coordinates::new(91.0, 0.0),
            Err(BadiDateError::LatitudeInvalid)
        ));
        assert_eq!(
            Coordinates::new(91.0, 0.0).unwrap_err().to_string(),
            "latitude must be from -90 to 90",
        );
        assert_eq!(
            Coordinates::new(0.0, 181.0).unwrap_err().to_string(),
            "longitude must be from -180 to 180",
        );
    }

    #[test]
    fn day_invalid_names_the_month() {
        let error = BadiDate::new(181, BadiMonth::Baha, 20).unwrap_err();
        assert!(matches!(
            &error,
            BadiDateError::DayInvalid {
                month: BadiMonth::Baha,
                day: 20,
                days_in_month: 19,
            }
        ));
        assert_eq!(
            error.to_string(),
            "day 20 is not in the month of Bahá, which has days 1–19",
        );
        let error = BadiDate::new(181, BadiMonth::AyyamIHa, 6).unwrap_err();
        assert_eq!(
            error.to_string(),
            "day 6 is not in Ayyám-i-Há, which has days 1–4",
        );
    }

    #[test]
    fn month_invalid_gives_the_number() {
        let error = BadiMonth::try_from(20).unwrap_err();
        assert!(matches!(&error, BadiDateError::MonthInvalid(20)));
        assert_eq!(error.to_string(), "month 20 is not in the range 1–19");
    }

    #[test]
    fn expected_jiff_range_failure_is_a_domain_error() {
        let source = Date::new(2026, 2, 29).unwrap_err();
        assert!(source.is_range());
        assert!(matches!(
            BadiDateError::from_jiff_range(source),
            BadiDateError::DateNotSupported
        ));
    }

    #[test]
    fn unexpected_jiff_failure_retains_its_value_and_clone() {
        let source = TimeZone::try_system().unwrap_err();
        assert!(source.is_crate_feature());
        let error = BadiDateError::from_jiff_range(source);
        match &error {
            BadiDateError::Jiff(source) => assert!(source.is_crate_feature()),
            other => panic!("expected a Jiff error, got {other:?}"),
        }
        assert!(matches!(error.clone(), BadiDateError::Jiff(_)));
    }

    #[test]
    fn solar_failure_retains_its_source_and_clone() {
        let error = BadiDateError::from(solar_positioning::Error::InvalidLatitude { value: 91.0 });
        match &error {
            BadiDateError::SolarPositioning(solar_positioning::Error::InvalidLatitude {
                value,
            }) => assert_eq!(*value, 91.0),
            other => panic!("expected a solar-positioning error, got {other:?}"),
        }
        let source = error
            .source()
            .and_then(|source| source.downcast_ref::<solar_positioning::Error>())
            .expect("the solar-positioning source must be exposed");
        assert!(matches!(
            source,
            solar_positioning::Error::InvalidLatitude { value } if *value == 91.0
        ));
        assert!(matches!(error.clone(), BadiDateError::SolarPositioning(_)));
    }

    #[test]
    fn date_not_supported_gives_the_range() {
        assert_eq!(
            BadiDateError::DateNotSupported.to_string(),
            "the date is not supported: years must be 1–1155 BE",
        );
    }
}
