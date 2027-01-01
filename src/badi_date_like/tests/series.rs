use std::{fmt::Debug, iter::FusedIterator};

use jiff::{Span, ToSpan, civil::Time};

use crate::{
    BadiDate, BadiDateLike, BadiMoment, BadiMonth, BahaiEvent, BahaiHolyDay, Location,
    test_support::{date_numbered as date, location, moment},
};

fn noon() -> Time {
    jiff::civil::time(12, 0, 0, 0)
}

fn nairobi() -> Location {
    location(-1.2921, 36.8219, jiff::tz::get!("Africa/Nairobi"))
}

fn assert_dates<T: BadiDateLike>(start: &T, period: Span, expected: &[BadiDate]) {
    let found: Vec<BadiDate> = start
        .series(period)
        .take(expected.len())
        .map(|value| value.date())
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn date_series_starts_at_start_and_runs_both_ways() {
    let start = date(183, 18, 18);
    assert_eq!(
        start.series(1.day()).take(3).collect::<Vec<_>>(),
        [start, date(183, 18, 19), date(183, 0, 1)]
    );
    assert_eq!(
        start.series(-1.day()).take(3).collect::<Vec<_>>(),
        [start, date(183, 18, 17), date(183, 18, 16)]
    );
}

#[test]
fn datetime_series_starts_at_start_and_runs_both_ways() {
    let at_noon = |day| date(183, 18, day).and_time(noon());
    let ayyamiha_1 = BadiDate::ayyamiha(183, 1).unwrap().and_time(noon());
    let start = at_noon(18);
    assert_eq!(
        start.series(1.day()).take(3).collect::<Vec<_>>(),
        [start, at_noon(19), ayyamiha_1]
    );
    assert_eq!(
        start.series(-1.day()).take(3).collect::<Vec<_>>(),
        [start, at_noon(17), at_noon(16)]
    );
}

#[test]
fn moment_series_starts_at_start_and_runs_both_ways() {
    let at_start = |year, month, day| BadiDate::new(year, month, day).unwrap().start(&nairobi());
    let start = at_start(183, BadiMonth::Mulk, 18);
    assert_eq!(
        start.series(1.day()).take(3).collect::<Vec<_>>(),
        [
            start.clone(),
            at_start(183, BadiMonth::Mulk, 19),
            at_start(183, BadiMonth::AyyamIHa, 1),
        ]
    );
    assert_eq!(
        start.series(-1.day()).take(3).collect::<Vec<_>>(),
        [
            start.clone(),
            at_start(183, BadiMonth::Mulk, 17),
            at_start(183, BadiMonth::Mulk, 16),
        ]
    );
}

#[test]
fn weekly_and_monthly_series_follow_calendar_arithmetic() {
    let start = date(183, 18, 18);
    let datetime = start.and_time(noon());
    let moment = start.start(&nairobi());
    for (period, expected) in [
        (1.week(), [start, date(183, 19, 2)]),
        (-1.week(), [start, date(183, 18, 11)]),
        (1.month(), [start, date(183, 19, 18)]),
        (-1.month(), [start, date(183, 17, 18)]),
    ] {
        assert_dates(&start, period, &expected);
        assert_dates(&datetime, period, &expected);
        assert_dates(&moment, period, &expected);
    }
}

// Years 182 and 187 have five Ayyám-i-Há days; the years between have four.
// Adding one year repeatedly would clamp day 5 to 4 and keep it there. Each
// step must instead multiply the period from the original start, reaching day
// 5 again in 187 (World Centre table).
#[test]
fn series_multiplies_each_period_from_the_start() {
    let start = BadiDate::ayyamiha(182, 5).unwrap();
    let expected = [
        start,
        BadiDate::ayyamiha(183, 4).unwrap(),
        BadiDate::ayyamiha(184, 4).unwrap(),
        BadiDate::ayyamiha(185, 4).unwrap(),
        BadiDate::ayyamiha(186, 4).unwrap(),
        BadiDate::ayyamiha(187, 5).unwrap(),
    ];
    assert_dates(&start, 1.year(), &expected);
    assert_dates(&start.and_time(noon()), 1.year(), &expected);
    assert_dates(&start.start(&nairobi()), 1.year(), &expected);
}

fn zero_repeats<T>(start: T)
where
    T: BadiDateLike + Debug + PartialEq,
{
    let found: Vec<T> = start.series(Span::new()).take(4).collect();
    assert_eq!(found, [start.clone(), start.clone(), start.clone(), start]);
}

#[test]
fn zero_period_repeats_every_type() {
    let start = date(183, 5, 7);
    zero_repeats(start);
    zero_repeats(start.and_time(noon()));
    zero_repeats(start.start(&nairobi()));
}

#[test]
fn subday_period_may_repeat_a_date() {
    let start = date(183, 5, 7);
    assert_eq!(
        start.series(6.hours()).take(5).collect::<Vec<_>>(),
        [start, start, start, start, date(183, 5, 8)]
    );
}

fn fused_at_end<I: FusedIterator>(mut series: I, expected_values: usize) {
    for _ in 0..expected_values {
        assert!(series.next().is_some());
    }
    for _ in 0..3 {
        assert!(series.next().is_none());
    }
}

#[test]
fn series_end_at_the_calendar_limits_and_are_fused() {
    let first = date(1, 1, 1);
    let last = date(1155, 19, 19);
    fused_at_end(first.series(-1.day()), 1);
    fused_at_end(last.series(1.day()), 1);
    fused_at_end(first.and_time(noon()).series(-1.day()), 1);
    fused_at_end(last.and_time(noon()).series(1.day()), 1);

    let auckland = location(-36.8485, 174.7633, jiff::tz::get!("Pacific/Auckland"));
    fused_at_end(first.start(&auckland).series(-1.day()), 1);
    fused_at_end(last.start(&auckland).series(1.day()), 1);
}

#[test]
fn previous_day_with_events_finds_the_nearest_event() {
    let (previous, events) = date(183, 1, 2).previous_day_with_events().unwrap();
    assert_eq!(previous, BadiDate::naw_ruz(183).unwrap());
    assert_eq!(
        events,
        std::collections::BTreeSet::from([
            BahaiEvent::Feast,
            BahaiEvent::HolyDay(BahaiHolyDay::NawRuz),
        ])
    );
}

#[test]
fn moment_series_skips_duplicate_instants_across_samoa_skipped_day() {
    let apia = location(-13.8333, -171.7667, jiff::tz::get!("Pacific/Apia"));
    let thursday = BadiMoment::at(moment("2011-12-29T12:00:00-10:00"), &apia).unwrap();
    let forward: Vec<BadiMoment> = thursday.series(1.day()).take(4).collect();
    assert_eq!(
        forward
            .iter()
            .map(BadiMoment::badi_date)
            .collect::<Vec<_>>(),
        [
            date(168, 15, 18),
            date(168, 16, 1),
            date(168, 16, 2),
            date(168, 16, 3),
        ]
    );
    assert!(forward.windows(2).all(|pair| pair[0] < pair[1]));

    let saturday = BadiMoment::at(moment("2011-12-31T12:00:00+14:00"), &apia).unwrap();
    let backward: Vec<BadiMoment> = saturday.series(-1.day()).take(3).collect();
    assert_eq!(
        backward
            .iter()
            .map(BadiMoment::badi_date)
            .collect::<Vec<_>>(),
        [date(168, 16, 1), date(168, 15, 18), date(168, 15, 17)]
    );
    assert!(backward.windows(2).all(|pair| pair[0] > pair[1]));
}
