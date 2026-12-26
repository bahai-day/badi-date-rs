// Adding and subtracting Jiff's units, as Jiff does.
// Every answer is written out: from the World Centre table,
// from Jiff's own answer on the Gregorian calendar, or counted by hand.

use std::assert_matches;

use badi_date::{
    BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth, Coordinates,
    Location,
};
use jiff::{
    SignedDuration, ToSpan,
    civil::{Date, Time, date as gregorian},
    tz,
};

mod common;
use common::littleton;

/// Month 0 is Ayyám-i-Há.
fn badi(year: u16, month: u8, day: u16) -> BadiDate {
    BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
}

fn apia() -> Location {
    Location::new(
        Coordinates::new(-13.8333, -171.7667).unwrap(),
        tz::get!("Pacific/Apia"),
    )
}

/// The moment the clock at `place` shows `hour`:00 on `day`.
fn moment(place: &Location, day: Date, hour: i8) -> BadiMoment {
    let zoned = day
        .at(hour, 0, 0, 0)
        .to_zoned_datetime(place.time_zone().clone())
        .unwrap();
    BadiMoment::at(zoned, place).unwrap()
}

fn clock(moment: &BadiMoment) -> String {
    moment.zoned().datetime().to_string()
}

// 183 BE has 4 days of Ayyám-i-Há and 182 BE has 5 (World Centre table).
#[test]
fn units_are_badi_units() {
    // A day runs into Ayyám-i-Há; a month passes over it.
    assert_eq!(badi(183, 18, 19) + 1.day(), badi(183, 0, 1));
    assert_eq!(badi(183, 18, 19) + 1.month(), badi(183, 19, 19));
    assert_eq!(badi(183, 19, 19) - 1.month(), badi(183, 18, 19));
    // A month is not 19 days: 10 Mulk and 19 days is 6 ‘Alá’.
    assert_eq!(badi(183, 18, 10) + 1.month(), badi(183, 19, 10));
    assert_eq!(badi(183, 18, 10) + 19.days(), badi(183, 19, 6));
    assert_eq!(badi(183, 1, 1) + 1.week(), badi(183, 1, 8));
    // The same day next year; 5 Ayyám-i-Há becomes 4.
    assert_eq!(badi(183, 5, 7) + 1.year(), badi(184, 5, 7));
    assert_eq!(badi(182, 0, 5) + 1.year(), badi(183, 0, 4));
}

// As in Jiff: years and months first, then weeks and days.
#[test]
fn mixed_units_add_the_largest_first() {
    let span = 1.year().months(1).days(1);
    assert_eq!(badi(182, 18, 19) + span, badi(184, 1, 1));
    // From Ayyám-i-Há, a year and a month on is in ‘Alá’: day 5 is kept.
    assert_eq!(badi(182, 0, 5) + 1.year().months(1), badi(183, 19, 5));
    assert_eq!(badi(183, 1, 1) + 1.week().days(2), badi(183, 1, 10));
}

// As on Jiff's `Date`: only whole days of hours count.
#[test]
fn hours_on_a_date_count_in_whole_days() {
    let start = badi(183, 1, 1);
    let jiff = gregorian(2026, 3, 21);
    for span in [
        23.hours(),
        28.hours(),
        1.day().hours(49),
        -(23.hours()),
        -(24.hours()),
    ] {
        let expected = BadiDate::try_from(jiff + span).unwrap();
        assert_eq!(start + span, expected, "{span}");
    }
    for duration in [
        SignedDuration::from_hours(47),
        -SignedDuration::from_hours(48),
    ] {
        let expected = BadiDate::try_from(jiff + duration).unwrap();
        assert_eq!(start + duration, expected, "{duration}");
    }
    let two_days = std::time::Duration::from_secs(2 * 86_400);
    assert_eq!(start + two_days, badi(183, 1, 3));
    assert_eq!(start - two_days, badi(182, 19, 18));
}

#[test]
fn the_ends_of_the_calendar_are_errors() {
    let (first, last) = (badi(1, 1, 1), badi(1155, 19, 19));
    for span in [1.day(), 1.week(), 1.month(), 1.year(), 19_998.years()] {
        for result in [
            last.checked_add(span),
            first.checked_sub(span),
            first.checked_add(-span),
            last.checked_add_gregorian(span),
            first.checked_sub_gregorian(span),
        ] {
            assert_matches!(
                result,
                Err(BadiDateError::DateNotSupported),
                "{span}: {result:?}"
            );
        }
    }
    for duration in [SignedDuration::MAX, SignedDuration::MIN] {
        assert_matches!(
            first.checked_add(duration),
            Err(BadiDateError::DateNotSupported)
        );
        assert_matches!(
            first.checked_sub(duration),
            Err(BadiDateError::DateNotSupported)
        );
    }
    assert_matches!(
        first.checked_add(std::time::Duration::MAX),
        Err(BadiDateError::DateNotSupported)
    );
    assert_matches!(
        last.checked_sub(std::time::Duration::MAX),
        Err(BadiDateError::DateNotSupported)
    );
}

#[test]
#[should_panic]
fn plus_past_the_end_panics() {
    let _ = badi(1155, 19, 19) + 1.day();
}

#[test]
#[should_panic]
fn minus_past_the_start_panics() {
    let _ = badi(1, 1, 1) - 1.day();
}

// Naw-Rúz 183 is 21 March 2026 and Naw-Rúz 184 is 21 March 2027. 21 April is
// 31 days after 21 March: 13 Jalál. 10 Sulṭán 183 is 28 January 2027, so a
// month later is 28 February, 3 Ayyám-i-Há.
#[test]
fn gregorian_units_on_a_date() {
    let naw_ruz = badi(183, 1, 1);
    assert_eq!(
        naw_ruz.checked_add_gregorian(1.month()).unwrap(),
        badi(183, 2, 13)
    );
    assert_eq!(
        naw_ruz.checked_add_gregorian(1.year()).unwrap(),
        badi(184, 1, 1)
    );
    assert_eq!(
        badi(184, 1, 1).checked_sub_gregorian(1.year()).unwrap(),
        naw_ruz
    );
    assert_eq!(
        badi(183, 17, 10).checked_add_gregorian(1.month()).unwrap(),
        badi(183, 0, 3)
    );
}

#[test]
fn a_date_time_keeps_its_clock_time() {
    let seven = Time::constant(19, 0, 0, 0);
    let start = badi(183, 18, 19).and_time(seven);
    assert_eq!(start + 1.day(), badi(183, 0, 1).and_time(seven));
    assert_eq!(start + 1.month(), badi(183, 19, 19).and_time(seven));
    assert_eq!(start - 1.year(), badi(182, 18, 19).and_time(seven));
    let naw_ruz = badi(183, 1, 1).and_time(seven);
    assert_eq!(
        naw_ruz.checked_add_gregorian(1.month()).unwrap(),
        badi(183, 2, 13).and_time(seven)
    );
}

// With no place, sunset is unknown, so hours cannot be added.
#[test]
fn hours_on_a_date_time_are_an_error() {
    let start = badi(183, 1, 1).and_time(Time::constant(12, 0, 0, 0));
    let errors: Vec<Result<BadiDateTime, BadiDateError>> = vec![
        start.checked_add(1.hour()),
        start.checked_sub(1.minute()),
        start.checked_add(24.hours()),
        start.checked_add(1.day().hours(1)),
        start.checked_add(SignedDuration::from_hours(24)),
        start.checked_add_gregorian(1.hour()),
        start.checked_sub_gregorian(1.day().minutes(1)),
    ];
    for result in errors {
        assert_matches!(result, Err(BadiDateError::TimeNeedsLocation), "{result:?}");
    }
    assert_eq!(start.checked_add(SignedDuration::ZERO).unwrap(), start);
}

#[test]
#[should_panic]
fn plus_hours_on_a_date_time_panics() {
    let _ = badi(183, 1, 1).and_time(Time::constant(12, 0, 0, 0)) + 1.hour();
}

// Littleton's clock went forward an hour on 8 March 2026. A Badí‘ day later is
// as far through the next day, close to 24 hours on; a Gregorian day later is
// the same clock time; 24 hours are 24 hours.
#[test]
fn a_moment_over_a_clock_change() {
    let place = littleton();
    let noon = moment(&place, gregorian(2026, 3, 7), 12);
    let gregorian_day = noon.checked_add_gregorian(1.day()).unwrap();
    assert_eq!(clock(&gregorian_day), "2026-03-08T12:00:00");
    let hours = &noon + 24.hours();
    assert_eq!(clock(&hours), "2026-03-08T13:00:00");
    let badi_day = &noon + 1.day();
    assert_eq!(badi_day.date(), noon.date() + 1.day());
    let off = (badi_day.zoned().timestamp() - hours.zoned().timestamp()).abs();
    assert!(
        !off.is_zero() && off < SignedDuration::from_mins(3),
        "{badi_day:?}"
    );
}

// The Badí‘ day ends at sunset, 19:12 in Littleton on 20 March 2026.
#[test]
fn hours_on_a_moment_are_exact_and_cross_sunset() {
    let place = littleton();
    let six = moment(&place, gregorian(2026, 3, 20), 18);
    assert_eq!(six.date(), badi(182, 19, 19));
    let eight = &six + 2.hours();
    assert_eq!(clock(&eight), "2026-03-20T20:00:00");
    assert_eq!(eight.date(), badi(183, 1, 1));
    assert_eq!(&eight - 120.minutes(), six);
    // Days first, then hours: a day on from 18:00 is still before sunset.
    let mixed = &six + 1.day().hours(2);
    assert_eq!(mixed, (&six + 1.day()) + 2.hours());
    assert_eq!(mixed.date(), badi(183, 1, 2));
}

#[test]
fn a_moment_keeps_its_place_and_its_share_by_months_and_years() {
    let place = littleton();
    let start = badi(183, 18, 5).start(&place);
    assert_eq!(&start + 1.month(), badi(183, 19, 5).start(&place));
    assert_eq!(&start + 1.year(), badi(184, 18, 5).start(&place));
    assert_eq!((&start + 1.month()).location(), &place);
}

#[test]
fn the_assigning_operators() {
    let mut date = badi(183, 1, 1);
    date += 1.month();
    date -= 1.day();
    assert_eq!(date, badi(183, 1, 19));
    let mut date_time = date.and_time(Time::MIN);
    date_time += 1.day();
    assert_eq!(date_time.date(), badi(183, 2, 1));
    let mut noon = moment(&littleton(), gregorian(2026, 6, 1), 12);
    noon += SignedDuration::from_hours(1);
    noon -= 30.minutes();
    assert_eq!(clock(&noon), "2026-06-01T12:30:00");
}

#[test]
fn first_and_last_of_month() {
    assert_eq!(badi(183, 5, 7).first_of_month(), badi(183, 5, 1));
    assert_eq!(badi(183, 5, 7).last_of_month(), badi(183, 5, 19));
    assert_eq!(badi(182, 0, 2).first_of_month(), badi(182, 0, 1));
    assert_eq!(badi(182, 0, 2).last_of_month(), badi(182, 0, 5));
    assert_eq!(badi(183, 0, 2).last_of_month(), badi(183, 0, 4));
    let place = littleton();
    let start = badi(183, 5, 7).start(&place);
    assert_eq!(start.last_of_month(), badi(183, 5, 19).start(&place));
}

// Samoa's clock skipped Friday 30 December 2011, the day 19 Masá’il 168 ends
// on. The next real day is Saturday 31 December: 1 S͟haraf.
#[test]
fn a_date_that_never_happened_moves_to_the_next_real_day() {
    let place = apia();
    let (skipped, next) = (badi(168, 15, 19), badi(168, 16, 1));
    assert_eq!(Date::from(skipped), gregorian(2011, 12, 30));
    let noon = moment(&place, gregorian(2011, 12, 29), 12);

    let moved = noon.next_day().unwrap();
    assert_eq!(moved.date(), next);
    assert_eq!(moved.zoned().date(), gregorian(2011, 12, 31));
    // As Jiff does on the Gregorian calendar.
    let jiff = noon.checked_add_gregorian(1.day()).unwrap();
    assert_eq!(clock(&jiff), "2011-12-31T12:00:00");
    assert_eq!(jiff.date(), next);

    assert_eq!(skipped.start(&place), next.start(&place));
    assert_eq!(skipped.sunrise(&place), next.sunrise(&place));
    assert_eq!(skipped.solar_noon(&place), next.solar_noon(&place));
    assert_eq!(skipped.midnight(&place), next.midnight(&place));
    assert_eq!(clock(&skipped.midnight(&place)), "2011-12-31T00:00:00");
}

// As Jiff reads it.
#[test]
fn second_60_becomes_59() {
    let location = serde_json::to_string(&Location::TEHRAN).unwrap();
    for text in ["2016-12-31T23:59:60Z", "20161231T235960Z"] {
        let json = format!(r#"{{"moment":"{text}","location":{location}}}"#);
        let read: BadiMoment = serde_json::from_str(&json).unwrap();
        assert_eq!(read.zoned().timestamp().to_string(), "2016-12-31T23:59:59Z");
    }
    for text in ["23:59:60", "T235960"] {
        let json = format!(r#"{{"date":"173-16-02","time":"{text}"}}"#);
        let read: BadiDateTime = serde_json::from_str(&json).unwrap();
        assert_eq!(read.time(), Time::constant(23, 59, 59, 0));
    }
}
