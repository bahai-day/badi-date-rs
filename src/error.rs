use wherror::Error;

use crate::{BadiMonth, badi_year::LAST_YEAR_SUPPORTED};

/// Error returned by fallible operations in this crate, such as invalid
/// dates, coordinates, time zones, astronomical calculations, or format strings.
///
/// This enum is `#[non_exhaustive]`, so a `match` needs a `_` arm. The
/// errors of formatting and reading text come only with the
/// `unstable-format` feature.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum Error {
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

    /// The month number is not 1–19, or 0 for Ayyám-i-Há
    #[error("month {0} is not in the range 1–19, or 0 for Ayyám-i-Há")]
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
    GregorianMonthInvalid(i8),

    /// Text is not a date in the form YYY-MM-DD, such as "183-14-05"
    #[error("{0:?} is not a date in the form YYY-MM-DD")]
    DateTextInvalid(String),

    /// Text is not a date and clock time in the form YYY-MM-DDTHH:MM:SS, such
    /// as "183-14-05T19:00:00"
    #[error("{0:?} is not a date and clock time in the form YYY-MM-DDTHH:MM:SS")]
    DateTimeTextInvalid(String),

    // The range
    /// The date passed in is not in the supported range
    #[error("the date is not supported: years must be 1–{LAST_YEAR_SUPPORTED} BE")]
    DateNotSupported,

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

    /// Text is a time zone that Jiff reads but that has no name or fixed
    /// offset of its own, such as `Etc/Unknown` or a POSIX rule
    #[cfg(any(feature = "serde", feature = "unstable-format"))]
    #[error("time zone {0:?} is not an IANA name or a fixed offset")]
    TimeZoneTextInvalid(String),

    /// A Chrono-Tz time zone cannot be loaded by Jiff
    #[cfg(feature = "chrono-compat")]
    #[error("time zone {name} cannot be converted")]
    TimeZoneConversion {
        /// The Internet Assigned Numbers Authority (IANA) time zone name
        name: String,

        /// Jiff's failure to load the zone
        #[source]
        source: jiff::Error,
    },

    /// A Jiff time zone cannot be represented by Chrono-Tz
    #[cfg(feature = "chrono-compat")]
    #[error("time zone {name} cannot be converted to Chrono-Tz")]
    ChronoTzConversion {
        /// The zone's Internet Assigned Numbers Authority (IANA) name, or its debug representation when unnamed
        name: String,

        /// Chrono-Tz's parse failure, or `None` when the zone has no IANA name
        #[source]
        source: Option<chrono_tz::ParseError>,
    },

    /// A Jiff failure with no more specific Badí‘ domain meaning
    #[error(transparent)]
    Jiff(#[from] jiff::Error),

    // The calculation
    /// An astronomical calculation, such as a sunset, failed; a failure in
    /// `solar-positioning` comes as its message
    #[error("astronomical calculation failed: {0}")]
    CalculationFailed(String),

    // Formatting and reading text (`unstable-format`)
    /// Text is not a latitude and longitude in the form that
    /// [`Coordinates`](crate::Coordinates) print
    #[cfg(feature = "unstable-format")]
    #[error("{0:?} is not a latitude and longitude in the form 12.0464S,77.0428W")]
    CoordinatesTextInvalid(String),

    /// Text is not a moment in the form a [`BadiMoment`](crate::BadiMoment)
    /// prints
    #[cfg(feature = "unstable-format")]
    #[error(
        "{0:?} is not a moment in a form such as 184-14-01T19:00:00-05:00[America/Lima](12.0464S,77.0428W)"
    )]
    MomentTextInvalid(String),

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

    /// Parts of the text disagree, such as a weekday that isn't the date's,
    /// or a moment's offset that isn't the time zone's then
    #[cfg(feature = "unstable-format")]
    #[error("parts of the text disagree")]
    TextConflicting,

    /// Text is left over after the format, from this position (in bytes)
    #[cfg(feature = "unstable-format")]
    #[error("text is left over after the format, from position {0}")]
    TextTooLong(usize),
}

/// Turns Jiff's own range failure into this crate's.
pub(crate) trait InRange<T> {
    /// [`Error::DateNotSupported`] if Jiff's value was out of range;
    /// any other Jiff error is kept.
    fn in_range(self) -> Result<T, Error>;
}

impl<T> InRange<T> for Result<T, jiff::Error> {
    fn in_range(self) -> Result<T, Error> {
        self.map_err(|error| {
            if error.is_range() {
                Error::DateNotSupported
            } else {
                Error::Jiff(error)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    //! Errors retain their domain meaning and third-party sources.

    use jiff::{civil::Date, tz::TimeZone};
    use std::assert_matches;

    use super::InRange;
    use crate::{BadiDate, BadiMonth, Coordinates, Error};

    #[test]
    fn errors_are_cloneable_and_keep_domain_meaning() {
        let error = BadiDate::new(181, BadiMonth::Baha, 20).unwrap_err();
        assert_matches!(
            error.clone(),
            Error::DayInvalid {
                month: BadiMonth::Baha,
                day: 20,
                days_in_month: 19,
            }
        );
        assert_matches!(
            BadiDate::new(1156, BadiMonth::Baha, 1),
            Err(Error::DateNotSupported)
        );
        assert_matches!(Coordinates::new(91.0, 0.0), Err(Error::LatitudeInvalid));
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
        assert_matches!(
            &error,
            Error::DayInvalid {
                month: BadiMonth::Baha,
                day: 20,
                days_in_month: 19,
            }
        );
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
        assert_matches!(&error, Error::MonthInvalid(20));
        assert_eq!(
            error.to_string(),
            "month 20 is not in the range 1–19, or 0 for Ayyám-i-Há"
        );
    }

    #[test]
    fn expected_jiff_range_failure_is_a_domain_error() {
        let no_such_day = Date::new(2026, 2, 29);
        assert_matches!(&no_such_day, Err(source) if source.is_range());
        assert_matches!(no_such_day.in_range(), Err(Error::DateNotSupported));
    }

    #[test]
    fn unexpected_jiff_failure_retains_its_value_and_clone() {
        let no_system_zone = TimeZone::try_system();
        assert_matches!(&no_system_zone, Err(source) if source.is_crate_feature());
        let error = no_system_zone.in_range().unwrap_err();
        match &error {
            Error::Jiff(source) => assert!(source.is_crate_feature()),
            other => panic!("expected a Jiff error, got {other:?}"),
        }
        assert_matches!(error.clone(), Error::Jiff(_));
    }

    #[test]
    fn date_not_supported_gives_the_range() {
        assert_eq!(
            Error::DateNotSupported.to_string(),
            "the date is not supported: years must be 1–1155 BE",
        );
    }
}
