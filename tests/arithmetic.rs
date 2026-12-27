// Adding and subtracting Jiff's units, as Jiff does.
// Every answer is written out: from the World Centre table,
// from Jiff's own answer on the Gregorian calendar, or counted by hand.

use std::assert_matches;

use badi_date::{
    BadiArithmetic, BadiDate, BadiDateError, BadiDateLike, BadiDateTime, BadiMoment, BadiMonth,
    Location,
};
use jiff::{
    SignedDuration, ToSpan,
    civil::{Date, Time, date as gregorian},
};

mod common;
use common::{littleton, place};

/// Month 0 is Ayyám-i-Há.
fn badi(year: u16, month: u8, day: u16) -> BadiDate {
    BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
}

fn apia() -> Location {
    place(-13.8333, -171.7667, "Pacific/Apia")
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

/// Places on both sides of the equator and of the 60th parallels, with the
/// real Sun and with clock times.
fn places() -> [Location; 8] {
    [
        littleton(),
        Location::TEHRAN,
        place(-1.2921, 36.8219, "Africa/Nairobi"),
        place(-33.4489, -70.6693, "America/Santiago"),
        place(-36.8485, 174.7633, "Pacific/Auckland"),
        place(51.5074, -0.1278, "Europe/London"),
        place(61.2181, -149.9003, "America/Anchorage"),
        place(-72.0117, 2.5350, "Antarctica/Troll"),
    ]
}

// Clocks that changed in 2026 (IANA): forward an hour, forward at midnight,
// forward 30 minutes, and back an hour. A Badí‘ day later is as far through
// the next day, close to 24 hours on; a Gregorian day later is the same clock
// time; 24 hours are 24 hours.
#[test]
fn a_moment_over_a_clock_change() {
    for (place, day_before, same_clock, day_of_hours) in [
        (
            littleton(),
            gregorian(2026, 3, 7),
            "2026-03-08T12:00:00",
            "2026-03-08T13:00:00",
        ),
        (
            place(51.5074, -0.1278, "Europe/London"),
            gregorian(2026, 3, 28),
            "2026-03-29T12:00:00",
            "2026-03-29T13:00:00",
        ),
        (
            place(-33.4489, -70.6693, "America/Santiago"),
            gregorian(2026, 9, 5),
            "2026-09-06T12:00:00",
            "2026-09-06T13:00:00",
        ),
        (
            place(-31.5553, 159.0821, "Australia/Lord_Howe"),
            gregorian(2026, 10, 3),
            "2026-10-04T12:00:00",
            "2026-10-04T12:30:00",
        ),
        (
            place(-33.8688, 151.2093, "Australia/Sydney"),
            gregorian(2026, 4, 4),
            "2026-04-05T12:00:00",
            "2026-04-05T11:00:00",
        ),
    ] {
        let noon = moment(&place, day_before, 12);
        for gregorian_day in [
            noon.checked_add_gregorian(1.day()),
            noon.checked_add_gregorian(1.week())
                .and_then(|week| week.checked_sub_gregorian(6.days())),
        ] {
            assert_eq!(clock(&gregorian_day.unwrap()), same_clock);
        }
        let hours = &noon + 24.hours();
        assert_eq!(clock(&hours), day_of_hours);
        // Hours are exact on the Gregorian calendar too.
        for duration in [24.hours().into(), SignedDuration::from_hours(24).into()] {
            let duration: BadiArithmetic = duration;
            assert_eq!(noon.checked_add_gregorian(duration).unwrap(), hours);
        }
        let badi_day = &noon + 1.day();
        assert_eq!(badi_day.date(), noon.date() + 1.day());
        let off = (badi_day.zoned().timestamp() - hours.zoned().timestamp()).abs();
        assert!(
            !off.is_zero() && off < SignedDuration::from_mins(3),
            "{badi_day:?}"
        );
    }
}

// The Badí‘ day ends at sunset, which on 20 March 2026 is between 18:00 and
// 20:00 on each of these clocks; in Alaska at 19:00, 18:00 standard time.
#[test]
fn hours_on_a_moment_are_exact_and_cross_sunset() {
    for place in places() {
        // Troll's day ends at 18:00 exactly, so 17:00 is before it.
        let hour = if place.coordinates().latitude() < -60.0 {
            17
        } else {
            18
        };
        let before = moment(&place, gregorian(2026, 3, 20), hour);
        assert_eq!(before.date(), badi(182, 19, 19), "{place:?}");
        let after = &before + 2.hours();
        assert_eq!(clock(&after), format!("2026-03-20T{}:00:00", hour + 2));
        assert_eq!(after.date(), badi(183, 1, 1), "{place:?}");
        assert_eq!(&after - 120.minutes(), before);
        // Days first, then hours: a day on, it is still before sunset.
        let mixed = &before + 1.day().hours(2);
        assert_eq!(mixed, (&before + 1.day()) + 2.hours());
        assert_eq!(mixed.date(), badi(183, 1, 2), "{place:?}");
    }
}

#[test]
fn a_moment_keeps_its_place_and_its_share_by_months_and_years() {
    for place in places() {
        let start = badi(183, 18, 5).start(&place);
        assert_eq!(&start + 1.month(), badi(183, 19, 5).start(&place));
        assert_eq!(&start + 1.year(), badi(184, 18, 5).start(&place));
        assert_eq!((&start + 1.month()).location(), &place);
    }
}

// Each kind of amount can be passed by reference, and gives what it gives by
// value: 1 day after Naw-Rúz 183 is 2 Bahá.
#[test]
#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "the references are what is tested"
)]
fn amounts_by_reference() {
    let naw_ruz = badi(183, 1, 1);
    let next = badi(183, 1, 2);
    assert_eq!(naw_ruz.checked_add(&1.day()).unwrap(), next);
    assert_eq!(
        naw_ruz
            .checked_add(&SignedDuration::from_hours(24))
            .unwrap(),
        next
    );
    assert_eq!(
        naw_ruz
            .checked_add(&std::time::Duration::from_secs(86_400))
            .unwrap(),
        next
    );
    assert_eq!(next.checked_sub(&1.day()).unwrap(), naw_ruz);
}

// A length of time moves a date on the Gregorian calendar by its whole days,
// as Jiff's own dates move.
#[test]
fn a_length_of_time_on_the_gregorian_calendar() {
    let naw_ruz = badi(183, 1, 1);
    for (hours, expected) in [(23, naw_ruz), (47, badi(183, 1, 2)), (48, badi(183, 1, 3))] {
        let length = SignedDuration::from_hours(hours);
        assert_eq!(naw_ruz.checked_add_gregorian(length).unwrap(), expected);
        assert_eq!(
            Date::from(expected),
            gregorian(2026, 3, 21).checked_add(length).unwrap()
        );
    }
    assert_matches!(
        naw_ruz.checked_add_gregorian(SignedDuration::MAX),
        Err(BadiDateError::DateNotSupported)
    );
}

// `+` and `-` panic on what `checked_add` and `checked_sub` refuse, for each
// type.
#[test]
#[should_panic(expected = "cannot add to the date")]
fn plus_past_the_end_panics_on_a_moment() {
    let _ = badi(1155, 19, 19).start(&place(-36.8485, 174.7633, "Pacific/Auckland")) + 1.day();
}

#[test]
#[should_panic(expected = "cannot subtract from the date")]
fn minus_past_the_start_panics_on_a_moment() {
    let _ = badi(1, 1, 1).start(&place(-13.8333, -171.7667, "Pacific/Apia")) - 1.day();
}

#[test]
#[should_panic(expected = "cannot subtract from the date")]
fn minus_past_the_start_panics_on_a_date_time() {
    let _ = badi(1, 1, 1).and_time(Time::MIN) - 1.day();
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
    assert_eq!(
        skipped.standard_midnight(&place),
        next.standard_midnight(&place)
    );
    // 0:00 standard time: Samoa was on daylight saving time.
    assert_eq!(
        clock(&skipped.standard_midnight(&place)),
        "2011-12-31T01:00:00"
    );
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
