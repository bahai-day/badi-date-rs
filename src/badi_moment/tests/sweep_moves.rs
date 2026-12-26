use std::assert_matches;

use jiff::{SignedDuration, Timestamp, ToSpan};
// Moves of a `BadiMoment`, at the
// locations and seasons of the sunset sweep. A move keeps the share of the
// day: it lands on the date moved to, between its sunsets, as far through
// it as the moment was through its own date.
//
// The moments moved are at the edges of a date: its starting sunset, a
// nanosecond and a second after it, a second and a nanosecond before its
// ending sunset, and every ten minutes between, which crosses each
// daylight-saving change.

use crate::{BadiDate, BadiDateError, BadiDateLike, BadiMoment, Location};

use crate::test_support::{assert_moved, cases, day_at};

/// Whether `date` happens at `location`: a date that would end on a day
/// the clock skipped begins and ends at the same sunset.
fn happens(date: &BadiDate, location: Location) -> bool {
    date.start(&location) != date.end(&location).unwrap()
}

/// Moments at the edges of `date` at `location`, and every ten minutes.
fn moments_in(date: &BadiDate, location: Location) -> Vec<Timestamp> {
    let start = date.start(&location).zoned().timestamp();
    let end = date.end(&location).unwrap().zoned().timestamp();
    let mut moments = vec![
        start,
        start + SignedDuration::from_nanos(1),
        start + SignedDuration::from_secs(1),
        end - SignedDuration::from_secs(1),
        end - SignedDuration::from_nanos(1),
    ];
    let mut moment = start + SignedDuration::from_mins(10);
    while moment < end {
        moments.push(moment);
        moment += SignedDuration::from_mins(10);
    }
    moments
}

// One day forward onto each case's date, and one day back onto it.
#[test]
fn a_day_onto_each_date_keeps_the_share() {
    for (name, location, day) in cases() {
        let (date, _, _) = day_at(location.clone(), day);
        if !happens(&date, location.clone()) {
            continue;
        }
        for (neighbour, forward) in [
            (date.previous_day().unwrap(), true),
            (date.next_day().unwrap(), false),
        ] {
            if !happens(&neighbour, location.clone()) {
                continue;
            }
            for moment in moments_in(&neighbour, location.clone()) {
                let from = BadiMoment::at(moment, &location).unwrap();
                assert_eq!(from.date(), neighbour, "{name} {day}: {moment}");
                let moved = if forward {
                    from.next_day()
                } else {
                    from.previous_day()
                };
                let context = format!("{name} {day}: from {moment}, forward {forward}");
                assert_moved(&context, &from, moved, &date);
            }
        }
    }
}

// Known answers, worked out without the share: a moment at a date's
// starting sunset lands exactly on the next date's starting sunset, and the
// moment halfway through a date lands halfway through the next, rounded
// down to the nanosecond.
#[test]
fn sunset_lands_on_sunset_and_halfway_on_halfway() {
    for (name, location, day) in cases() {
        let (date, start, end) = day_at(location.clone(), day);
        let next = date.next_day().unwrap();
        if !happens(&date, location.clone()) || !happens(&next, location.clone()) {
            continue;
        }
        let next_start = next.start(&location).zoned().timestamp();
        let next_end = next.end(&location).unwrap().zoned().timestamp();
        let at_sunset = BadiMoment::at(start, &location)
            .unwrap()
            .next_day()
            .unwrap();
        assert_eq!(
            at_sunset.zoned().timestamp(),
            next_start,
            "{name} {day}: sunset"
        );
        // An even length, so halfway is a whole nanosecond.
        let length = (end - start).as_nanos();
        let length = length - length % 2;
        let halfway = BadiMoment::at(
            start + SignedDuration::from_nanos((length / 2) as i64),
            &location,
        )
        .unwrap()
        .next_day()
        .unwrap();
        // The day may be a nanosecond longer than `length`, so halfway is
        // within a nanosecond of half the next day.
        let next_length = (next_end - next_start).as_nanos();
        let expected = next_start + SignedDuration::from_nanos((next_length / 2) as i64);
        let gap = (halfway.zoned().timestamp() - expected).abs();
        assert!(
            gap <= SignedDuration::from_nanos(1),
            "{name} {day}: halfway landed {}, expected {expected}",
            halfway.zoned().timestamp()
        );
    }
}

// Long moves, and the moves to Feasts, Holy Days and Naw-Rúz, land on the
// date the same move gives on `BadiDate`, with the same share.
#[test]
fn every_move_keeps_the_share() {
    type Move = fn(&BadiMoment) -> Result<BadiMoment, crate::BadiDateError>;
    type NaiveMove = fn(&BadiDate) -> Result<BadiDate, crate::BadiDateError>;
    let moves: [(&str, Move, NaiveMove); 12] = [
        (
            "+19 days",
            |x| x.checked_add(19.days()),
            |x| x.checked_add(19.days()),
        ),
        (
            "-19 days",
            |x| x.checked_sub(19.days()),
            |x| x.checked_sub(19.days()),
        ),
        (
            "+365 days",
            |x| x.checked_add(365.days()),
            |x| x.checked_add(365.days()),
        ),
        (
            "+1000 days",
            |x| x.checked_add(1000.days()),
            |x| x.checked_add(1000.days()),
        ),
        (
            "-1000 days",
            |x| x.checked_sub(1000.days()),
            |x| x.checked_sub(1000.days()),
        ),
        (
            "+1 month",
            |x| x.checked_add(1.month()),
            |x| x.checked_add(1.month()),
        ),
        (
            "+1 year",
            |x| x.checked_add(1.year()),
            |x| x.checked_add(1.year()),
        ),
        ("next Feast", |x| x.next_feast(), |x| x.next_feast()),
        (
            "previous Feast",
            |x| x.previous_feast(),
            |x| x.previous_feast(),
        ),
        (
            "next Holy Day",
            |x| x.next_holy_day(),
            |x| x.next_holy_day(),
        ),
        ("next Naw-Rúz", |x| x.next_naw_ruz(), |x| x.next_naw_ruz()),
        ("day 1", |x| x.with_day(1), |x| x.with_day(1)),
    ];
    for (name, location, day) in cases() {
        let (date, _, _) = day_at(location.clone(), day);
        if !happens(&date, location.clone()) {
            continue;
        }
        for moment in moments_in(&date, location.clone()).into_iter().take(6) {
            let from = BadiMoment::at(moment, &location).unwrap();
            for (move_name, move_it, move_naive) in moves {
                let context = format!("{name} {day}: {move_name} from {moment}");
                // Out of the supported years, both moves fail alike.
                let Ok(target) = move_naive(&date) else {
                    assert_matches!(
                        move_it(&from),
                        Err(BadiDateError::DateNotSupported),
                        "{context}"
                    );
                    continue;
                };
                // A date the location's clock skipped gives the next that
                // happens there. No clock skipped two days together.
                let target = if happens(&target, location.clone()) {
                    target
                } else {
                    target.next_day().unwrap()
                };
                assert_moved(&context, &from, move_it(&from), &target);
            }
        }
    }
}

// A day forward and a day back lands where it began, to the nanosecond
// the share is rounded to each way.
#[test]
fn there_and_back() {
    for (name, location, day) in cases() {
        let (date, _, _) = day_at(location.clone(), day);
        let around = [date.previous_day().unwrap(), date.next_day().unwrap()];
        if !happens(&date, location.clone()) || around.iter().any(|d| !happens(d, location.clone()))
        {
            continue;
        }
        for moment in moments_in(&date, location.clone()) {
            let from = BadiMoment::at(moment, &location).unwrap();
            for back in [
                from.next_day().unwrap().previous_day().unwrap(),
                from.previous_day().unwrap().next_day().unwrap(),
            ] {
                let gap = (back.zoned().timestamp() - moment).abs();
                assert!(
                    gap <= SignedDuration::from_nanos(2),
                    "{name} {day}: {moment}, back at {}",
                    back.zoned().timestamp()
                );
            }
        }
    }
}
