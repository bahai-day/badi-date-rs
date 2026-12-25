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
//!
//! # Leap seconds
//!
//! Chrono represents leap seconds as `23:59:60` (nanoseconds ≥ 1,000,000,000),
//! which Jiff's POSIX time model cannot represent faithfully. This module
//! rejects leap seconds with [`BadiDateError::LeapSecondNotSupported`] rather
//! than silently clamping or normalizing them. See "Conversions" in
//! [`crate::design`] for details.

use chrono::{DateTime, NaiveTime, TimeDelta, TimeZone, Timelike};
use chrono_tz::Tz;
use jiff::{SignedDuration, Timestamp, civil::Time, tz::TimeZone as JiffTimeZone};

use crate::{BadiDateError, BadiMoment, Location, location::named_time_zone};

/// Converts a Chrono clock time to Jiff.
///
/// Chrono's `23:59:60` representation is rejected rather than clamped or
/// normalized. Callers wanting a lossy conversion must choose that policy
/// before calling this helper.
pub fn to_jiff_time(time: NaiveTime) -> Result<Time, BadiDateError> {
    reject_leap_second(time)?;
    Ok(Time::new(
        time.hour() as i8,
        time.minute() as i8,
        time.second() as i8,
        time.nanosecond() as i32,
    )
    .expect("a non-leap Chrono clock time must be valid in Jiff"))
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
    named_time_zone(name).map_err(|source| BadiDateError::TimeZoneConversion {
        name: name.to_string(),
        source,
    })
}

/// Chrono writes a leap second as 1,000,000,000 nanoseconds or more, on any
/// second: `with_nanosecond` and offsets with seconds move it off :59.
pub(crate) fn reject_leap_second(time: NaiveTime) -> Result<(), BadiDateError> {
    if time.nanosecond() >= 1_000_000_000 {
        Err(BadiDateError::LeapSecondNotSupported)
    } else {
        Ok(())
    }
}

impl BadiMoment {
    /// The Chrono moment at `location`, on Jiff's clock there.
    ///
    /// The location, not the input value's timezone, supplies the Badí‘
    /// coordinates and clock. Chrono leap seconds are rejected.
    pub fn at_chrono<T: TimeZone>(
        moment: DateTime<T>,
        location: &Location,
    ) -> Result<Self, BadiDateError> {
        reject_leap_second(moment.naive_utc().time())?;
        let timestamp = Timestamp::new(moment.timestamp(), moment.timestamp_subsec_nanos() as i32)
            .map_err(BadiDateError::from_jiff_range)?;
        Self::at(timestamp, location)
    }
}

/// Converts to the same instant in Chrono-Tz when the Jiff zone has an IANA
/// name known to Chrono-Tz.
impl TryFrom<BadiMoment> for DateTime<Tz> {
    type Error = BadiDateError;

    fn try_from(moment: BadiMoment) -> Result<Self, Self::Error> {
        let timestamp = moment.zoned().timestamp();
        let jiff_zone = moment.zoned().time_zone();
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
        DateTime::from_timestamp(timestamp.as_second(), timestamp.subsec_nanosecond() as u32)
            .map(|utc| utc.with_timezone(&zone))
            .ok_or(BadiDateError::DateNotSupported)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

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
        assert!(matches!(
            error.clone(),
            BadiDateError::TimeZoneConversion { .. }
        ));
    }
}
