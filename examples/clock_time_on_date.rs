//! A clock time on a Badí‘ date, at a location, can happen once, twice, three
//! or more times, or never.
//!
//! A Badí‘ date runs from one sunset to the next, and sunset moves a little
//! each day. So a clock time close to sunset can fall both just after the
//! date's starting sunset and just before its ending one (twice), or after
//! the ending one and before the starting one (never). A clock time far
//! from sunset, such as noon, happens once.
//!
//! The date's start and end (its sunsets) are always one moment each. Placing
//! a clock time on the date returns `LocalMoments`: `None`, `One`, `Two`, or
//! `Multiple`. A repeated civil day can produce three occurrences.

use badi_date::prelude::*;
use jiff::{Unit, civil::Time, tz};

fn main() {
    let istanbul = Location::new(
        Coordinates::new(41.0082, 28.9784).unwrap(),
        tz::get!("Europe/Istanbul"),
    );
    // In April the sunsets get later there, and in September earlier.
    for month in [BadiMonth::Jamal, BadiMonth::Mashiyyat] {
        let date = BadiDate::new(184, month, 1).unwrap();
        // The date's two sunsets: always one moment each.
        let start = date.start(&istanbul);
        let end = date.end(&istanbul).unwrap();
        println!("{date} in Istanbul");
        println!("  begins at sunset {}", start.zoned_date_time());
        println!("  ends at sunset   {}", end.zoned_date_time());

        // The clock time halfway between the two sunsets' clock times, and
        // noon, placed on the date: one moment, two or none.
        let (first, last) = (start.time(), end.time());
        let halfway = first + first.duration_until(last) / 2;
        let halfway = halfway.round(Unit::Second).unwrap();
        for time in [halfway, Time::constant(12, 0, 0, 0)] {
            match date.and_time(time).and_location(&istanbul).unwrap() {
                LocalMoments::One(moment) => {
                    println!("  {time} once: {}", moment.zoned_date_time())
                }
                LocalMoments::Two { earlier, later } => {
                    println!(
                        "  {time} twice: {} and {}",
                        earlier.zoned_date_time(),
                        later.zoned_date_time()
                    );
                }
                LocalMoments::Multiple(moments) => {
                    println!("  {time} {} times:", moments.len());
                    for moment in moments {
                        println!("    {}", moment.zoned_date_time());
                    }
                }
                LocalMoments::None => println!("  {time} never"),
            }
        }
    }
}
