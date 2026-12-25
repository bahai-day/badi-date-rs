//! A Badí‘ date that never happens at a location.
//!
//! A few places moved across the International Date Line and their clocks
//! skipped a whole day. A Badí‘ date ends on a Gregorian day at sunset, so
//! the date that would have ended on the skipped day never happens there:
//! it begins and ends at the same sunset. Whole days skipped since 1844, in
//! the time zone database:
//!
//! - Philippines, Guam, Palau, Kosrae, Saipan: Tuesday 31 December 1844
//! - Kwajalein: Saturday 21 August 1993
//! - Kiribati (Line and Phoenix Islands): Saturday 31 December 1994
//! - Samoa and Tokelau: Friday 30 December 2011
//!
//! What this means for a program:
//!
//! - A calendar page, or anything that steps through dates without a
//!   location, uses `BadiDate`. It never meets this: the date exists
//!   in the calendar, only not at that place.
//! - A `BadiMoment` (a moment at a location) moved onto that date, by
//!   `next_day`, `add_days`, `next_feast` or any other move, returns
//!   `BadiDateError::DateNeverHappens`. A program stepping day by day at
//!   such a place handles it, for example by stepping one day further.
//! - A clock time placed on that date at that place returns `None`, as
//!   chrono does for a clock time that never happens.

use badi_date::{BadiDate, BadiDateError, BadiDateLike, BadiMoment, Coordinates, Location};
use jiff::{
    civil::{Date, Time},
    tz::TimeZone,
};

fn main() {
    let places: [(&str, f64, f64, TimeZone, &str); 4] = [
        (
            "Manila",
            14.5995,
            120.9842,
            jiff::tz::get!("Asia/Manila"),
            "1844-12-31",
        ),
        (
            "Kwajalein",
            8.7167,
            167.7333,
            jiff::tz::get!("Pacific/Kwajalein"),
            "1993-08-21",
        ),
        (
            "Kiritimati",
            1.8721,
            -157.4278,
            jiff::tz::get!("Pacific/Kiritimati"),
            "1994-12-31",
        ),
        (
            "Apia",
            -13.8333,
            -171.7667,
            jiff::tz::get!("Pacific/Apia"),
            "2011-12-30",
        ),
    ];
    for (name, latitude, longitude, tz, skipped) in places {
        let location = Location::new(Coordinates::new(latitude, longitude).unwrap(), tz.clone());
        let skipped: Date = skipped.parse().unwrap();
        let never = BadiDate::try_from(skipped).unwrap();
        println!("{name}: the clock skipped {skipped}, so {never} never happens there");

        // The date begins and ends at the same sunset: it has no moments.
        let start = never.start(location.clone()).unwrap();
        assert_eq!(start, never.end(location.clone()).unwrap());
        println!("  {never} begins and ends at {}", start.zoned());

        // Stepping through dates without a location never meets this.
        let before = never.previous_day().unwrap();
        assert_eq!(before.next_day().unwrap(), never);
        println!("  without a location: {before} → {never}, as in any calendar");

        // A moment at the location, moved onto that date, is an error.
        let noon_before = tz
            .to_zoned_datetime(Date::from(before).at(12, 0, 0, 0))
            .unwrap();
        let moment = BadiMoment::at(noon_before, location.clone()).unwrap();
        assert_eq!(moment.date(), before);
        let moved = moment.next_day();
        assert!(matches!(
            moved,
            Err(BadiDateError::DateNeverHappens(date)) if date == never
        ));
        println!("  at {name}: {before} → next day: {}", moved.unwrap_err());

        // Stepping day by day, a program steps one day further.
        let after = moment.add_days(2).unwrap();
        println!(
            "  at {name}: {before} → two days: {} at {}",
            after.date(),
            after.zoned()
        );

        // A clock time on that date, at that place, never happens.
        let noon = Time::new(12, 0, 0, 0).unwrap();
        let placed = never.and_time(noon).and_location(location.clone()).unwrap();
        assert!(matches!(placed, badi_date::LocalMoments::None));
        println!("  {noon} on {never} at {name}: none");
    }
}
