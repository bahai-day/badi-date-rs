# badi-date

[![crates.io](https://img.shields.io/crates/v/badi-date.svg)](https://crates.io/crates/badi-date)
[![docs.rs](https://img.shields.io/docsrs/badi-date)](https://docs.rs/badi-date)
[![License: MIT](https://img.shields.io/crates/l/badi-date.svg)](LICENSE)

<!-- cargo-rdme start -->

Rust implementation of the Badí‘ (Bahá’í) calendar.

The [Badí‘ calendar](https://docs.rs/badi-date/latest/badi_date/guide/calendar/) is a solar calendar introduced by
[the Báb](https://www.bahai.org/the-bab) and confirmed by
[Bahá’u’lláh](https://www.bahai.org/bahaullah), the twin Founders of the
[Bahá’í Faith](https://www.bahai.org). It has 19 months of 19 days each, named after attributes of God,
plus four or five intercalary days of
[Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há). [Naw-Rúz](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#naw-rúz),
the New Year, falls at the March equinox, and each day runs from sunset to
sunset.

`badi-date` converts between Badí‘ and Gregorian dates, performs
arithmetic in either calendar, finds local sunset, sunrise, and solar noon (see [Clock regions](https://docs.rs/badi-date/latest/badi_date/guide/clock_regions/)) for
prayers and fasting, and provides the Bahá’í [Holy Days](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-holy-days),
[Nineteen Day Feasts](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-nineteen-day-feast),
[Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há), and [the Fast](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-fast) for years 1 to 1155 of
the [Bahá’í Era](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-year) (BE, March 1844 to March 2999).

Dates, times, and time zones are computed with [Jiff](https://docs.rs/jiff).
Chrono and Chrono-Tz are [deprecated and no longer
maintained](https://rustsec.org/advisories/RUSTSEC-2026-0543.html), and their
maintainers [recommend moving to Jiff](https://docs.rs/badi-date/latest/badi_date/guide/migration_0_3/#why-jiff), which
handles IANA time zones. The optional [`chrono-compat`](#cargo-features)
feature converts between Chrono and this crate; updating from 0.2 is
covered in [Migrating to 0.3](https://docs.rs/badi-date/latest/badi_date/guide/migration_0_3/).

## Guides

- [Understanding the Badí‘ calendar](https://docs.rs/badi-date/latest/badi_date/guide/calendar/): where it comes from,
  its months and Holy Days, and how the dates are set
- [How the dates are computed and checked](https://docs.rs/badi-date/latest/badi_date/guide/dates/): the astronomy
  behind them
- [Clock regions](https://docs.rs/badi-date/latest/badi_date/guide/clock_regions/): where the day begins at a clock time
  instead of sunset, and why
- [Works Cited](https://docs.rs/badi-date/latest/badi_date/guide/sources/): the Bahá’í texts, with links to the originals
- [Migrating to 0.3](https://docs.rs/badi-date/latest/badi_date/guide/migration_0_3/): updating code from 0.2 or Chrono

## Quick start

Add `badi-date` and [Jiff](https://docs.rs/jiff) to your project. Jiff supplies
the Gregorian dates, time zones, and time spans the crate works with:

```sh
cargo add badi-date@0.3 jiff@1
```

A [Badí‘ day](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-day) runs from **sunset to sunset**, and its Gregorian date
is the day on which it **ends**. [Naw-Rúz](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#naw-rúz) 184 BE (the Bahá’í New
Year) is listed as 21 March 2027, so it begins at local sunset on 20 March.
This program converts a Gregorian date to Badí‘, checks its [Holy Day](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-holy-days),
and finds when it begins in Nairobi:

```rust
use badi_date::prelude::*;
use jiff::{civil::Date, tz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let naw_ruz = BadiDate::try_from(Date::new(2027, 3, 21)?)?;
    assert_eq!(naw_ruz, BadiDate::naw_ruz(184)?);
    assert_eq!(naw_ruz.holy_day().map(|c| c.holy_day()), Some(BahaiHolyDay::NawRuz));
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
  [Understanding the Badí‘ calendar](https://docs.rs/badi-date/latest/badi_date/guide/calendar/).

## Using the library

### Choosing a type

| Type | Use it for | Jiff counterpart |
|---|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | A [Badí‘ date](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-day) without a time or place, such as 1 Bahá 184 | [`jiff::civil::Date`](https://docs.rs/jiff/latest/jiff/civil/date/struct.Date.html) |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | A Badí‘ date and a wall-clock time with no particular place, such as `184-06-17 13:06` (13:06 on 17 Raḥmat 184 BE, 10 July 2027, the Martyrdom of the Báb) | [`jiff::civil::DateTime`](https://docs.rs/jiff/latest/jiff/civil/datetime/struct.DateTime.html) |
| [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) | An exact instant at a [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) (coordinates and a time zone), such as sunset in Vancouver | [`jiff::ZonedDateTime`](https://docs.rs/jiff/latest/jiff/zoned/struct.ZonedDateTime.html) |

[`use badi_date::prelude::*;`](https://docs.rs/badi-date/latest/badi_date/prelude/) imports the main types and traits. It
includes [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html), the trait for methods shared by
all three types: components (`year`, `month`, `day`, `weekday`), [observances](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-holy-days)
(`holy_day`, `next_feast`, `events`, `is_work_suspended`), and
[calendar arithmetic](#arithmetic-and-iteration) (`checked_add`, `series`).

A [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) pairs [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) (latitude and longitude, for the Sun's
position) with an IANA time zone (for the local clock). Create one with
[`Location::new`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.new) and pass it to methods such as [`BadiDate::start`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.start).

### Constructing and converting dates

Build dates from Badí‘ components, from [Naw-Rúz](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#naw-rúz) of a year, or from
[Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há); convert to and from Gregorian dates; and read
components through [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html):

```rust
use badi_date::prelude::*;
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
given [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html). Dates can also be
[read from text and written as text](#formatting-and-parsing), such as
`"183-14-05"`.

The [`Named`](https://docs.rs/badi-date/latest/badi_date/trait.Named.html) trait gives the names and meanings of months, weekdays and
years, and [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) gives a date's place in the
[cycles of years](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#cycles-of-years):

```rust
use badi_date::langid;
use badi_date::prelude::*;

let date = BadiDate::new(184, BadiMonth::Qawl, 5)?;
assert_eq!(date.month().transliteration(), "Qawl");
assert_eq!(date.month().meaning(&langid!("en")), "Speech");
assert_eq!(date.vahid(), 10);
assert_eq!(date.year_in_vahid(), YearName::Ahad);
```

### Today, locations, and time zones

A Badí‘ date has one Gregorian date worldwide, but **which Badí‘ day is in
progress right now** depends on local sunset. [`Location::now`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.now) returns a
[`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) for the current instant at that location, and
[`BadiMoment::at`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.at) does the same for any timestamp (`location.now().date()` is
today's Badí‘ date there). If you know only the time zone,
[`Location::approximate_from_time_zone`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.approximate_from_time_zone) uses its main city and already marks
the location approximate. If a device gives reduced-precision coordinates
for privacy, pass them to [`Location::new_approximate`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.new_approximate) or call
[`Location::approximate`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.approximate) on a location you already have. The flag records
how the coordinates were obtained and does not change any calculations;
read it with
[`Location::is_approximate`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.is_approximate) (or [`BadiMoment::is_approximate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.is_approximate)) to tell a
user their location is approximate.

- **Sunrise and sunset for observance.** [`Location::sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunset) and
  [`Location::sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunrise) give the times the calendar uses. They follow the Sun,
  except where a [clock region](https://docs.rs/badi-date/latest/badi_date/guide/clock_regions/)
  sets a community's own fixed clock times or
  [beyond 60° north or south](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-day),
  where 18:00 replaces sunset and 06:00 replaces sunrise.
  [`Location::clock_region`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.clock_region) returns the [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) that applies at a
  location.
- **Astronomical sunrise and sunset.** [`Location::real_sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunrise) and
  [`Location::real_sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunset) always compute the Sun's position with
  [`solar-positioning`](https://docs.rs/solar-positioning), using the
  [US Naval Observatory definition](https://aa.usno.navy.mil/faq/RST_defs)
  (the Sun's center 50′ below a sea-level horizon). They return `Ok(None)`
  when the Sun never sets or never rises. On a `BadiMoment`,
  `real_sunrise()` and `real_sunset()` return `Option<ZonedDateTime>` and
  panic if the calculation fails, and `day_duration()` gives the length from
  the start of that Badí‘ day to its end (fixed clock times rather than
  sunset where clock times are used, so not always 24 hours).
- **Noon and midnight.** `solar_noon` and `solar_midnight` follow the Sun
  (`Location::solar_noon(day)` or `moment.solar_noon()`).
  `moment.standard_noon()` and `moment.standard_midnight()` use 12:00 and
  00:00 in standard time — with one hour of daylight saving, the clock reads
  13:00 and 01:00. On a Badí‘ date, midnight comes before noon.

```rust
use badi_date::prelude::*;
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

The calendar's observances are the 11 [Holy Days](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-holy-days), the 19
[Nineteen Day Feasts](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-nineteen-day-feast), the intercalary days of
[Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há), and the 19 days of [the Fast](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-fast).
Each is represented by a [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) variant (`Feast`, `Fast`, `AyyamIHa`,
or `HolyDay(BahaiHolyDay)`).

For a single date, [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) methods answer most questions directly:
`holy_day()` returns `Option<`[`Commemoration`](https://docs.rs/badi-date/latest/badi_date/struct.Commemoration.html)`>`, `is_feast()` and
`is_work_suspended()` return `bool`, and `events()` returns a
`BTreeSet<BahaiEvent>`. One date can carry several events — [Naw-Rúz](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#naw-rúz)
(1 Bahá) is both a Feast and a Holy Day.

A [`Commemoration`](https://docs.rs/badi-date/latest/badi_date/struct.Commemoration.html) carries the [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html), its [`CommemorationRule`](https://docs.rs/badi-date/latest/badi_date/enum.CommemorationRule.html)
(the time of day the commemoration is held), and — on a [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) — the
exact [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) for rules with a set time. The three rules come from the
letters of the Universal House of Justice:

- [`AllDay`](https://docs.rs/badi-date/latest/badi_date/enum.CommemorationRule.html#variant.AllDay) — the friends may gather at any time.
- [`StandardTime`](https://docs.rs/badi-date/latest/badi_date/enum.CommemorationRule.html#variant.StandardTime) — a set hour in local
  standard time (the clock shifts by the daylight-saving offset, one hour in
  most time zones).
- [`AfterSunset`](https://docs.rs/badi-date/latest/badi_date/enum.CommemorationRule.html#variant.AfterSunset) — a duration after sunset.

Without a location ([`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html), [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html)),
[`Commemoration::moment`](https://docs.rs/badi-date/latest/badi_date/struct.Commemoration.html#method.moment) is `None`. With a location ([`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html), or
[`Location::holy_day`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.holy_day)), the moment is filled in for `StandardTime` and
`AfterSunset`.

```rust
use badi_date::prelude::*;
use jiff::tz;

// On a BadiDate, holy_day() gives the rule but no moment.
let ridvan_1 = BadiDate::new(183, BadiMonth::Jalal, 13)?;
let c = ridvan_1.holy_day().expect("First Day of Riḍván");
assert_eq!(c.holy_day(), BahaiHolyDay::Ridvan1st);
assert!(matches!(c.rule(), CommemorationRule::StandardTime(_)));
assert!(c.moment().is_none());

// With a location, the exact time is filled in.
let tokyo = Location::new(
    Coordinates::new(35.6762, 139.6503)?,
    tz::get!("Asia/Tokyo"),
);
let c = tokyo.holy_day(BahaiHolyDay::MartyrdomOfTheBab, 183)?;
let moment = c.moment().expect("StandardTime has a moment");
// Japan has no DST, so noon standard = 12:00 on the clock.
assert_eq!(moment.time().hour(), 12);
```

To find a nearby observance, use one of these methods, each returning
`Result` and failing past the supported range limits:

- `next_feast` and `previous_feast` find the nearest Nineteen Day Feast.
- `next_holy_day` and `previous_holy_day` find the nearest Holy Day.
- `next_naw_ruz` and `previous_naw_ruz` find the nearest Naw-Rúz.
- `next_day_with_events` and `previous_day_with_events` find the nearest
  date with any event, returning it together with its `BTreeSet<BahaiEvent>`.

To list observances over a month or range, use the [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) constructors:

```rust
use badi_date::prelude::*;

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

// Every date with an observance in a Badí’ month, or in an inclusive range:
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

- **Day and week:** one day, or seven days. Days of [Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há) count.
- **Month:** the same day of the next of the [19 months](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-19-months), passing
  over Ayyám-i-Há. A month after Ayyám-i-Há is ‘Alá’; a month back from
  Ayyám-i-Há is Mulk.
- **Year:** the same day of the next year. For example, 5 Ayyám-i-Há becomes
  4 Ayyám-i-Há when moving into a year with only four intercalary days.

```rust
use badi_date::prelude::*;
use jiff::ToSpan;

let mulk = BadiDate::new(183, BadiMonth::Mulk, 10)?;
assert_eq!(mulk + 1.month(), BadiDate::new(183, BadiMonth::Ala, 10)?);
assert_eq!(
    mulk.checked_add_gregorian(1.month())?,
    BadiDate::new(183, BadiMonth::Ala, 15)?,
);
```

[How smaller units behave](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#adding-and-subtracting) differs by
type. For example, on a `BadiDateTime` without a location, an hour span rolls
the date at 18:00, and on a `BadiMoment` a span in months or days keeps the
proportional position within the Badí‘ day.

Use `checked_add` / `checked_sub` and `checked_add_gregorian` /
`checked_sub_gregorian` for fallible arithmetic: they return [`Error`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html) if the
result leaves years 1–1155 BE. The `+` and `-` operators panic outside that
range.

Use [`BadiDateLike::series`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#tymethod.series) to iterate forward or backward by a period; each
value is calculated from the starting value rather than accumulated from the
last. [`BadiDate::iter_days`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.iter_days) iterates consecutive days forward. Use
`next_day` and `previous_day` for one-step cursor-style browsing:

```rust
use badi_date::prelude::*;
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

A Badí‘ date [starts at one local sunset and ends at the next](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-day), so it is not always 24 hours long. As a result, a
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
use badi_date::prelude::*;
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
as `YYY-MM-DD`, with month `00` for [Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há). `FromStr`
(`str::parse`) reads that same form back. `BadiDateTime` and `BadiMoment` do
not implement `Display`: read their parts with [`BadiDateTime::date`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html#method.date) and
[`BadiDateTime::time`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html#method.time), or [`BadiMoment::date`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.date) and [`BadiMoment::zoned`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.zoned) (or
[`BadiMoment::local`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.local)), or format them with `unstable-format` below.

```rust
use badi_date::prelude::*;

let date: BadiDate = "183-14-05".parse()?;
assert_eq!(date.to_string(), "183-14-05");

let ayyam_i_ha: BadiDate = "184-00-03".parse()?;
assert_eq!(ayyam_i_ha.to_string(), "184-00-03");
```

With the [`unstable-format`](#cargo-features) Cargo feature, format dates, date-times, and moments with built-in or custom patterns in
English or Arabic (month names from [the 19 months](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-19-months), weekdays
from [the week](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#the-week)), and parse text back with `BadiDate::parse_from_str`
and `BadiDate::parse_from_str_localized`:

```rust
use badi_date::format::DateFormat;
use badi_date::langid;
use badi_date::prelude::*;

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

The [`format` module](https://docs.rs/badi-date/latest/badi_date/format/) lists all format codes and constants.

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

### Supported years and confirmation

Rather than computing equinoxes and new moons at runtime, the crate reads
Naw-Rúz and the Birth of the Báb from a precomputed table (the Birth of
Bahá’u’lláh is the next day, and Ayyám-i-Há fills the days to the next
Naw-Rúz). The table is
[generated and checked by a published tool](https://docs.rs/badi-date/latest/badi_date/guide/dates/),
so date lookup needs no astronomical calculations. The only astronomy the
crate computes at runtime is local sunset and sunrise for a `Location`.

| Years | Dates used by the crate | `date.is_confirmed()` |
|---|---|---|
| 1–171 BE | The fixed Gregorian dates [observed in the West](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#how-the-dates-are-set). | `true` |
| 172–221 BE (2015–2064) | Every date matches the [Bahá’í World Centre table](https://www.bahai.org/action/devotional-life/calendar). | `true` |
| 222–1155 BE | Calculated by the same rules and unconfirmed; if a date changes, the World Centre publishes it. | `false` |

The last supported year is **1155 BE**, which ends at [Naw-Rúz](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#naw-rúz) in
March 2999. The next year would end in March 3000, but both
`solar-positioning`’s ΔT (the correction for Earth’s uneven rotation) and the
Moon position theory used by the year-table generator stop at the start of
the year 3000. Dates outside 1–1155 BE return
[`Error::DateNotSupported`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html#variant.DateNotSupported) from
[fallible methods](#errors-and-validation).

## Runnable examples

In a clone of the repository, run
`cargo run --example badi_calendar -- Asia/Kolkata` to print this year's
[calendar](https://docs.rs/crate/badi-date/latest/source/examples/badi_calendar.rs).
The example uses sunset in the time zone's main city to highlight today.

Other programs in the [`examples`](https://docs.rs/crate/badi-date/latest/source/examples/)
directory run with `cargo run --example <name>`:

- [`gregorian_calendar`](https://docs.rs/crate/badi-date/latest/source/examples/gregorian_calendar.rs):
  print the current Gregorian year with Bahá’í events and today highlighted.
- [`clock_time_on_date`](https://docs.rs/crate/badi-date/latest/source/examples/clock_time_on_date.rs):
  find a clock time that occurs twice or never in Istanbul.
- [`date_never_happens`](https://docs.rs/crate/badi-date/latest/source/examples/date_never_happens.rs):
  see what happens when a place crosses the International Date Line.
- [`clock_regions_geojson`](https://docs.rs/crate/badi-date/latest/source/examples/clock_regions_geojson.rs):
  export clock regions as GeoJSON for a map.

## Cargo features

All features are optional. The crate uses Jiff's bundled
[IANA time zone database](https://www.iana.org/time-zones) for named zones.

- **`serde`** enables serialization and deserialization for the crate's
  types and for dependencies that support it, including Jiff.
- **`unstable-format`** enables [formatting and parsing](https://docs.rs/badi-date/latest/badi_date/format/)
  in English and Arabic. The format codes may change.
- **`chrono-compat`** enables [conversions](https://docs.rs/badi-date/latest/badi_date/chrono_compat/)
  to and from Chrono and Chrono-Tz. Both are
  [deprecated and no longer maintained](https://docs.rs/badi-date/latest/badi_date/guide/migration_0_3/#why-jiff).

### Serialization with Serde

For JSON, enable [`serde`](https://serde.rs) and add `serde_json`
alongside the quick start dependencies:

```sh
cargo add badi-date@0.3 --features serde
cargo add serde_json@1
```

Dates serialize with month `00` for [Ayyám-i-Há](https://docs.rs/badi-date/latest/badi_date/guide/calendar/#ayyám-i-há).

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

Dates can also be saved in
[other Badí‘ libraries' date formats](https://docs.rs/badi-date/latest/badi_date/serde/).

A [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) is saved with its Badí‘ date (`date`), its exact instant as a
Jiff `ZonedDateTime` string (`moment`), and its place:

```rust
use badi_date::prelude::*;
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

View [today's Badí‘ date](https://www.badi-calendar.com/today) or learn
more about the Bahá’í Faith at [bahai.org](https://www.bahai.org).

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
