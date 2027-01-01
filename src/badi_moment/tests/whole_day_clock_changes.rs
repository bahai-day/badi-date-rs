//! Moves onto and off dates at a location whose clock skipped or repeated a
//! day. What is asked of a skipped date itself: `tests/edges.rs`.
//!
//! Samoa moved across the International Date Line at midnight on Thursday
//! 29 December 2011 (International Date Line Act 2011, quoted in the time
//! zone database, `australasia`): its clocks went from Thursday to Saturday,
//! and Friday 30 December never happened there. So the Badí‘ date that would
//! end on it, 19 Masá’il 168, never happens there either, and 1 S͟haraf 168
//! runs from Thursday's sunset to Saturday's, one whole day.
//!
//! Alaska went the other way in 1867: Anchorage's clocks went from 14:31:37
//! on 19 October back to 14:31:37 on 18 October (time zone database,
//! `northamerica`, America/Anchorage), so that day happened twice. Beyond
//! 60° the day begins at 18:00, so the date that ends on 19 October runs from
//! the first 18:00 on 18 October to 18:00 on 19 October: two whole days, as
//! the clock repeated one.

use jiff::{SignedDuration, Timestamp, ToSpan, civil::Time};

use crate::{
    BadiDate, BadiDateLike, BadiMoment, BadiMonth, Location,
    test_support::{assert_moved, day_at, ending, location, moment},
};

#[test]
fn a_move_onto_the_skipped_date_lands_on_the_next() {
    let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
    let masail_19 = BadiDate::new(168, BadiMonth::Masail, 19).unwrap();
    let sharaf_1 = BadiDate::new(168, BadiMonth::Sharaf, 1).unwrap();
    let thursday = BadiMoment::at(moment("2011-12-29T12:00:00-10:00"), &apia).unwrap();
    assert_eq!(thursday.badi_date().next_day().unwrap(), masail_19);
    // 1 S͟haraf is one whole day long, so noon lands near noon.
    for days in [1, 2] {
        let next = thursday.checked_add(days.days());
        assert_moved("1 S͟haraf", &thursday, next, &sharaf_1);
    }
    // Back from 1 S͟haraf, the skipped date gives 1 S͟haraf again, as Jiff's
    // `yesterday` gives Saturday again.
    let saturday = BadiMoment::at(moment("2011-12-31T12:00:00+14:00"), &apia).unwrap();
    assert_eq!(saturday.previous_day().unwrap().badi_date(), sharaf_1);
    assert_eq!(
        saturday.zoned_date_time().yesterday().unwrap().date(),
        saturday.zoned_date_time().date()
    );
}

fn anchorage() -> Location {
    location(61.2181, -149.9003, jiff::tz::get!("America/Anchorage"))
}

/// 18:00 on `day` at Anchorage's clock offset before the change (+14:00:24)
/// or after it (−9:59:36).
fn anchorage_six(day: &str, before_change: bool) -> Timestamp {
    let offset = if before_change {
        "+14:00:24"
    } else {
        "-09:59:36"
    };
    moment(&format!("{day}T18:00:00{offset}"))
}

// A day onto the two-day date, and off it, keeps the share: the middle of
// a one-day date lands a whole day into the two-day one, and back.
#[test]
fn moves_onto_and_off_a_date_of_two_days() {
    let middle = anchorage_six("1867-10-17", true) + SignedDuration::from_hours(12);
    let from = BadiMoment::at(middle, &anchorage()).unwrap();
    assert_eq!(from.badi_date(), ending("1867-10-18"));
    assert_moved("onto", &from, from.next_day(), &ending("1867-10-19"));
    let onto = from.next_day().unwrap();
    assert_eq!(
        onto.zoned_date_time().timestamp(),
        anchorage_six("1867-10-18", true) + SignedDuration::from_hours(24)
    );
    assert_moved("off", &onto, onto.next_day(), &ending("1867-10-20"));
    assert_eq!(
        onto.previous_day().unwrap().zoned_date_time().timestamp(),
        middle
    );
}

// The 180th meridian with a clock on each side of the date line: the same
// sunsets, and the date on the UTC+12 side one day ahead.
#[test]
fn the_date_line_names_the_same_sunset_twice() {
    let east = location(0.0, 180.0, jiff::tz::get!("Etc/GMT-12"));
    let west = location(0.0, -180.0, jiff::tz::get!("Etc/GMT+12"));
    let first = moment("2026-01-01T00:00:00Z");
    for step in 0..400 {
        let moment = first + SignedDuration::from_mins(1_301 * step);
        let ahead = BadiMoment::at(moment, &east).unwrap();
        let behind = BadiMoment::at(moment, &west).unwrap();
        assert_eq!(ahead.start(), behind.start(), "{moment}");
        assert_eq!(
            ahead.badi_date(),
            behind.badi_date().next_day().unwrap(),
            "{moment}"
        );
    }
}

#[test]
fn a_repeated_day_makes_a_date_of_two_days() {
    let span = |day: &str| {
        let (_, start, end) = day_at(&anchorage(), day);
        (start, end)
    };
    assert_eq!(
        span("1867-10-18"),
        (
            anchorage_six("1867-10-17", true),
            anchorage_six("1867-10-18", true)
        )
    );
    assert_eq!(
        span("1867-10-19"),
        (
            anchorage_six("1867-10-18", true),
            anchorage_six("1867-10-19", false)
        )
    );
    assert_eq!(
        span("1867-10-20"),
        (
            anchorage_six("1867-10-19", false),
            anchorage_six("1867-10-20", false)
        )
    );
    // 20:00 on 18 October, the first time and the second, is the same date.
    for before_change in [true, false] {
        let evening = anchorage_six("1867-10-18", before_change) + SignedDuration::from_hours(2);
        let badi = BadiMoment::at(evening, &anchorage()).unwrap();
        assert_eq!(badi.badi_date(), ending("1867-10-19"), "{evening}");
    }
}

// Samoa and American Samoa repeated 4 July 1892, and Rarotonga repeated
// 25 December 1899, on crossing the date line (time zone database,
// `australasia`). Each Badí‘ date includes the repeated civil day and the next
// one. The expected UTC values come from resolving each civil date and wall
// time independently with Jiff's `TimeZone::to_ambiguous_timestamp`.
#[test]
fn a_repeated_civil_day_preserves_all_three_moments() {
    for (place, date, clock, expected) in [
        (
            location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia")),
            BadiDate::new(49, BadiMonth::Rahmat, 12).unwrap(),
            Time::new(17, 44, 22, 132_686_137).unwrap(),
            [
                moment("1892-07-04T05:11:18.132686137Z"),
                moment("1892-07-05T05:11:18.132686137Z"),
                moment("1892-07-06T05:11:18.132686137Z"),
            ],
        ),
        (
            location(-14.2740, -170.7046, jiff::tz::get!("Pacific/Pago_Pago")),
            BadiDate::new(49, BadiMonth::Rahmat, 12).unwrap(),
            Time::new(17, 43, 19, 247_467_994).unwrap(),
            [
                moment("1892-07-04T05:06:07.247467994Z"),
                moment("1892-07-05T05:06:07.247467994Z"),
                moment("1892-07-06T05:06:07.247467994Z"),
            ],
        ),
        (
            location(-21.2367, -159.7777, jiff::tz::get!("Pacific/Rarotonga")),
            BadiDate::new(56, BadiMonth::Masail, 15).unwrap(),
            Time::new(18, 42, 50, 814_889_430).unwrap(),
            [
                moment("1899-12-25T05:21:54.814889430Z"),
                moment("1899-12-26T05:21:54.814889430Z"),
                moment("1899-12-27T05:21:54.814889430Z"),
            ],
        ),
    ] {
        let found: Vec<_> = date
            .and_time(clock)
            .and_location(&place)
            .unwrap()
            .into_iter()
            .map(|moment| moment.zoned_date_time().timestamp())
            .collect();
        assert_eq!(found, expected, "{date} in {place:?}");

        let middle = BadiMoment::at(expected[1], &place).unwrap();
        assert_eq!(middle.local().date(), date);
        assert_eq!(middle.local().time(), clock);
        let round_trip: Vec<_> = middle
            .local()
            .and_location(&place)
            .unwrap()
            .into_iter()
            .map(|moment| moment.zoned_date_time().timestamp())
            .collect();
        assert_eq!(round_trip, expected, "middle moment in {place:?}");
    }
}
