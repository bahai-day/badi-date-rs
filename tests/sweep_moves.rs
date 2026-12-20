//! Moves of a `BadiDateTime` ("Arithmetic" in docs/design.md), at the
//! locations and seasons of the sunset sweep. A move keeps the share of the
//! day: it lands on the date moved to, between its sunsets, as far through
//! it as the moment was through its own date.
//!
//! The moments moved are at the edges of a date: its starting sunset, a
//! nanosecond and a second after it, a second and a nanosecond before its
//! ending sunset, and every ten minutes between, which crosses each
//! daylight-saving change.

use badi_date::{
    BadiDateError, BadiDateLike, BadiDateTime, DayChangeAction, Location, NaiveBadiDate,
};
use chrono::{DateTime, TimeDelta};
use chrono_tz::Tz;

mod common;
use common::{assert_moved, cases, day_at};

/// Whether `date` happens at `location`: a date that would end on a day
/// the clock skipped begins and ends at the same sunset.
fn happens(date: &NaiveBadiDate, location: Location) -> bool {
    date.start(location).unwrap() != date.end(location).unwrap()
}

/// Moments at the edges of `date` at `location`, and every ten minutes.
fn moments_in(date: &NaiveBadiDate, location: Location) -> Vec<DateTime<Tz>> {
    let start = date.start(location).unwrap().datetime();
    let end = date.end(location).unwrap().datetime();
    let mut moments = vec![
        start,
        start + TimeDelta::nanoseconds(1),
        start + TimeDelta::seconds(1),
        end - TimeDelta::seconds(1),
        end - TimeDelta::nanoseconds(1),
    ];
    let mut moment = start + TimeDelta::minutes(10);
    while moment < end {
        moments.push(moment);
        moment += TimeDelta::minutes(10);
    }
    moments
}

// One day forward onto each case's date, and one day back onto it.
#[test]
fn a_day_onto_each_date_keeps_the_share() {
    for (name, location, day) in cases() {
        let (date, _, _) = day_at(location, day);
        if !happens(&date, location) {
            continue;
        }
        for (neighbour, forward) in [
            (date.previous_day().unwrap(), true),
            (date.next_day().unwrap(), false),
        ] {
            if !happens(&neighbour, location) {
                continue;
            }
            for moment in moments_in(&neighbour, location) {
                let from = BadiDateTime::at(moment, location).unwrap();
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
        let (date, start, end) = day_at(location, day);
        let next = date.next_day().unwrap();
        if !happens(&date, location) || !happens(&next, location) {
            continue;
        }
        let next_start = next.start(location).unwrap().datetime();
        let next_end = next.end(location).unwrap().datetime();
        let at_sunset = BadiDateTime::at(start, location)
            .unwrap()
            .next_day()
            .unwrap();
        assert_eq!(at_sunset.datetime(), next_start, "{name} {day}: sunset");
        // An even length, so halfway is a whole nanosecond.
        let length = (end - start).num_nanoseconds().unwrap();
        let length = length - length % 2;
        let halfway = BadiDateTime::at(start + TimeDelta::nanoseconds(length / 2), location)
            .unwrap()
            .next_day()
            .unwrap();
        // The day may be a nanosecond longer than `length`, so halfway is
        // within a nanosecond of half the next day.
        let next_length = (next_end - next_start).num_nanoseconds().unwrap();
        let expected = next_start + TimeDelta::nanoseconds(next_length / 2);
        let gap = (halfway.datetime() - expected).abs();
        assert!(
            gap <= TimeDelta::nanoseconds(1),
            "{name} {day}: halfway landed {}, expected {expected}",
            halfway.datetime()
        );
    }
}

// Long moves, and the moves to Feasts, Holy Days and Naw-Rúz, land on the
// date the same move gives on `NaiveBadiDate`, with the same share.
#[test]
fn every_move_keeps_the_share() {
    type Move = fn(&BadiDateTime) -> Result<BadiDateTime, badi_date::BadiDateError>;
    type NaiveMove = fn(&NaiveBadiDate) -> Result<NaiveBadiDate, badi_date::BadiDateError>;
    let moves: [(&str, Move, NaiveMove); 12] = [
        ("+19 days", |x| x.add_days(19), |x| x.add_days(19)),
        ("-19 days", |x| x.add_days(-19), |x| x.add_days(-19)),
        ("+365 days", |x| x.add_days(365), |x| x.add_days(365)),
        ("+1000 days", |x| x.add_days(1000), |x| x.add_days(1000)),
        ("-1000 days", |x| x.add_days(-1000), |x| x.add_days(-1000)),
        (
            "+1 month",
            |x| x.add_months(1, DayChangeAction::Keep, false),
            |x| x.add_months(1, DayChangeAction::Keep, false),
        ),
        ("+1 year", |x| x.add_years(1), |x| x.add_years(1)),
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
        let (date, _, _) = day_at(location, day);
        if !happens(&date, location) {
            continue;
        }
        for moment in moments_in(&date, location).into_iter().take(6) {
            let from = BadiDateTime::at(moment, location).unwrap();
            for (move_name, move_it, move_naive) in moves {
                let context = format!("{name} {day}: {move_name} from {moment}");
                // Out of the supported years, both moves fail alike.
                let Ok(target) = move_naive(&date) else {
                    assert!(
                        matches!(move_it(&from), Err(BadiDateError::DateNotSupported)),
                        "{context}"
                    );
                    continue;
                };
                // A date the location's clock skipped never happens there.
                if !happens(&target, location) {
                    assert!(
                        matches!(move_it(&from), Err(BadiDateError::DateNeverHappens(ref never)) if *never == target),
                        "{context}"
                    );
                    continue;
                }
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
        let (date, _, _) = day_at(location, day);
        let around = [date.previous_day().unwrap(), date.next_day().unwrap()];
        if !happens(&date, location) || around.iter().any(|d| !happens(d, location)) {
            continue;
        }
        for moment in moments_in(&date, location) {
            let from = BadiDateTime::at(moment, location).unwrap();
            for back in [
                from.next_day().unwrap().previous_day().unwrap(),
                from.previous_day().unwrap().next_day().unwrap(),
            ] {
                let gap = (back.datetime() - moment).abs();
                assert!(
                    gap <= TimeDelta::nanoseconds(2),
                    "{name} {day}: {moment}, back at {}",
                    back.datetime()
                );
            }
        }
    }
}
