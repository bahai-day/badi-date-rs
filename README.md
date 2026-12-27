# badi-date

Upgrading from 0.2? See [docs/migration-0.3.md](docs/migration-0.3.md).

<!-- cargo-rdme start -->

A Rust date-time library that implements the Badí‘ (Bahá’í) calendar, built
to be **correct first** and **fast second**.

It converts between the Badí‘ and Gregorian calendars, calculates local
sunset, sunrise, and solar noon times, identifies Bahá’í Holy Days, Feasts,
Ayyám-i-Há, and the Fast, and performs date and time arithmetic across
years 1–1155 BE (1844–2999 CE).

## The Badí‘ calendar at a glance

The Badí‘ (Bahá’í) calendar is a **solar** calendar used by the Bahá’í Faith.
Its technical rules are summarized below:

| Rule | How it works |
|---|---|
| **Epoch (Year 1)** | Year 1 of the Bahá’í Era (1 BE) began at sunset on 20 March 1844. Its first day, 1 Bahá, ended at sunset on 21 March 1844. |
| **Months** | 19 months of 19 days each (`19 × 19 = 361` days), numbered 1–19 from Bahá to ‘Alá’. |
| **Ayyám-i-Há** | 4 or 5 intercalary (extra) days between month 18 (Mulk) and month 19 (‘Alá’) so the year matches the solar year (`365` or `366` days). Represented as month number `0`. |
| **Start of day** | Each Badí‘ day begins at **local sunset** and ends at the next local sunset. A date rolls across the world from east to west. |
| **Extreme latitudes** | In the far north and south, days begin at a fixed clock time (usually 18:00) instead of sunset. The crate follows the national rule where one is known; elsewhere it uses clock times beyond 60° N/S, a line chosen by this crate. |
| **New Year (Naw-Rúz)** | 1 Bahá falls on the Badí‘ day (sunset to sunset in Ṭihrán, Iran) in which the March equinox occurs. In the Gregorian calendar this is 20 or 21 March, and rarely 19 March (first in 2092) or 22 March (first in 2303). |
| **Twin Holy Birthdays** | Two consecutive Holy Days (Birth of the Báb and Birth of Bahá’u’lláh) that follow the Badí‘ day in Ṭihrán containing the eighth new moon (astronomical conjunction) after Naw-Rúz. |
| **Gregorian mapping** | Because a Badí‘ day spans two Gregorian days (evening + following daytime), each Badí‘ date is mapped to the Gregorian date it **ends** on (the same convention used by bahai.org). |
| **Weekdays** | 7-day week from Jalál (Saturday) to Istiqlál (Friday), matching the weekday of the Gregorian day the Badí‘ date ends on. |
| **Cycles** | Years are grouped into 19-year cycles called **Váḥids** (each year has a name, Alif through Váḥid) and 361-year cycles (19 Váḥids) called **Kull-i-S͟hay’**. |
| **Observances** | The 1st day of each of the 19 months is a **Feast**; all 19 days of month 19 (‘Alá’) are the **Fast**; there are 11 **Holy Days** (work is suspended on 9 of them). |

Because Naw-Rúz and the Twin Holy Birthdays are fixed using Ṭihrán as the
single reference point, a Badí‘ **date** is the same everywhere on Earth.
Only the clock times when a day starts and ends depend on location.

## The three date types

This crate uses [Jiff](https://docs.rs/jiff) for Gregorian dates, wall-clock
times, timestamps, and IANA time zones. [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) and [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html)
are `Copy`; [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) and [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) are cheap to `Clone`.

| Type | Holds | Use it for | Jiff counterpart |
|---|---|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | A Badí‘ date (no time or location) | Calendars, Holy Day lists, date math | [`jiff::civil::Date`](https://docs.rs/jiff/latest/jiff/civil/date/struct.Date.html) |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | A Badí‘ date and a wall-clock time (no location) | A scheduled clock time on a date (e.g., "19:00 on 1 Bahá") | [`jiff::civil::DateTime`](https://docs.rs/jiff/latest/jiff/civil/datetime/struct.DateTime.html) |
| [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) | One exact instant at a [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) | "Now", database timestamps, sunrise/sunset times | [`jiff::ZonedDateTime`](https://docs.rs/jiff/latest/jiff/zoned/struct.ZonedDateTime.html) |

All three types implement [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html), which provides shared methods
for date fields, Holy Days, Feasts, events, and date arithmetic.

## Quick start

Find the current Badí‘ date and time at a location, and add a duration:

```rust
use badi_date::{BadiDateLike, BadiMoment, Coordinates, Location};
use jiff::{SignedDuration, civil::{Date, Time}, tz};

let zone = tz::get!("America/Denver");
let littleton = Location::new(
    Coordinates::new(39.613319, -105.016647)?,
    zone.clone(),
);

// Convert a Gregorian moment to a Badí‘ moment at that location.
let moment = zone.to_zoned_datetime(Date::new(2026, 3, 20)?.at(18, 0, 0, 0))?;
let badi = BadiMoment::at(moment, &littleton)?;
assert_eq!(badi.date().to_string(), "182-19-19");

// Add 30 minutes of elapsed time.
let later = badi.checked_add(SignedDuration::from_mins(30))?;
assert_eq!(later.local().time(), Time::new(18, 30, 0, 0)?);

// The current moment, two equivalent ways:
let now = littleton.now();
let also = BadiMoment::now(&littleton);
assert_eq!(now.date(), also.date());
```

Create a [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) and step forward by one day:

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};

let last_day = BadiDate::new(181, BadiMonth::Ala, 19)?;
let naw_ruz = last_day.next_day()?;
assert_eq!(naw_ruz, BadiDate::new(182, BadiMonth::Baha, 1)?);

// A fixed date in your code: no `Result`, and an invalid date does not compile.
const NAW_RUZ: BadiDate = BadiDate::constant(182, BadiMonth::Baha, 1);
assert_eq!(naw_ruz, NAW_RUZ);
```

Add and subtract Jiff's units. They are Badí‘ days, months and years unless
the method's name says `gregorian`
([what each unit means](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#adding-and-subtracting)):

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::ToSpan;

// Naw-Rúz 183 is 21 March 2026.
let naw_ruz = BadiDate::new(183, BadiMonth::Baha, 1)?;

// One Badí‘ month later: 1 Jalál, which is 9 April.
assert_eq!(naw_ruz + 1.month(), BadiDate::new(183, BadiMonth::Jalal, 1)?);

// One Gregorian month later: 21 April, which is 13 Jalál.
assert_eq!(
    naw_ruz.checked_add_gregorian(1.month())?,
    BadiDate::new(183, BadiMonth::Jalal, 13)?,
);
```

Resolve a wall-clock time on a Badí‘ date at a location:

```rust
use badi_date::{BadiDate, BadiMonth, Coordinates, Location};
use jiff::{civil::Time, tz};

let littleton = Location::new(
    Coordinates::new(39.613319, -105.016647)?,
    tz::get!("America/Denver"),
);
let naw_ruz = BadiDate::new(181, BadiMonth::Baha, 1)?;
let seven_pm = Time::new(19, 0, 0, 0)?;

// Near sunset, a wall-clock time on a Badí‘ date can occur once, twice, or
// not at all, so `and_location` returns `LocalMoments<BadiMoment>`.
let moments = naw_ruz.and_time(seven_pm).and_location(&littleton)?;

// Shorthand for the same lookup:
let same = littleton.at(181, BadiMonth::Baha, 1, seven_pm)?;
assert_eq!(same, moments);
assert!(moments.one().is_some());
```

## How it works

This is a short summary. You can also read
[how the dates are calculated and checked](https://github.com/bahai-day/badi-date-rs/blob/main/tools/year-table/README.md)
and [how days work in the far north and south](https://github.com/bahai-day/badi-date-rs/blob/main/tools/clock-regions/README.md).

### Algorithms and performance

- **Year table (172–1155 BE):** Naw-Rúz and the Twin Holy Birthdays are
  precomputed offline from published astronomical theories (VSOP2013 for the
  Sun, ELP/MPP02 for the Moon, IAU 2006/2000A precession/nutation, and ΔT,
  the correction in seconds for the Earth's slightly uneven rotation)
  following the rules in the
  [Universal House of Justice letter of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1),
  and stored in a compact table inside the crate. Lookups take nanoseconds.
  For 172–221 BE (2015–2064) every date matches the official World Centre
  table; years after 221 BE use the same rules and are unconfirmed
  ([`BadiDateLike::is_confirmed`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#tymethod.is_confirmed)).
- **Historical years (1–171 BE):** Before the worldwide implementation in
  172 BE (2015), the crate uses the fixed Western dates (Naw-Rúz on
  21 March; Birth of the Báb on 20 October; Birth of Bahá’u’lláh on
  12 November).
- **Local sun times:** Sunset, sunrise, and solar noon are computed at
  runtime for a location's WGS-84 [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) using `solar-positioning`
  (US Naval Observatory definition: Sun's center 50′ below a sea-level
  horizon). Solar noon is when the Sun crosses the north-south line, close to
  its highest point of the day.
- **Observed or real:** `sunset` and `sunrise` give the times the Bahá’ís at
  a location observe, which may be clock times. `real_sunset` and
  `real_sunrise` always give the actual Sun.
- **Noon and midnight:** `standard_noon` and `standard_midnight` are 12:00
  and 0:00 in standard time, the clock without daylight saving, everywhere:
  so 13:00 and 1:00 on the clock during daylight saving time. `solar_noon` and `solar_midnight` are the Sun's everywhere. All four
  fall on the Badí‘ date asked for: its midnight first, then its noon.
- **Clock regions:** Locations inside a [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) (such as Alaska,
  northern Canada, Finland, Iceland, Norway, or Shetland) follow that
  region's National Spiritual Assembly rule. Outside those regions and
  beyond 60° N or S, the crate falls back to 18:00 for day start and 06:00
  for sunrise.

### Edge cases

- **Ambiguous or missing clock times:** Because sunset moves earlier or
  later each day (and clocks shift for daylight saving time), a wall-clock
  time on a Badí‘ date can occur **once**, **twice** (even on two different
  Gregorian days), or **not at all**. [`BadiDateTime::and_location`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html#method.and_location) and
  [`Location::at`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.at) return [`LocalMoments`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html) to represent all three cases
  explicitly.
- **Skipped calendar days:** If a time zone skips an entire calendar day
  (for example, Samoa skipping 30 December 2011), the Badí‘ date that would
  end on that day never happens at that location. A [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) moved
  onto that date goes to the next date that does happen there.
- **Before a place had a clock:** Where the time zone data has none, as in
  Antarctica before a station opened, the crate uses the first real
  standard time the place gets, so the Badí‘ day still begins in the evening.
- **Leap seconds:** As in Jiff, second `60` becomes `59`.
- **Sunset after midnight:** By design, this crate does not represent it: a
  Badí‘ day begins in the evening, before midnight. Where people live, the
  Sun sets after midnight only in the far north and south, and there the
  day begins at a clock time instead (see **Clock regions** above).

### Error handling

- Operations that can fail return `Result<T, BadiDateError>`, including any
  calculation that leaves the supported range (1–1155 BE). The `+` and `-`
  operators panic instead, as in Jiff.
- Values that can legitimately be absent (such as a Holy Day on an ordinary
  day, or real sunset during polar day/night) return `Option<T>`.
- Use `new` for values that might be invalid, such as what a user types: it
  returns an `Err`. Use [`BadiDate::constant`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.constant) and [`Coordinates::constant`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html#method.constant)
  for fixed values in your code: an invalid one does not compile in a
  `const`, and panics anywhere else.
- Any panic a caller can cause is documented under "Panics". Any other
  panic is a bug in this crate.

## Serialization (JSON)

Core types implement serde's `Serialize` and `Deserialize`:

| Type | JSON shape |
|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | `"183-14-05"` |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | `{"date":"183-14-05","time":"19:00:00"}` |
| [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) | `{"latitude":39.61332,"longitude":-105.01665}` |
| [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) | `{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}` |
| [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) | `{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}}` |
| [`BadiMonth`](https://docs.rs/badi-date/latest/badi_date/enum.BadiMonth.html) | `"Jalal"` |
| [`BadiWeekday`](https://docs.rs/badi-date/latest/badi_date/enum.BadiWeekday.html) | `"Jalal"` |
| [`YearName`](https://docs.rs/badi-date/latest/badi_date/enum.YearName.html) | `"Javab"` |
| [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html) | `"NawRuz"` |
| [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) | `"Feast"`, `{"HolyDay":"NawRuz"}` |

To share a [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) with a Badí‘ library in JavaScript, Swift, Python,
C#, Java or Ruby, save it in that library's form: see the table in
[`badi_date::serde`](https://docs.rs/badi-date/latest/badi_date/serde/).

A [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html)'s time zone is serialized as an IANA name or a fixed offset
(`±HH[:MM[:SS]]`). POSIX and unknown time zones have no stable serialized
form, so serializing a location with one returns an error.

```rust
use badi_date::{BadiMoment, Coordinates, Location};
use jiff::{civil::Date, tz};

let littleton = Location::new(
    Coordinates::new(39.613319, -105.016647)?,
    tz::get!("America/Denver"),
);
let moment = littleton.time_zone().to_zoned_datetime(
    Date::new(2026, 3, 20)?.at(18, 0, 0, 0),
)?;
let badi = BadiMoment::at(moment, &littleton)?;

let json = serde_json::to_string(&badi)?;
assert_eq!(
    json,
    r#"{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.61332,"longitude":-105.01665},"time_zone":"America/Denver","approximate":false}}"#,
);

let back: BadiMoment = serde_json::from_str(&json)?;
assert_eq!(back, badi);
```

## Cargo features

- **`chrono-compat`**: Optional conversions with `chrono` and `chrono-tz`.
  Adds `BadiMoment::at_chrono`,
  `TryFrom<BadiMoment> for chrono::DateTime<chrono_tz::Tz>`, and the
  `chrono_compat` module for times, durations, and zones. Named zone
  conversions use Jiff's bundled IANA rules while preserving the exact
  instant.
- **`unstable-format`**: Formatting and parsing Badí‘ dates and times as
  text (`format` module). Opt-in while format codes may still change.

By default, neither `chrono` nor `chrono-tz` is in the dependency tree.
Time zones loaded by name come from Jiff's bundled IANA database rather
than host system files, so results are identical across platforms.

Upgrading from 0.2? See the [0.3 migration guide](https://docs.rs/badi-date/latest/badi_date/migration_0_3/).

## Known limitations

The last supported year is 1155 BE, which ends in March 2999. The Earth's
rotation varies slightly, so finding the Sun's position needs a small
correction in seconds, called ΔT. The `solar-positioning` crate estimates
ΔT only up to the start of the year 3000, and 1156 BE ends in March 3000.

Fixed clock times in the far north and south follow national rules where
known. Several countries near 60° north or south have no rule known to this
crate; every country's rule, and what the crate does without one, is in the
table on [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html). If a National Spiritual Assembly uses a different
rule, please [open an issue](https://github.com/bahai-day/badi-date-rs/issues)
with its source.

## Sources

- Calendar rules:
  [The Universal House of Justice, 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
- Official dates for 172–221 BE (2015–2064):
  [The Bahá’í Calendar, bahai.org](https://www.bahai.org/action/devotional-life/calendar)
  (all sources and verification details:
  [docs/sources/README.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/sources/README.md))

This is an independent open-source library. It is not an official library
of the Bahá’í Faith and is not endorsed by any Bahá’í institution. For more
information about the Bahá’í Faith, visit [bahai.org](https://www.bahai.org).

<!-- cargo-rdme end -->

## Installation

```bash
cargo add badi-date@0.3 jiff
```

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Migrating from 0.2 to 0.3

See [docs/migration-0.3.md](docs/migration-0.3.md) for why 0.3 moved to Jiff,
all type and method renames, and optional `chrono-compat` examples.

## Contributions and feedback

Contributions, feedback, and test cases for unusual locations or edge cases are
welcome. Please open an issue if any documentation is unclear.

This crate is licensed under the MIT license. By opening an issue or pull
request, you agree that your contribution is also licensed under MIT.

## Equivalent packages in other languages

Thanks to the authors of these packages that inspired and informed this crate:

| Language | Package | Author |
| --- | --- | --- |
| JavaScript / TypeScript | [badiDate](https://github.com/janrg/badiDate) | @janrg |
| Dart / Flutter | [badi_date](https://github.com/Soroosh/badi_date) | @Soroosh |

## Links

- [The Bahá’í Calendar (official site of the Bahá’í World)](https://www.bahai.org/action/devotional-life/calendar)
- [Bahá’í calendar (Wikipedia)](https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar)
- [Live Badí‘ Calendar at badi-calendar.com](https://www.badi-calendar.com/today)
