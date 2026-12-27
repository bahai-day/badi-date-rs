//! A long jump costs about as much as a short one:
//! `cargo bench --bench long_jumps`. It fails if a long jump takes more than
//! 100 times its short one; stepping a day or a month at a time would take
//! thousands of times as long.

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::{Span, ToSpan};

const TIMES: u32 = 20_000;

/// How long `TIMES` jumps from `date` take.
fn time(date: BadiDate, jump: Span) -> Duration {
    let start = Instant::now();
    for _ in 0..TIMES {
        black_box(black_box(date).checked_add(black_box(jump)).unwrap());
    }
    start.elapsed()
}

fn main() {
    let first = BadiDate::constant(1, BadiMonth::Baha, 1);
    let last = BadiDate::constant(1155, BadiMonth::Ala, 19);
    for (date, short, long) in [
        (first, 1.day(), 400_000.days()),
        (last, -1.day(), -400_000.days()),
        (first, 1.month(), 20_000.months()),
        (last, -1.month(), -20_000.months()),
    ] {
        let (short_time, long_time) = (time(date, short), time(date, long));
        println!(
            "{date}: {:?} for {short}, {:?} for {long}",
            short_time / TIMES,
            long_time / TIMES
        );
        assert!(
            long_time < short_time * 100,
            "{long} takes more than 100 times as long as {short}"
        );
    }
}
