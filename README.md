# badi-date

[![crates.io](https://img.shields.io/crates/v/badi-date.svg)](https://crates.io/crates/badi-date)
[![docs.rs](https://img.shields.io/docsrs/badi-date)](https://docs.rs/badi-date)
[![License: MIT](https://img.shields.io/crates/l/badi-date.svg)](LICENSE)

<!-- cargo-rdme start -->

Rust implementation of the Badí‘ (Bahá’í) calendar.

Convert between Badí‘ and Gregorian dates, perform arithmetic in either
calendar, find local sunset and sunrise for observance, and look up the
Bahá’í [Holy Days](#the-holy-days), [Nineteen Day Feasts](#the-nineteen-day-feast),
[Ayyám-i-Há](#ayyám-i-há), and [the Fast](#the-fast) for years 1 to 1155 of
the [Bahá’í Era](#origins-and-the-calendar-year) (B.E., March 1844 to March
2999). Terms used here are explained in
[Understanding the Badí‘ calendar](#understanding-the-badí-calendar).

Upgrading from 0.2? See the [0.3 migration guide](https://docs.rs/badi-date/latest/badi_date/migration_0_3/).
Chrono and Chrono-Tz are deprecated and no longer maintained; the optional
[`chrono-compat`](#cargo-features) feature converts between them and this
crate.

## Contents

- [Quick start](#quick-start)
- [Using the library](#using-the-library)
  - [Choosing a type](#choosing-a-type)
  - [Constructing and converting dates](#constructing-and-converting-dates)
  - [Today, locations, and time zones](#today-locations-and-time-zones)
  - [Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events)
  - [Arithmetic and iteration](#arithmetic-and-iteration)
  - [Scheduling a local time](#scheduling-a-local-time)
  - [Edge cases](#edge-cases)
  - [Formatting and parsing](#formatting-and-parsing)
  - [Errors and validation](#errors-and-validation)
- [Understanding the Badí‘ calendar](#understanding-the-badí-calendar)
  - [Origins and the calendar year](#origins-and-the-calendar-year)
  - [The day](#the-day)
  - [The week](#the-week)
  - [The 19 months](#the-19-months)
  - [Ayyám-i-Há](#ayyám-i-há)
  - [The Fast](#the-fast)
  - [The Nineteen Day Feast](#the-nineteen-day-feast)
  - [The Holy Days](#the-holy-days)
  - [Naw-Rúz](#naw-rúz)
  - [The Twin Holy Birthdays](#the-twin-holy-birthdays)
  - [Cycles of years](#cycles-of-years)
  - [How the dates are set](#how-the-dates-are-set)
  - [Supported years and confirmation](#supported-years-and-confirmation)
- [Runnable examples](#runnable-examples)
- [Cargo features](#cargo-features)
- [Development](#development)
- [Further reading](#further-reading)

## Quick start

Add `badi-date` and [Jiff](https://docs.rs/jiff) to your project. Jiff supplies
the Gregorian dates, time zones, and time spans the crate works with:

```sh
cargo add badi-date@0.3 jiff@1
```

A [Badí‘ day](#the-day) runs from **sunset to sunset**, and its Gregorian date
is the day on which it **ends**. [Naw-Rúz](#naw-rúz) 184 BE (the Bahá’í New
Year) is listed as 21 March 2027, so it begins at local sunset on 20 March.
This program converts a Gregorian date to Badí‘, checks its [Holy Day](#the-holy-days),
and finds when it begins in Nairobi:

```rust
use badi_date::{BadiDate, BadiDateLike, BahaiHolyDay, Coordinates, Location};
use jiff::{civil::Date, tz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let naw_ruz = BadiDate::try_from(Date::new(2027, 3, 21)?)?;
    assert_eq!(naw_ruz, BadiDate::naw_ruz(184)?);
    assert_eq!(naw_ruz.holy_day(), Some(BahaiHolyDay::NawRuz));
    assert_eq!(naw_ruz.to_string(), "184-01-01");

    let nairobi = Location::new(
        Coordinates::new(-1.2921, 36.8219)?,
        tz::get!("Africa/Nairobi"),
    );
    let start = naw_ruz.start(&nairobi);
    assert_eq!(start.zoned().date(), Date::new(2027, 3, 20)?);
    println!("Naw-Rúz begins at {}", start.zoned());
    println!("Today in Nairobi: {}", nairobi.now().date());

    let gregorian = Date::from(naw_ruz);
    assert_eq!(gregorian, Date::new(2027, 3, 21)?);
    Ok(())
}
```

Common next steps:

- Pick the right type for a date, a date with a wall-clock time, or an exact
  instant at a place: [Choosing a type](#choosing-a-type).
- Find [Holy Days, Feasts, Ayyám-i-Há, and days of the Fast](#finding-holy-days-feasts-and-events)
  in a month or date range.
- Turn a clock time on a Badí‘ date into an actual moment:
  [Scheduling a local time](#scheduling-a-local-time).
- Format dates as `"5 Qawl 183"` or Arabic text, or parse them back:
  [Formatting and parsing](#formatting-and-parsing).
- Learn the calendar's months, observances, and date rules:
  [Understanding the Badí‘ calendar](#understanding-the-badí-calendar).

## Using the library

### Choosing a type

| Type | Use it for | Jiff counterpart |
|---|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | A [Badí‘ date](#the-day) without a time or place, such as 1 Bahá 184 | [`jiff::civil::Date`](https://docs.rs/jiff/latest/jiff/civil/date/struct.Date.html) |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | A Badí‘ date and a wall-clock time with no particular place, such as `184-06-16 13:06` | [`jiff::civil::DateTime`](https://docs.rs/jiff/latest/jiff/civil/datetime/struct.DateTime.html) |
| [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) | An exact instant at a [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) (coordinates and a time zone), such as sunset in Vancouver | [`jiff::ZonedDateTime`](https://docs.rs/jiff/latest/jiff/zoned/struct.ZonedDateTime.html) |

Import the [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) trait for methods shared by all three types:
components (`year`, `month`, `day`, `weekday`), [observances](#the-holy-days)
(`holy_day`, `next_feast`, `events`, `is_work_suspended`), and
[calendar arithmetic](#arithmetic-and-iteration) (`checked_add`, `series`).
For everyday imports, `use badi_date::prelude::*;` brings in the main types
and traits via [`prelude`](https://docs.rs/badi-date/latest/badi_date/prelude/).

A [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) pairs [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) (latitude and longitude, for the Sun's
position) with an IANA time zone (for the local clock). Create one with
[`Location::new`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.new) and pass it to methods such as [`BadiDate::start`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.start).

### Constructing and converting dates

Build dates from Badí‘ components, from [Naw-Rúz](#naw-rúz) of a year, or from
[Ayyám-i-Há](#ayyám-i-há); convert to and from Gregorian dates; and read
components through [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html):

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::civil::Date;

let day_one = BadiDate::ayyamiha(183, 1)?;
assert_eq!(day_one.month(), BadiMonth::AyyamIHa);
assert_eq!(day_one.day(), 1);
assert_eq!(day_one.to_string(), "183-00-01");

let naw_ruz = BadiDate::naw_ruz(183)?;
assert_eq!(naw_ruz, BadiDate::new(183, BadiMonth::Baha, 1)?);
assert_eq!(naw_ruz.day_of_year(), 1);

let second_day = BadiDate::from_day_of_year(183, 2)?;
assert_eq!(second_day, BadiDate::new(183, BadiMonth::Baha, 2)?);

let gregorian = Date::new(2026, 3, 21)?;
assert_eq!(BadiDate::try_from(gregorian)?, naw_ruz);
assert_eq!(Date::from(naw_ruz), gregorian);
```

Also available: `BadiDate::try_from` checks that the Gregorian day falls in
[the supported years](#supported-years-and-confirmation) and converts to the
Badí‘ date ending on it. With a timestamp instead of a calendar date, use
[`BadiMoment::at`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.at) to find the Badí‘ day in progress at an exact instant at a
given [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) (see [Today, locations, and time zones](#today-locations-and-time-zones)).
For text input and output such as `"183-14-05"`, see
[Formatting and parsing](#formatting-and-parsing).

### Today, locations, and time zones

A Badí‘ date has one Gregorian date worldwide, but **which Badí‘ day is in
progress right now** depends on local sunset. [`Location::now`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.now) returns a
[`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) for the current instant at that location, and
[`BadiMoment::at`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.at) does the same for any timestamp (`location.now().date()` is
today's Badí‘ date there). If you know only the time zone,
[`Location::approximate_from_time_zone`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.approximate_from_time_zone) uses its main city; check or set
[`Location::is_approximate`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.is_approximate) so readers know the coordinates are approximate.

- **Sunrise and sunset for observance.** [`Location::sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunset) and
  [`Location::sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunrise) give the times the calendar uses. They follow the Sun,
  except where [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) sets a community's own fixed clock times or
  beyond 60° north or south, where 18:00 replaces sunset and 06:00 replaces
  sunrise (see [The day](#the-day) for the high-latitude principle and
  [how clock regions are determined](https://github.com/bahai-day/badi-date-rs/blob/main/tools/clock-regions/README.md)).
  [`Location::clock_region`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.clock_region) reports which clock region applies at a location.
- **Astronomical sunrise and sunset.** [`Location::real_sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunrise) and
  [`Location::real_sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunset) always compute the Sun's position with
  [`solar-positioning`](https://docs.rs/solar-positioning), using the
  [US Naval Observatory definition](https://aa.usno.navy.mil/faq/RST_defs)
  (the Sun's center 50′ below a sea-level horizon). They return `Ok(None)`
  when the Sun never sets or never rises. On a `BadiMoment`,
  `real_sunrise()` and `real_sunset()` return `Option<ZonedDateTime>`, and
  `day_duration()` gives the length of that Badí‘ day from sunset to sunset.
- **Noon and midnight.** `solar_noon` and `solar_midnight` follow the Sun
  (`Location::solar_noon(day)` or `moment.solar_noon()`).
  `moment.standard_noon()` and `moment.standard_midnight()` use 12:00 and
  00:00 in standard time — with one hour of daylight saving, the clock reads
  13:00 and 01:00. On a Badí‘ date, midnight comes before noon.

```rust
use badi_date::{Coordinates, Location};
use jiff::{civil::Date, tz};

let vancouver = Location::new(
    Coordinates::new(49.2827, -123.1207)?,
    tz::get!("America/Vancouver"),
);

let sunset = vancouver.sunset(Date::new(2026, 6, 21)?)?;
let sunrise = vancouver.sunrise(Date::new(2026, 6, 22)?)?;
assert_eq!(sunset.date(), Date::new(2026, 6, 21)?);
assert_eq!(sunrise.date(), Date::new(2026, 6, 22)?);

let kathmandu = Location::approximate_from_time_zone(tz::get!("Asia/Kathmandu"))?;
assert!(kathmandu.is_approximate());
```

### Finding Holy Days, Feasts, and events

The calendar's observances are the 11 [Holy Days](#the-holy-days), the 19
[Nineteen Day Feasts](#the-nineteen-day-feast), the intercalary days of
[Ayyám-i-Há](#ayyám-i-há), and the 19 days of [the Fast](#the-fast).
Each is represented by a [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) variant (`Feast`, `Fast`, `AyyamIHa`,
or `HolyDay(BahaiHolyDay)`).

For a single date, [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) methods answer most questions directly:
`holy_day()` returns `Option<BahaiHolyDay>`, `is_feast()` and
`is_work_suspended()` return `bool`, and `events()` returns a
`BTreeSet<BahaiEvent>`. One date can carry several events — [Naw-Rúz](#naw-rúz)
(1 Bahá) is both a Feast and a Holy Day. For nearby observances, use
`next_feast`, `previous_feast`, `next_holy_day`, `previous_holy_day`,
`next_naw_ruz`, and `previous_naw_ruz` (all return `Result`, failing at the
supported range limits), or `next_day_with_events` and `previous_day_with_events`.

To list observances over a month or range, use the [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) constructors:

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth, BahaiEvent, BahaiHolyDay};

let naw_ruz = BadiDate::naw_ruz(183)?;
let events = naw_ruz.events();
assert!(events.contains(&BahaiEvent::Feast));
assert!(events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz)));
assert!(naw_ruz.is_work_suspended());
assert_eq!(naw_ruz.next_holy_day()?, BadiDate::new(183, BadiMonth::Jalal, 13)?);

// Every date in March 2026 (Gregorian) that has an observance:
let march = BahaiEvent::in_gregorian_month(2026, 3)?;
assert!(march.iter().any(|(date, events)| {
    *date == naw_ruz && events.contains(&BahaiEvent::HolyDay(BahaiHolyDay::NawRuz))
}));

// Every date with an observance in a Badí‘ month, or in an inclusive range:
let qawl = BahaiEvent::in_month(183, BadiMonth::Qawl)?;
assert_eq!(qawl[0].0, BadiDate::new(183, BadiMonth::Qawl, 1)?);
assert!(BahaiEvent::between(naw_ruz, naw_ruz.next_day()?).len() >= 1);
```

For the dates of a specific Holy Day in a specific year, [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html)
also offers [`BahaiHolyDay::badi_date`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html#method.badi_date) and [`BahaiHolyDay::gregorian_date`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html#method.gregorian_date).

### Arithmetic and iteration

Add and subtract Jiff's `ToSpan` units (`1.day()`, `1.month()`, `1.year()`).
Units are read in **Badí‘ calendar units** unless the method name includes
`gregorian`:

- **Day and week:** one day, or seven days. Days of [Ayyám-i-Há](#ayyám-i-há) count.
- **Month:** the same day of the next of the [19 months](#the-19-months), passing
  over Ayyám-i-Há. A month after Ayyám-i-Há is ‘Alá’; a month back from
  Ayyám-i-Há is Mulk.
- **Year:** the same day of the next year. For example, 5 Ayyám-i-Há becomes
  4 Ayyám-i-Há when moving into a year with only four intercalary days.

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::ToSpan;

let mulk = BadiDate::new(183, BadiMonth::Mulk, 10)?;
assert_eq!(mulk + 1.month(), BadiDate::new(183, BadiMonth::Ala, 10)?);
assert_eq!(
    mulk.checked_add_gregorian(1.month())?,
    BadiDate::new(183, BadiMonth::Ala, 15)?,
);
```

How smaller units behave differs by type (for example, on a `BadiDateTime`
without a location, an hour span rolls the date at 18:00, and on a
`BadiMoment` a span in months or days keeps the proportional position within
the Badí‘ day). See the [Adding and subtracting](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#adding-and-subtracting)
section of [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) for the exact rules and other calendar notes.

Use `checked_add` / `checked_sub` and `checked_add_gregorian` /
`checked_sub_gregorian` for fallible arithmetic: they return [`Error`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html) if the
result leaves years 1–1155 BE. The `+` and `-` operators panic outside that
range.

Use [`BadiDateLike::series`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#tymethod.series) to iterate forward or backward by a period; each
value is calculated from the starting value rather than accumulated from the
last. [`BadiDate::iter_days`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.iter_days) iterates consecutive days forward. Use
`next_day` and `previous_day` for one-step cursor-style browsing:

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::ToSpan;

let start = BadiDate::naw_ruz(185)?;
let forward: Vec<_> = start.series(1.month()).take(3).collect();
assert_eq!(forward, [
    start,
    BadiDate::new(185, BadiMonth::Jalal, 1)?,
    BadiDate::new(185, BadiMonth::Jamal, 1)?,
]);

let backward: Vec<_> = start.series(-1.day()).take(2).collect();
assert_eq!(backward, [start, BadiDate::new(184, BadiMonth::Ala, 19)?]);
```

### Scheduling a local time

A Badí‘ date starts at one local sunset and ends at the next
(see [The day](#the-day)), so it is not always 24 hours long. As a result, a
wall-clock time on that date can happen once, twice, or never:

- **In spring, sunset is later each day.** If sunset is at 19:00 today and
  19:02 tomorrow, the Badí‘ date lasts 24 hours and 2 minutes, and 19:01
  occurs twice: once just after the date begins, and again just before it ends.
- **In fall, sunset is earlier each day.** If sunset is at 19:02 today and
  19:00 tomorrow, the date lasts 23 hours and 58 minutes, and 19:01 never
  occurs during it.
- **Daylight saving time** removes an hour on the spring-forward date and
  repeats an hour on the fall-back date.
- **A clock that repeats a civil day** can make a wall-clock time near sunset
  occur three times.

Because of this, combining a date and a clock time with a place returns
[`LocalMoments`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html): call [`BadiDate::and_time`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.and_time) then
[`BadiDateTime::and_location`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html#method.and_location), or use the shorthand
[`Location::at`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.at) (`location.at(year, month, day, time)`). Use
[`LocalMoments::one`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html#method.one) when you expect exactly one match, or
[`LocalMoments::earliest`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html#method.earliest) and [`LocalMoments::latest`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html#method.latest) to pick one among
several:

```rust
use badi_date::{BadiDate, Coordinates, Location};
use jiff::{civil::{Date, Time}, tz};

let sao_paulo = Location::new(
    Coordinates::new(-23.5505, -46.6333)?,
    tz::get!("America/Sao_Paulo"),
);
let naw_ruz = BadiDate::naw_ruz(184)?;
let seven_pm = Time::new(19, 0, 0, 0)?;
let moments = naw_ruz.and_time(seven_pm).and_location(&sao_paulo)?;

// In São Paulo, 19:00 falls on the opening evening of Naw-Rúz.
let meeting = moments.one().expect("one meeting time on this date");
assert_eq!(meeting.zoned().date(), Date::new(2027, 3, 20)?);
```

### Edge cases

- **Skipped dates.** Samoa skipped 30 December 2011. The Badí‘ date
  ending on that day never occurred there. Moving a [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) to
  a skipped date takes it to the next date observed there.
- **Before a location had a clock.** For dates before an Antarctic
  station opened, for example, the crate uses the station's first
  standard time.
- **Leap seconds.** Leap second `60` becomes `59` when read from text
  or JSON, and also when converted from Chrono.
- **Sunset after midnight.** The crate does not represent a sunset after
  midnight. In Fairbanks, Alaska, for example, the Sun sets around 00:48
  in late June. The Badí‘ day there begins at a fixed clock time.

### Formatting and parsing

Every [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) displays in the numeric form `year-month-day`, zero-padded
as `YYY-MM-DD`, with month `00` for [Ayyám-i-Há](#ayyám-i-há). `FromStr`
(`str::parse`) reads that same form back. `BadiDateTime` and `BadiMoment` also
implement `Display`.

```rust
use badi_date::BadiDate;

let date: BadiDate = "183-14-05".parse()?;
assert_eq!(date.to_string(), "183-14-05");

let ayyam_i_ha: BadiDate = "184-00-03".parse()?;
assert_eq!(ayyam_i_ha.to_string(), "184-00-03");
```

With the `unstable-format` Cargo feature (see [Cargo features](#cargo-features)),
format dates, date-times, and moments with built-in or custom patterns in
English or Arabic (month names from [the 19 months](#the-19-months), weekdays
from [the week](#the-week)), and parse text back with `BadiDate::parse_from_str`
and `BadiDate::parse_from_str_localized`:

```rust
use badi_date::format::DateFormat;
use badi_date::{BadiDate, BadiMonth, langid};

let date = BadiDate::new(183, BadiMonth::Qawl, 5)?;
assert_eq!(date.format(&DateFormat::DAY_MONTH_YEAR).to_string(), "5 Qawl 183");
assert_eq!(
    BadiDate::parse_from_str("5 Qawl 183", &DateFormat::DAY_MONTH_YEAR)?,
    date,
);

let format = DateFormat::parse("%A, %-d %B (%=B) %Y")?;
assert_eq!(
    date.format(&format).to_string(),
    "Istiqlál, 5 Qawl (Speech) 183"
);
assert_eq!(
    date.format_localized(&format, &langid!("ar")).to_string(),
    "استقلال, 5 قول (قول) 183"
);
```

See the [`format` module](https://docs.rs/badi-date/latest/badi_date/format/) for all format codes and constants.

### Errors and validation

Fallible constructors and methods return `Result` with the crate's [`Error`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html) type:

- [`BadiDate::new`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.new) and `Coordinates::new` validate user input.
  In a `const` context, `BadiDate::constant` and `Coordinates::constant`
  panic at compile time on invalid values (and panic at runtime if called
  with invalid values).
- Arithmetic (`checked_add`, `checked_sub`, and their `gregorian` variants)
  returns [`Error::DateNotSupported`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html#variant.DateNotSupported) when the result falls outside years
  1–1155 BE; constructors reject years and days outside their valid ranges
  with specific [`Error`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html) variants.
- Lookups that may have nothing to find return `Option` instead: `holy_day()`
  returns `None` on an ordinary day, and `real_sunset` returns `Ok(None)` when
  the Sun does not set.

## Understanding the Badí‘ calendar

The Bahá’í calendar, known as the Badí‘ calendar, is a solar calendar. This
part explains its structure, its observances, and how its dates are fixed;
each section links to the crate types that model it. The rules come from
Bahá’u’lláh’s [Kitáb-i-Aqdas](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5),
the official [Bahá’í calendar page](https://www.bahai.org/action/devotional-life/calendar),
and the Universal House of Justice’s [message of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
to the Bahá’ís of the World.

### Origins and the calendar year

As [bahai.org](https://www.bahai.org/action/devotional-life/calendar) states:

> The Bahá’í calendar, known as the Badí‘ calendar, was introduced by the Báb.
> Bahá’u’lláh confirmed and adopted this calendar, fixing its commencement at
> the year of the Báb’s declaration in 1844.

Year 1 of the Bahá’í Era (designated **B.E.**) began at sunset on 20 March
1844; its first day, 1 Bahá, corresponds to 21 March 1844. In the words of
the Universal House of Justice:

> The Báb introduced the calendar and its broad pattern of periods and cycles,
> months and days. Bahá’u’lláh provided essential clarifications and additions.
> Aspects were elucidated by ‘Abdu’l‑Bahá, and arrangements for its adoption
> in the West were put in place at the direction of Shoghi Effendi, as
> described in the volumes of *The Bahá’í World*.

Because the Bahá’í Era was inaugurated by twin Founders — Bahá’u’lláh and the
Báb — the [Holy Days](#the-holy-days) include events related to the birth,
declaration, and passing of both. A Badí‘ year consists of **19 months of
19 days each** (361 days), plus four or five [intercalary days](#ayyám-i-há)
called Ayyám-i-Há, which precede the month of [the Fast](#the-fast), ‘Alá’,
and lead up to [Naw-Rúz](#naw-rúz), the first day of the next year. Years
group into [cycles of 19 and 361 years](#cycles-of-years).

### The day

According to [bahai.org](https://www.bahai.org/action/devotional-life/calendar),
“a day is the period from sunset to sunset”. A Nineteen Day Feast, Holy Day,
or other observance therefore **begins at local sunset on the evening before**
its listed Gregorian date: Naw-Rúz on 21 March is marked from sunset on
20 March to sunset on 21 March. In this crate, a [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) is identified by
the Gregorian date on which it ends (`Date::from(date)`), and
[`BadiDate::start`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.start) at a [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) gives its opening sunset.

In regions of high latitude where days and nights grow long, times are
gauged by clocks. Bahá’u’lláh writes in the
[Kitáb-i-Aqdas, ¶10](https://www.bahai.org/r/151718082):

> In regions where the days and nights grow long, let times of prayer be
> gauged by clocks and other instruments that mark the passage of the hours.

Its notes explain that this provision refers to territories in the extreme
north and south and applies also to fasting
([Kitáb-i-Aqdas notes, note 17](https://www.bahai.org/r/810122249)).
How `badi-date` applies clock times — [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) community rules and the
18:00 / 06:00 fallback beyond 60° — is under
[Today, locations, and time zones](#today-locations-and-time-zones).

### The week

The week has **7 days**, from Jalál (Saturday) to Istiqlál (Friday). Each day
has an Arabic name and a meaning; use [`BadiWeekday`](https://docs.rs/badi-date/latest/badi_date/enum.BadiWeekday.html) and the [`Named`](https://docs.rs/badi-date/latest/badi_date/trait.Named.html) trait
to read them, or `date.weekday()` on any type implementing [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html).
A Badí‘ date’s weekday matches the Gregorian day on which it ends. Names,
order, and meanings are from *The Bahá’í World*, volume 17, p. 388
([text](https://bahai.works/Bah%C3%A1%E2%80%99%C3%AD_World/Volume_17/Bah%C3%A1%E2%80%99%C3%AD_calendar,_festivals_and_dates_of_historical_significance)):

| Number | Day | Meaning | Gregorian day |
|---|---|---|---|
| 1 | Jalál | Glory | Saturday |
| 2 | Jamál | Beauty | Sunday |
| 3 | Kamál | Perfection | Monday |
| 4 | Fiḍál | Grace | Tuesday |
| 5 | ‘Idál | Justice | Wednesday |
| 6 | Istijlál | Majesty | Thursday |
| 7 | Istiqlál | Independence | Friday |

### The 19 months

The Báb named each of the [19 months](https://www.bahai.org/action/devotional-life/calendar)
after attributes of God. Months are numbered 1 to 19 in [`BadiMonth`](https://docs.rs/badi-date/latest/badi_date/enum.BadiMonth.html) (from
`BadiMonth::Baha` to `BadiMonth::Ala`); use the [`Named`](https://docs.rs/badi-date/latest/badi_date/trait.Named.html) trait for a month’s
transliterated name (`month.transliteration()`) or English meaning
(`month.meaning(&langid!("en"))`).

| # | Month | Meaning | Starts on day of year (Naw-Rúz = 1) |
|---|---|---|---|
| 1 | Bahá | Splendour | 1 |
| 2 | Jalál | Glory | 20 |
| 3 | Jamál | Beauty | 39 |
| 4 | ‘Aẓamat | Grandeur | 58 |
| 5 | Núr | Light | 77 |
| 6 | Raḥmat | Mercy | 96 |
| 7 | Kalimát | Words | 115 |
| 8 | Kamál | Perfection | 134 |
| 9 | Asmá’ | Names | 153 |
| 10 | ‘Izzat | Might | 172 |
| 11 | Mas͟híyyat | Will | 191 |
| 12 | ‘Ilm | Knowledge | 210 |
| 13 | Qudrat | Power | 229 |
| 14 | Qawl | Speech | 248 |
| 15 | Masá’il | Questions | 267 |
| 16 | S͟haraf | Honour | 286 |
| 17 | Sulṭán | Sovereignty | 305 |
| 18 | Mulk | Dominion | 324 |
| 19 | ‘Alá’ | Loftiness | 347 or 348 (immediately after Ayyám-i-Há) |

The 18th month, Mulk, ends on day 342. The four or five days of
[Ayyám-i-Há](#ayyám-i-há) follow on days 343–346 or 343–347, and ‘Alá’,
the 19th month and [month of the Fast](#the-fast), runs for 19 days up to the
next [Naw-Rúz](#naw-rúz). In [`BadiMonth`](https://docs.rs/badi-date/latest/badi_date/enum.BadiMonth.html) and in the crate’s text and JSON
formats, Ayyám-i-Há is represented separately as `BadiMonth::AyyamIHa`
(month number `0`).

### Ayyám-i-Há

Ayyám-i-Há (“the Days of Há”) are the four or five intercalary days between
Mulk and ‘Alá’ that complete the solar year. Bahá’u’lláh ordained their place
in the [Kitáb-i-Aqdas, ¶16](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5#425697371):

> Let the days in excess of the months be placed before the month of fasting.
> We have ordained that these, amid all nights and days, shall be the
> manifestations of the letter Há, and thus they have not been bounded by
> the limits of the year and its months.

In the same verse He called these “days of giving that precede the season of
restraint”, during which the people of Bahá should “provide good cheer for
themselves, their kindred and, beyond them, the poor and needy”. The notes to
the Aqdas explain that the letter **Há** has an abjad numerical value of five,
corresponding to the maximum number of intercalary days
([note 28](https://www.bahai.org/r/810122249)).

Their number is not fixed by leap-year arithmetic on the Gregorian calendar:
it varies with the timing of the vernal equinox (and hence of
[Naw-Rúz](#naw-rúz)) in successive years, as the
[Universal House of Justice’s letter of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
states. Construct a day with `BadiDate::ayyamiha(year, day)` or
`BadiMonth::AyyamIHa`, and find them as `BahaiEvent::AyyamIHa` (see
[Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events)).
Note that Ayyám-i-Há itself has **no Nineteen Day Feast**.

### The Fast

The Fast is the 19-day period of fasting ordained in the Bayán by the Báb in
the month of ‘Alá’ (“Loftiness”) and confirmed by Bahá’u’lláh
([Kitáb-i-Aqdas notes, notes 25–26](https://www.bahai.org/r/810122249)). It
immediately follows [Ayyám-i-Há](#ayyám-i-há) and ends before
[Naw-Rúz](#naw-rúz), which Bahá’u’lláh designated as a feast at its close:
“We have enjoined upon you fasting during a brief period, and at its close
have designated for you Naw-Rúz as a feast”
([Kitáb-i-Aqdas, ¶16](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5#425697371)).

Fasting consists of abstention from food and drink from **sunrise to sunset**:
“Abstain from food and drink from sunrise to sundown”
([Kitáb-i-Aqdas, ¶17](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5)).
Shoghi Effendi describes its character in words quoted in note 25 as
“essentially a period of meditation and prayer, of spiritual recuperation”,
adding that “Fasting is symbolic, and a reminder of abstinence from selfish
and carnal desires.” The Aqdas exempts certain categories of people as an act
of grace (“The traveler, the ailing, those who are with child or giving suck,
are not bound by the Fast” — ¶16); see the Aqdas and its notes for the full law.

Days of the Fast are `BahaiEvent::Fast` in the crate (see
[Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events)).
At high latitudes, clock-gauged times apply to fasting as to prayer (see
[The day](#the-day)).

### The Nineteen Day Feast

On the first day of each of the 19 months, local Bahá’í communities hold the
**Nineteen Day Feast** ([`BahaiEvent::Feast`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html#variant.Feast)). Day 1 of [Ayyám-i-Há](#ayyám-i-há)
is not a Feast.

Bahá’u’lláh ordained it in the
[Kitáb-i-Aqdas](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5):
“Verily, it is enjoined upon you to offer a feast, once in every month,
though only water be served; for God hath purposed to bind hearts together,
albeit through both earthly and heavenly means.” The official page on the
[Nineteen Day Feast](https://www.bahai.org/action/institutional-capacity/nineteen-day-feast)
calls these gatherings “the bedrock of Bahá’í community life” and quotes
‘Abdu’l-Bahá that the Feast “is held to foster comradeship and love, to call
God to mind and supplicate Him with contrite hearts, and to encourage
benevolent pursuits”. Its program comprises devotional (prayers),
consultative (community affairs), and social portions.

In code, `date.is_feast()` tests for a Feast, and `date.next_feast()` or
`date.previous_feast()` finds the nearest one (see
[Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events)).

### The Holy Days

There are **11 Bahá’í Holy Days** in each year. Work is suspended on **nine**
of them; the two exceptions are the Day of the Covenant and the Ascension of
‘Abdu’l-Bahá. As the Universal House of Justice reaffirmed on
[10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1),
previous guidance on “the beginning of the day at sunset, the suspension of
work, and the hours at which certain Holy Days are commemorated” remains
binding.

The Holy Days below follow [`BahaiHolyDay::ALL`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html#associatedconstant.ALL) (in year order from 172 BE).
The nine fixed solar dates are set out in the letter of 10 July 2014; the
three days of the Festival of Riḍván fall within the Festival’s span from
13 Jalál to 5 Jamál. The Twin Holy Birthdays move according to the lunar rule
in [their section](#the-twin-holy-birthdays):

| Holy Day (`BahaiHolyDay` variant) | Date from 172 BE | Work suspended |
|---|---|---|
| Naw-Rúz (`NawRuz`) | 1 Bahá | Yes |
| First Day of Riḍván (`Ridvan1st`) | 13 Jalál | Yes |
| Ninth Day of Riḍván (`Ridvan9th`) | 2 Jamál | Yes |
| Twelfth Day of Riḍván (`Ridvan12th`) | 5 Jamál | Yes |
| Declaration of the Báb (`DeclarationOfTheBab`) | 8 ‘Aẓamat | Yes |
| Ascension of Bahá’u’lláh (`AscensionOfBahaullah`) | 13 ‘Aẓamat | Yes |
| Martyrdom of the Báb (`MartyrdomOfTheBab`) | 17 Raḥmat | Yes |
| [Birth of the Báb](#the-twin-holy-birthdays) (`BirthOfTheBab`) | First day after the eighth new moon after Naw-Rúz | Yes |
| [Birth of Bahá’u’lláh](#the-twin-holy-birthdays) (`BirthOfBahaullah`) | Second day after the eighth new moon after Naw-Rúz | Yes |
| Day of the Covenant (`DayOfTheCovenant`) | 4 Qawl | No |
| Ascension of ‘Abdu’l-Bahá (`AscensionOfAbdulBaha`) | 6 Qawl | No |

Before 172 BE, certain dates were kept on different fixed days in the West;
see [How the dates are set](#how-the-dates-are-set). Every Holy Day begins at
sunset on the eve of its listed Gregorian date (see [The day](#the-day)).

Each Holy Day is a [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html) variant. `holy_day.day_of_year(year)`,
`holy_day.badi_date(year)`, and `holy_day.gregorian_date(year)` give its date
in any supported year, and `holy_day.work_suspended()` reports whether work
is suspended. For a date you already have, `date.holy_day()`,
`date.is_work_suspended()`, and `date.next_holy_day()` do the lookup
(see [Finding Holy Days, Feasts, and events](#finding-holy-days-feasts-and-events)).

### Naw-Rúz

**Naw-Rúz** (“New Day”) is the Bahá’í New Year, **1 Bahá**, the first day of
the year and a [Holy Day](#the-holy-days) on which work is suspended — a
feast of celebration on which a community also gathers (see the
[Nineteen Day Feast](#the-nineteen-day-feast)). It comes immediately after
[the Fast](#the-fast).

Bahá’u’lláh fixed its astronomical basis in the Kitáb-i-Aqdas and its notes
([¶16](https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/5#425697371)
and [notes 26–27](https://www.bahai.org/r/810122249)), as quoted by the
Universal House of Justice:

> The Festival of Naw-Rúz falleth on the day that the sun entereth the sign
> of Aries, ... even should this occur no more than one minute before sunset.

Naw-Rúz therefore coincides with the vernal (March) equinox and can fall on
20, 21, or 22 March (see [How the dates are set](#how-the-dates-are-set) for
how the equinox and Ṭihrán fix the exact Badí‘ day). Its timing also
determines how many days of [Ayyám-i-Há](#ayyám-i-há) precede it in that year.

In code: `BadiDate::naw_ruz(year)` constructs it, `date.next_naw_ruz()` and
`date.previous_naw_ruz()` find the adjacent ones, and `BahaiHolyDay::NawRuz`
is its Holy Day value.

### The Twin Holy Birthdays

The **Festival of the Twin Birthdays** comprises the Birth of the Báb and the
Birth of Bahá’u’lláh, two [Holy Days](#the-holy-days) on which work is
suspended. They were traditionally observed according to their correspondence
to the first and second days of Muḥarram in the Islamic calendar. Bahá’u’lláh
affirms, as quoted in the Universal House of Justice’s letter:

> These two days are accounted as one in the sight of God.

Of all the Holy Days, these two retain a lunar schedule within the solar Badí‘
year. In its [message of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1),
the Universal House of Justice settled how their lunar character is
accommodated:

> We have decided that they will now be observed on the first and the second
> day following the occurrence of the eighth new moon after Naw-Rúz, as
> determined in advance by astronomical tables using Ṭihrán as the point of
> reference.

This makes their observance move year to year within the Badí‘ months of
Mas͟híyyat, ‘Ilm, and Qudrat (roughly mid-October to mid-November in the
Gregorian calendar), rather than on fixed solar dates. The new moon here is
the Moon’s conjunction with the Sun (the dark moon), not the first visible
crescent that begins an Islamic month (see the Department of the
Secretariat’s letter of
[24 November 2014](https://bahai-library.com/pdf/uhj/uhj_twin_birthdays_update.pdf),
and [how the year table computes them](https://github.com/bahai-day/badi-date-rs/blob/main/tools/year-table/README.md)).

In code, `BahaiHolyDay::BirthOfTheBab` and `BahaiHolyDay::BirthOfBahaullah`
give their dates for a year via `badi_date(year)` or `gregorian_date(year)`.

### Cycles of years

Years group into nested cycles of 19 (see [`BadiCycle`](https://docs.rs/badi-date/latest/badi_date/struct.BadiCycle.html)):

- A **Váḥid** (Arabic for “unity”) is a cycle of **19 named years**, numbered
  1 to 19, from Alif (“A”) to Váḥid (“Unity”). Each year in the Váḥid has a
  name and an English meaning ([`YearName`](https://docs.rs/badi-date/latest/badi_date/enum.YearName.html), readable with the [`Named`](https://docs.rs/badi-date/latest/badi_date/trait.Named.html)
  trait).
- A **Kull-i-S͟hay’** (“all things”) is a cycle of **19 Váḥids** — **361 years**.

To mark the start of the universal implementation, the Universal House of
Justice wrote on 10 July 2014: “The setting of the sun on 20 March 2015 will
signalize the end of the year 171, the close of the ninth Váḥid of the first
Kull-i-Shay’ of the Bahá’í Era” — 9 Váḥids of 19 years make 171 years. Year
184 BE, for instance, falls in Váḥid 10 of the first Kull-i-S͟hay’.

The 19 year names and their meanings come from *The Bahá’í World*, volume 17,
p. 389 ([text](https://bahai.works/Bah%C3%A1%E2%80%99%C3%AD_World/Volume_17/Bah%C3%A1%E2%80%99%C3%AD_calendar,_festivals_and_dates_of_historical_significance)):

| # | Name | Meaning | # | Name | Meaning |
|---|---|---|---|---|---|
| 1 | Alif | A | 11 | Bahháj | Delightful |
| 2 | Bá’ | B | 12 | Javáb | Answer |
| 3 | Ab | Father | 13 | Aḥad | Single |
| 4 | Dál | D | 14 | Vahháb | Bountiful |
| 5 | Báb | Gate | 15 | Vidád | Affection |
| 6 | Váv | V | 16 | Badí‘ | Beginning |
| 7 | Abad | Eternity | 17 | Bahí | Luminous |
| 8 | Jád | Generosity | 18 | Abhá | Most Luminous |
| 9 | Bahá | Splendour | 19 | Váḥid | Unity |
| 10 | Ḥubb | Love | | | |

On any date, `date.kull_i_shay()`, `date.vahid()`, and `date.year_in_vahid()`
(from [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html)) read its place in the cycles, and `date.cycle()`
returns a `BadiCycle`. With the `unstable-format` feature, formatting
patterns can print them too (see the [format module](https://docs.rs/badi-date/latest/badi_date/format/) module).

### How the dates are set

Since **172 BE** (beginning at sunset on 20 March 2015), the calendar has been
implemented uniformly for the Bahá’í world following the Universal House of
Justice’s [message of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1).
That letter clarified three matters: “the means for the determination of
Naw-Rúz, the accommodation of the lunar character of the Twin Holy Birthdays
within the solar year, and the fixing of the dates of the Holy Days within the
Badí‘ calendar”.

**Ṭihrán is the standard point of reference.** The letter states:

> We have decided that Ṭihrán, the birthplace of the Abhá Beauty, will be the
> spot on the earth that will serve as the standard for determining, by means
> of astronomical computations from reliable sources, the moment of the
> vernal equinox in the northern hemisphere and thereby the day of Naw-Rúz
> for the Bahá’í world.

For [Naw-Rúz](#naw-rúz), Ṭihrán local sunset is the dividing moment of the
Badí‘ day containing the equinox:

- If the equinox occurs **before sunset** in Ṭihrán, even by one minute,
  Naw-Rúz is the Badí‘ day that **ends** at that sunset.
- If the equinox occurs **at or after sunset** in Ṭihrán, Naw-Rúz is the
  Badí‘ day that **begins** at that sunset.

For [the Twin Holy Birthdays](#the-twin-holy-birthdays), astronomical tables
computed for Ṭihrán identify the Badí‘ day containing the eighth new moon
(conjunction) after Naw-Rúz; they are observed on the first and second day
following it. The remaining Holy Days keep the fixed Badí‘ dates quoted in
[The Holy Days](#the-holy-days).

**Before 172 BE**, the crate uses the fixed Gregorian dates observed in the
West (*The Bahá’í World*, vol. 17, pp. 386–389, and *Messages from the
Universal House of Justice 1963–1986*, ¶147.16; full references in
[Works Cited](https://github.com/bahai-day/badi-date-rs/blob/main/docs/sources/README.md)):
Naw-Rúz on **21 March**, the Declaration of the Báb on **23 May** (7 ‘Aẓamat),
the Martyrdom of the Báb on **9 July** (16 Raḥmat), and the Twin Holy Birthdays
on their Gregorian anniversaries of **20 October** and **12 November**. These
are the dates against which historical observances in the West were kept.

### Supported years and confirmation

Rather than computing equinoxes and new moons at runtime, the crate reads
Naw-Rúz and the Birth of the Báb from a precomputed table (the Birth of
Bahá’u’lláh is the next day, and Ayyám-i-Há fills the days to the next
Naw-Rúz). The table is generated and checked by a published tool — see
[how the year table is computed and checked](https://github.com/bahai-day/badi-date-rs/blob/main/tools/year-table/README.md)
— so date lookup needs no astronomical calculations. The only astronomy the
crate computes at runtime is local sunset and sunrise for a `Location`.

| Years | Dates used by the crate | `date.is_confirmed()` |
|---|---|---|
| 1–171 BE | The fixed Gregorian dates observed in the West (above). | `true` |
| 172–221 BE (2015–2064) | Every date matches the [Bahá’í World Centre table](https://www.bahai.org/action/devotional-life/calendar). | `true` |
| 222–1155 BE | Calculated by the same rules and unconfirmed; if a date changes, the World Centre publishes it. | `false` |

The last supported year is **1155 BE**, which ends at [Naw-Rúz](#naw-rúz) in
March 3000: both `solar-positioning`’s ΔT (the correction for Earth’s uneven
rotation) and the Moon position theory used by the year-table generator stop
at the start of the year 3000. Dates outside 1–1155 BE return
[`Error::DateNotSupported`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html#variant.DateNotSupported) from fallible methods (see
[Errors and validation](#errors-and-validation)).

## Runnable examples

From the [repository](https://github.com/bahai-day/badi-date-rs), run
`cargo run --example badi_calendar -- Asia/Kolkata` to print this year's
[calendar](https://github.com/bahai-day/badi-date-rs/blob/main/examples/badi_calendar.rs).
The example uses sunset in the time zone's main city to highlight today.

Other programs in the [`examples`](https://github.com/bahai-day/badi-date-rs/tree/main/examples)
directory run with `cargo run --example <name>`:

- [`gregorian_calendar`](https://github.com/bahai-day/badi-date-rs/blob/main/examples/gregorian_calendar.rs):
  print the current Gregorian year with Bahá’í events and today highlighted.
- [`clock_time_on_date`](https://github.com/bahai-day/badi-date-rs/blob/main/examples/clock_time_on_date.rs):
  find a clock time that occurs twice or never in Istanbul.
- [`date_never_happens`](https://github.com/bahai-day/badi-date-rs/blob/main/examples/date_never_happens.rs):
  see what happens when a place crosses the International Date Line.
- [`clock_regions_geojson`](https://github.com/bahai-day/badi-date-rs/blob/main/examples/clock_regions_geojson.rs):
  export clock regions as GeoJSON for a map.

## Cargo features

All features are optional. The crate uses Jiff's bundled
[IANA time zone database](https://www.iana.org/time-zones) for named zones.

- **`serde`** enables serialization and deserialization for the crate's
  types and for dependencies that support it, including Jiff.
- **`unstable-format`** enables [formatting and parsing](https://docs.rs/badi-date/latest/badi_date/format/)
  in English and Arabic, introduced in
  [Formatting and parsing](#formatting-and-parsing). The format codes may
  change.
- **`chrono-compat`** enables [conversions](https://docs.rs/badi-date/latest/badi_date/chrono_compat/)
  to and from Chrono and Chrono-Tz. Both are deprecated and no longer
  maintained (see [Why Jiff?](https://docs.rs/badi-date/latest/badi_date/migration_0_3/#why-jiff)).

### Serialization with Serde

For JSON, enable [`serde`](https://serde.rs) and add `serde_json`
alongside the quick start dependencies:

```sh
cargo add badi-date@0.3 --features serde
cargo add serde_json@1
```

Dates serialize with month `00` for [Ayyám-i-Há](#ayyám-i-há).

| Type | JSON shape |
|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | `"184-14-05"` |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | `{"date":"184-14-05","time":"19:00:00"}` |
| [`BadiMonth`](https://docs.rs/badi-date/latest/badi_date/enum.BadiMonth.html), [`BadiWeekday`](https://docs.rs/badi-date/latest/badi_date/enum.BadiWeekday.html) | `"Jalal"` |
| [`YearName`](https://docs.rs/badi-date/latest/badi_date/enum.YearName.html) | `"Javab"` |
| [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html) | `"Ridvan9th"` |
| [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) | `"Feast"`, `{"HolyDay":"NawRuz"}` |
| [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) | `{"latitude":-12.0464,"longitude":-77.0428}` |
| [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) | `{"latitude":-12.0464,"longitude":-77.0428,"time_zone":"America/Lima"}` |

For other Badí‘ libraries' date formats, see the
[interoperability table](https://docs.rs/badi-date/latest/badi_date/serde/).

A [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) is saved with its Badí‘ date (`date`), its exact instant as a
Jiff `ZonedDateTime` string (`moment`), and its place:

```rust
use badi_date::{BadiMoment, BadiMonth, Coordinates, Location};
use jiff::{civil::Time, tz};

let lima = Location::new(
    Coordinates::new(-12.0464, -77.0428)?,
    tz::get!("America/Lima"),
);
// The Nineteen Day Feast of Qawl, at 19:00.
let feast = lima
    .at(184, BadiMonth::Qawl, 1, Time::new(19, 0, 0, 0)?)?
    .one()
    .ok_or("19:00 doesn't come exactly once")?;

let json = serde_json::to_string_pretty(&feast)?;
assert_eq!(json, r#"{
  "date": "184-14-01",
  "moment": "2027-11-22T19:00:00-05:00[America/Lima]",
  "latitude": -12.0464,
  "longitude": -77.0428
}"#);

let back: BadiMoment = serde_json::from_str(&json)?;
assert_eq!(back, feast);
assert_eq!(back.location(), &lima);
```

`date` is included for people to read and for searching. When a moment is
read, its Badí‘ date is worked out again from `moment` and the place, so
`date` can be omitted when writing JSON by hand or in another program. An
approximate [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html), or a moment at one, also has `"approximate": true`.
The time zone must be an IANA name or a fixed offset (`±HH[:MM[:SS]]`);
serializing a POSIX or unknown time zone returns an error.

## Development

The library's minimum supported Rust version is **1.90**, and CI checks the
library on that version. Tests use newer standard-library APIs and run on
current stable Rust.

## Further reading

- View [today's Badí‘ date](https://www.badi-calendar.com/today) or learn
  more about the Bahá’í Faith at [bahai.org](https://www.bahai.org).
- See [Works Cited](https://github.com/bahai-day/badi-date-rs/blob/main/docs/sources/README.md)
  for the primary sources and full references behind the calendar data and
  texts quoted above, and the
  [0.3 migration guide](https://docs.rs/badi-date/latest/badi_date/migration_0_3/) if you are moving from 0.2 or Chrono.

This library is unofficial and has no endorsement from any Bahá’í institution.

<!-- cargo-rdme end -->

## Contributions and feedback

If you find an error or an unclear example, please
[open an issue](https://github.com/bahai-day/badi-date-rs/issues).
For a date or time discrepancy, include the crate version, date, location,
time zone, and both the expected and actual results. For a regional
observance rule, please include its source.

The [changelog](CHANGELOG.md) lists the changes in each release.

This crate uses the [MIT license](LICENSE). By opening an issue or pull
request, you agree that your contribution is also licensed under MIT.

## Acknowledgments

Thanks to the authors of the Badí‘ calendar libraries that inspired `badi-date`:

| Language | Package | Author |
| --- | --- | --- |
| JavaScript / TypeScript | [badiDate](https://github.com/janrg/badiDate) | Jan Greis (@janrg) |
| JavaScript | [badi-chrome-ext](https://github.com/glittle/badi-chrome-ext) | Glen Little (@glittle) |
| Swift | [BadiDateSwift](https://github.com/arminhaghi/BadiDateSwift) | Armin Haghi (@arminhaghi) |
| Dart / Flutter | [badi_date](https://github.com/Soroosh/badi_date) | Soroosh (@Soroosh) |
| Python | [badidatetime](https://github.com/cnobile2012/bahai-calendar) | Carl J. Nobile (@cnobile2012) |
| C# / .NET | [Noda Time](https://github.com/nodatime/nodatime) | Noda Time contributors |
| C# / .NET | [Badí‘ Noda Time](https://github.com/glittle/badi-nodatime) | Glen Little (@glittle) |
| Java | [Time4J](https://github.com/MenoData/Time4J) | Meno Hochschild (@MenoData) |
| Ruby | [bahai_date](https://github.com/lessan/bahai-date) | Lessan Vaezi (@lessan) |
