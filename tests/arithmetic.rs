//! Adding and subtracting Jiff's units, as Jiff does. Every answer is written
//! out: from the World Centre table, from Jiff's own answer on the Gregorian
//! calendar, or counted by hand.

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
use common::place;

/// Month 0 is Ayyám-i-Há.
fn badi(year: u16, month: u8, day: u16) -> BadiDate {
    BadiDate::new(year, BadiMonth::try_from(month).unwrap(), day).unwrap()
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

/// `date` at `hour`:`minute`, with no place.
fn date_time(date: BadiDate, hour: i8, minute: i8) -> BadiDateTime {
    date.and_time(Time::constant(hour, minute, 0, 0))
}

// With no place, the date changes at 18:00: the evening comes first in a
// Badí‘ day, then the morning and the afternoon.
#[test]
fn hours_on_a_date_time_change_the_date_at_18() {
    let (tenth, eleventh) = (badi(183, 18, 10), badi(183, 18, 11));
    for (start, span, end) in [
        // Within a day, over midnight too.
        (date_time(tenth, 12, 0), 1.hour(), date_time(tenth, 13, 0)),
        (date_time(tenth, 19, 0), 6.hours(), date_time(tenth, 1, 0)),
        // Over 18:00, which is in the new day.
        (
            date_time(tenth, 17, 0),
            2.hours(),
            date_time(eleventh, 19, 0),
        ),
        (
            date_time(tenth, 17, 59),
            1.minute(),
            date_time(eleventh, 18, 0),
        ),
        // 24 hours are a day.
        (
            date_time(tenth, 17, 0),
            24.hours(),
            date_time(eleventh, 17, 0),
        ),
        (
            date_time(tenth, 18, 0),
            24.hours(),
            date_time(eleventh, 18, 0),
        ),
        // Days first, then hours.
        (
            date_time(tenth, 17, 0),
            1.day().hours(2),
            date_time(badi(183, 18, 12), 19, 0),
        ),
    ] {
        assert_eq!(start + span, end, "{start:?} + {span}");
        assert_eq!(end - span, start, "{end:?} - {span}");
    }
    let start = date_time(tenth, 17, 0);
    assert_eq!(start + SignedDuration::ZERO, start);
    assert_eq!(
        start + SignedDuration::from_hours(26),
        date_time(badi(183, 18, 12), 19, 0)
    );
}

// A month after 17:00 on 21 March 2026 is 17:00 on 21 April, 13 Jalál; 2
// hours later is past 18:00. A month before is 21 February, 16 Mulk 182.
#[test]
fn hours_on_a_date_time_by_gregorian_units() {
    let start = date_time(badi(183, 1, 1), 17, 0);
    let span = 1.month().hours(2);
    assert_eq!(
        start.checked_add_gregorian(span).unwrap(),
        date_time(badi(183, 2, 14), 19, 0)
    );
    assert_eq!(
        start.checked_sub_gregorian(span).unwrap(),
        date_time(badi(182, 18, 16), 15, 0)
    );
    assert_eq!(
        start
            .checked_add_gregorian(SignedDuration::from_hours(24))
            .unwrap(),
        date_time(badi(183, 1, 2), 17, 0)
    );
}

// In Iceland the day begins at 18:00 all year and the clock never changes, so
// a moment there, moved by exact time, shows the same date and time.
#[test]
fn hours_on_a_date_time_match_a_place_whose_day_begins_at_18() {
    let reykjavik = place(64.1466, -21.9426, "Atlantic/Reykjavik");
    for hour in 0..24 {
        let start = moment(&reykjavik, gregorian(2026, 3, 20), hour);
        for minutes in [1, 59, 60, 120, 360, 1_080, 1_439, 1_440, 1_441, 3_000] {
            for span in [minutes.minutes(), -minutes.minutes()] {
                assert_eq!(
                    start.local() + span,
                    (&start + span).local(),
                    "{hour}:00 {span}"
                );
            }
        }
    }
}

#[test]
fn hours_on_a_date_time_past_the_calendar_are_errors() {
    let first = date_time(badi(1, 1, 1), 18, 0);
    let last = date_time(badi(1155, 19, 19), 17, 0);
    assert_eq!(first + 6.hours(), date_time(badi(1, 1, 1), 0, 0));
    assert_eq!(last + 59.minutes(), date_time(badi(1155, 19, 19), 17, 59));
    for result in [
        first.checked_sub(1.minute()),
        last.checked_add(1.hour()),
        last.checked_add_gregorian(1.hour()),
        last.checked_add(SignedDuration::MAX),
        first.checked_add(SignedDuration::MIN),
    ] {
        assert_matches!(result, Err(BadiDateError::DateNotSupported), "{result:?}");
    }
}

/// Places on both sides of the equator and of the 60th parallels, with the
/// real Sun and with clock times.
fn places() -> [Location; 8] {
    [
        place(19.4326, -99.1332, "America/Mexico_City"),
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
            place(40.7128, -74.0060, "America/New_York"),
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
    let nairobi = place(-1.2921, 36.8219, "Africa/Nairobi");
    let mut noon = moment(&nairobi, gregorian(2026, 6, 1), 12);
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
    let start = badi(183, 5, 7).start(&Location::TEHRAN);
    assert_eq!(
        start.last_of_month(),
        badi(183, 5, 19).start(&Location::TEHRAN)
    );
}

// As Jiff reads it.
#[cfg(feature = "serde")]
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
