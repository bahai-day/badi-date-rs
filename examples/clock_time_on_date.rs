//! A clock time on a Badí‘ date, at a location, can happen once, twice or
//! never.
//!
//! A Badí‘ date runs from one sunset to the next, and sunset moves a little
//! each day. So a clock time close to sunset can fall both just after the
//! date's starting sunset and just before its ending one (twice), or after
//! the ending one and before the starting one (never). A clock time far
//! from sunset, such as noon, happens once.
//!
//! The date's start and end (its sunsets) are always one moment each. Only
//! placing a clock time on the date can give two or none, so that returns
//! `LocalMoments`: `One`, `Two` or `None`.

use badi_date::{BadiDate, BadiMonth, Coordinates, Location};
use jiff::{civil::Time, tz};

fn main() {
    let littleton = Location::new(
        Coordinates::new(39.613319, -105.016647).unwrap(),
        tz::get!("America/Denver"),
    );
    let cases = [
        ("twice: sunsets getting later", BadiMonth::Jamal, 19, 51),
        (
            "never: sunsets getting earlier",
            BadiMonth::Mashiyyat,
            18,
            50,
        ),
        ("once: far from sunset", BadiMonth::Jamal, 12, 0),
    ];
    for (what, month, hour, minute) in cases {
        let date = BadiDate::new(183, month, 1).unwrap();
        let time = Time::new(hour as i8, minute as i8, 0, 0).unwrap();
        println!("{time} on {date} in Littleton ({what})");
        // The date's two sunsets: always one moment each.
        println!(
            "  date begins at sunset {}",
            date.start(littleton.clone()).unwrap().zoned()
        );
        println!(
            "  date ends at sunset   {}",
            date.end(littleton.clone()).unwrap().zoned()
        );
        // The clock time placed on the date: one moment, two or none.
        let placed = date.and_time(time).and_location(littleton.clone()).unwrap();
        println!(
            "  {time} on this date:  {:?}",
            placed.map(|moment| moment.zoned().clone())
        );
    }
}
