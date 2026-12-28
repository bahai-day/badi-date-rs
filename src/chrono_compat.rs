//! Opt-in interoperability with `chrono` and `chrono-tz` (requires the
//! `chrono-compat` Cargo feature).
//!
//! # Time zone rules
//!
//! `chrono-tz` 0.10 may bundle older IANA time zone rules than Jiff. When a
//! zone is converted by name with [`to_jiff_time_zone`], calculations use
//! Jiff's bundled rules. Converting a [`BadiMoment`] back to
//! `chrono::DateTime<chrono_tz::Tz>` preserves the exact instant, though
//! `chrono-tz` may display an older offset for that instant.

use chrono::{DateTime, NaiveTime, TimeDelta, TimeZone, Timelike};
use chrono_tz::Tz;
use jiff::{SignedDuration, Timestamp, civil::Time, tz::TimeZone as JiffTimeZone};

use crate::{BadiDateError, BadiMoment, Location, error::InRange, location::BUNDLED};

/// Converts a Chrono clock time to Jiff. A leap second, `23:59:60`, becomes
/// `23:59:59`, as when Jiff reads one.
pub fn to_jiff_time(time: NaiveTime) -> Time {
    Time::new(
        time.hour() as i8,
        time.minute() as i8,
        time.second() as i8,
        without_leap_second(time.nanosecond()),
    )
    .expect("a Chrono clock time without its leap second must be valid in Jiff")
}

/// Converts a Jiff clock time to Chrono.
pub fn to_chrono_time(time: Time) -> NaiveTime {
    NaiveTime::from_hms_nano_opt(
        time.hour() as u32,
        time.minute() as u32,
        time.second() as u32,
        time.subsec_nanosecond() as u32,
    )
    .expect("a Jiff clock time must be valid in Chrono")
}

/// Converts a Chrono duration to Jiff's signed, nanosecond-precise duration.
pub fn to_jiff_duration(duration: TimeDelta) -> SignedDuration {
    SignedDuration::new(duration.num_seconds(), duration.subsec_nanos())
}

/// Converts a Chrono-Tz zone to Jiff by its IANA name.
///
/// Calculations with the result use Jiff's bundled rules, not Chrono-Tz's
/// potentially stale rules.
pub fn to_jiff_time_zone(time_zone: Tz) -> Result<JiffTimeZone, BadiDateError> {
    time_zone_by_name(time_zone.name())
}

fn time_zone_by_name(name: &str) -> Result<JiffTimeZone, BadiDateError> {
    BUNDLED
        .get(name)
        .map_err(|source| BadiDateError::TimeZoneConversion {
            name: name.to_string(),
            source,
        })
}

/// Chrono writes a leap second as the second before it with 1,000,000,000
/// nanoseconds or more. Without them, the time is in the second before, and
/// the fraction stays.
fn without_leap_second(nanosecond: u32) -> i32 {
    (nanosecond % 1_000_000_000) as i32
}

impl BadiMoment {
    /// The Chrono moment at `location`, on Jiff's clock there.
    ///
    /// The location, not the input value's timezone, supplies the Badí‘
    /// coordinates and clock. A leap second becomes the second before it
    /// ([`to_jiff_time`]).
    pub fn at_chrono<T: TimeZone>(
        moment: DateTime<T>,
        location: &Location,
    ) -> Result<Self, BadiDateError> {
        let timestamp = Timestamp::new(
            moment.timestamp(),
            without_leap_second(moment.timestamp_subsec_nanos()),
        )
        .in_range()?;
        Self::at(timestamp, location)
    }
}

/// Converts to the same instant in Chrono-Tz when the Jiff zone has an IANA
/// name known to Chrono-Tz.
impl TryFrom<BadiMoment> for DateTime<Tz> {
    type Error = BadiDateError;

    fn try_from(moment: BadiMoment) -> Result<Self, Self::Error> {
        let timestamp = moment.zoned().timestamp();
        // The location's zone: before a place had a clock, the moment's own is
        // only an offset.
        let jiff_zone = moment.location().time_zone();
        let name = jiff_zone
            .iana_name()
            .ok_or_else(|| BadiDateError::ChronoTzConversion {
                name: format!("{jiff_zone:?}"),
                source: None,
            })?;
        let zone: Tz = name
            .parse()
            .map_err(|source| BadiDateError::ChronoTzConversion {
                name: name.to_string(),
                source: Some(source),
            })?;
        // Before 1970, Jiff counts the seconds and the fraction both below
        // zero; Chrono counts the fraction up from the second before.
        let nanoseconds = timestamp.as_nanosecond();
        DateTime::from_timestamp(
            nanoseconds.div_euclid(1_000_000_000) as i64,
            nanoseconds.rem_euclid(1_000_000_000) as u32,
        )
        .map(|utc| utc.with_timezone(&zone))
        .ok_or(BadiDateError::DateNotSupported)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;
    use std::error::Error as _;

    use super::*;

    // Casey, in 1900: 0:00 at +08:00, its first real clock, which it had from
    // 1969 (IANA, `antarctica`).
    #[test]
    fn a_moment_before_the_place_had_a_clock() {
        let casey = Location::new(
            crate::Coordinates::new(-66.2833, 110.5167).unwrap(),
            jiff::tz::get!("Antarctica/Casey"),
        );
        let expected: Timestamp = "1900-06-20T16:00:00Z".parse().unwrap();
        let moment = BadiMoment::at(expected, &casey).unwrap();
        assert_eq!(moment.time(), jiff::civil::Time::MIN);
        let chrono = DateTime::<Tz>::try_from(moment).unwrap();
        assert_eq!(chrono.timestamp(), expected.as_second());
        assert_eq!(chrono.timezone(), Tz::Antarctica__Casey);
    }

    #[test]
    fn jiff_zone_conversion_retains_name_source_and_clone() {
        let error = time_zone_by_name("Not/AZone").unwrap_err();
        let inner = match &error {
            BadiDateError::TimeZoneConversion { name, source } => {
                assert_eq!(name, "Not/AZone");
                source
            }
            other => panic!("expected a timezone conversion error, got {other:?}"),
        };
        let exposed = error
            .source()
            .and_then(|source| source.downcast_ref::<jiff::Error>())
            .expect("the Jiff source must be exposed");
        assert!(std::ptr::eq(inner, exposed));
        assert_matches!(error.clone(), BadiDateError::TimeZoneConversion { .. });
    }
}
