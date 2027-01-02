//! The Badí‘ calendar for the current year, month by month, with today
//! highlighted.
//!
//! ```sh
//! cargo run --example badi_calendar -- Pacific/Auckland
//! ```
//!
//! A Badí‘ day begins at sunset, so today's date depends on where you are.
//! Give your Internet Assigned Numbers Authority (IANA) time zone, such as
//! `Asia/Shanghai`, `Europe/Madrid` or
//! `America/Lima`, and
//! the example uses its main city. Without one, it uses Ṭihrán, the
//! calendar's point of reference.
//!
//! Under each month are the Gregorian days its first and last dates end on,
//! and the weekdays, from Jalál (Saturday) to Istiqlál (Friday).

use badi_date::prelude::*;
use jiff::{civil::Date, tz::TimeZone};

/// A month's width in columns: seven days of three.
const WIDTH: usize = 7 * 3;

/// A month's height in lines: three of headings and four weeks.
const HEIGHT: usize = 3 + 4;

/// Bold, with the terminal's text and background colors swapped.
const HIGHLIGHT: &str = "\x1b[1;7m";
const PLAIN: &str = "\x1b[0m";

/// Centers `text` over a month. The line that joins two letters, as in
/// S͟haraf, is a character of its own but takes no column.
fn centered(text: &str) -> String {
    let width = WIDTH + text.matches('\u{35F}').count();
    format!("{text:^width$}")
}

/// The month that begins on `first`, as `HEIGHT` lines of `WIDTH` columns.
fn month_lines(first: BadiDate, today: BadiDate) -> Vec<String> {
    let last = first.last_of_month();
    let [from, to] = [first, last].map(|date| Date::from(date).strftime("%-d %b"));
    let mut lines = vec![
        centered(first.month().transliteration()),
        centered(&format!("{from} – {to}")),
        " Sa Su Mo Tu We Th Fr".to_string(),
    ];

    // The first week starts with a blank for each weekday before day 1.
    let blanks = usize::from(first.weekday().number()) - 1;
    let mut days = vec!["   ".to_string(); blanks];
    for date in first.iter_days().take_while(|date| *date <= last) {
        let day = date.day();
        days.push(if date == today {
            format!(" {HIGHLIGHT}{day:2}{PLAIN}")
        } else {
            format!("{day:3}")
        });
    }
    days.resize((HEIGHT - lines.len()) * 7, "   ".to_string());
    lines.extend(days.chunks(7).map(<[String]>::concat));
    lines
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let location = match std::env::args().nth(1) {
        Some(name) => Location::approximate_from_time_zone(TimeZone::get(&name)?)?,
        None => Location::TEHRAN,
    };
    let today = location.now().badi_date();
    let year = today.year();
    println!(
        "{year} BE. Today ({}): {} {}\n",
        location.time_zone().iana_name().unwrap_or_default(),
        today.day(),
        today.month().transliteration(),
    );

    // Three months across.
    for row in BadiMonth::ALL.chunks(3) {
        let mut months = Vec::new();
        for month in row {
            months.push(month_lines(BadiDate::new(year, *month, 1)?, today));
        }
        for line in 0..HEIGHT {
            let across: Vec<_> = months.iter().map(|month| month[line].as_str()).collect();
            println!("{}", across.join("   "));
        }
        println!();
    }
    Ok(())
}
