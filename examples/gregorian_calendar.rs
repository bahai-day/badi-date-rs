//! The Gregorian calendar for the current year, with Bahá’í events and today
//! highlighted.
//!
//! ```sh
//! cargo run --example gregorian_calendar -- Australia/Adelaide
//! ```
//!
//! Give your Internet Assigned Numbers Authority (IANA) time zone, such as
//! `Asia/Shanghai`, `Europe/Madrid` or
//! `America/Lima`, and
//! the example uses its main city. Without one, it uses Ṭihrán, the calendar's
//! point of reference.
//!
//! Each day can show `F` for a Nineteen Day Feast, `A` for Ayyám-i-Há, `~` for
//! the Fast, and `✦` for a Holy Day. Holy Day names are listed below each month.

use badi_date::langid;
use badi_date::prelude::*;
use jiff::{
    ToSpan,
    civil::{Date, Weekday},
    tz::TimeZone,
};

const CELL_WIDTH: usize = 8;
const WIDTH: usize = 7 * CELL_WIDTH;
const HIGHLIGHT: &str = "\x1b[1;7m";
const PLAIN: &str = "\x1b[0m";

fn centered(text: &str) -> String {
    format!("{text:^WIDTH$}")
}

fn markers(date: BadiDate) -> String {
    let events = date.events();
    let mut markers = String::new();
    if events.contains(&BahaiEvent::Feast) {
        markers.push('F');
    }
    if events.contains(&BahaiEvent::AyyamIHa) {
        markers.push('A');
    }
    if events.contains(&BahaiEvent::Fast) {
        markers.push('~');
    }
    if date.holy_day().is_some() {
        markers.push('✦');
    }
    markers
}

fn print_month(first: Date, today: Date) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", centered(&first.strftime("%B %Y").to_string()));
    println!(
        "{}",
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .map(|day| format!("{day:^CELL_WIDTH$}"))
            .concat()
    );

    let blank = " ".repeat(CELL_WIDTH);
    let blanks = first.weekday().since(Weekday::Sunday) as usize;
    let mut cells = vec![blank.clone(); blanks];
    let mut holy_days = Vec::new();
    let last = first.last_of_month();
    for day in first.series(1.day()).take_while(|day| *day <= last) {
        let badi = BadiDate::try_from(day)?;
        if let Some(c) = badi.holy_day() {
            holy_days.push((day.day(), c.holy_day().name(&langid!("en"))));
        }
        let cell = format!("{:2} {:<3}", day.day(), markers(badi));
        let cell = format!("{cell:<CELL_WIDTH$}");
        cells.push(if day == today {
            format!("{HIGHLIGHT}{cell}{PLAIN}")
        } else {
            cell
        });
    }
    cells.resize(cells.len().next_multiple_of(7), blank);
    for week in cells.chunks(7) {
        println!("{}", week.concat());
    }
    for (day, name) in holy_days {
        println!("  {day:2} ✦ {name}");
    }
    println!();
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let location = match std::env::args().nth(1) {
        Some(name) => Location::approximate_from_time_zone(TimeZone::get(&name)?)?,
        None => Location::TEHRAN,
    };
    let now = location.now();
    let today = now.zoned_date_time().date();
    let year = today.year();
    println!(
        "{year}. Today ({}): {today}\n",
        location.time_zone().iana_name().unwrap_or_default()
    );
    println!("F Feast   A Ayyám-i-Há   ~ Fast   ✦ Holy Day");
    println!("Holy Days are named below their months. Today is highlighted.\n");
    for month in 1..=12 {
        print_month(Date::new(year, month, 1)?, today)?;
    }
    Ok(())
}
