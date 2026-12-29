# badi-date

[![crates.io](https://img.shields.io/crates/v/badi-date.svg)](https://crates.io/crates/badi-date)
[![docs.rs](https://img.shields.io/docsrs/badi-date)](https://docs.rs/badi-date)
[![License: MIT](https://img.shields.io/crates/l/badi-date.svg)](LICENSE)

<!-- cargo-rdme start -->

Rust implementation of the Badí‘ (Bahá’í) calendar.

Convert between Badí‘ and Gregorian dates, perform arithmetic in either calendar,
and calculate local sunset and sunrise, which use clock times at
designated high latitude regions automatically. Look up Bahá’í Holy
Days, Feasts, Ayyám-i-Há, and the Fast for years 1 to 1155 of the Bahá’í
Era (March 1844 to March 2999).

The Bahá’í calendar, known as the Badí‘ calendar, is a solar calednar
introduced by the Báb. Bahá’u’lláh confirmed and adopted it, fixing its
commencement in 1844. Each year has 19 months of 19 days each,
plus several intercalary days (Ayyám-i-Há) before the last month. See the
[calendar overview](#the-badí-calendar-at-a-glance).

Upgrading from 0.2? See the [0.3 migration guide](https://docs.rs/badi-date/latest/badi_date/migration_0_3/).
Why the switch to Jiff? Chrono is no longer maintained, see [`chrono-compat`](#cargo-features)
for interim compatibility.

## Quick start

Add `badi-date` and [Jiff](https://docs.rs/jiff) to your project:

```sh
cargo add badi-date@0.3 jiff@1
```

A Badí‘ day runs from **sunset to sunset**. Its Gregorian date is the day
it **ends**. For example, Naw-Rúz (New Year) falls on 21 March 2027, so
it begins at local sunset on 20 March. To find that sunset in Nairobi,
put this in `src/main.rs` and run `cargo run`:

```rust
use badi_date::{BadiDate, BadiDateLike, BahaiHolyDay, Coordinates, Location};
use jiff::{civil::Date, tz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let date = BadiDate::try_from(Date::new(2027, 3, 21)?)?;
    assert_eq!(date.holy_day(), Some(BahaiHolyDay::NawRuz));
    assert_eq!(date.to_string(), "184-01-01");

    let nairobi = Location::new(
        Coordinates::new(-1.2921, 36.8219)?,
        tz::get!("Africa/Nairobi"),
    );
    let start = date.start(&nairobi);
    assert_eq!(start.zoned().date(), Date::new(2027, 3, 20)?);
    println!("Naw-Rúz begins at {}", start.zoned());
    println!("Today in Nairobi: {}", nairobi.now().date());
    Ok(())
}
```

Use `Date::from(date)` to convert back to the Gregorian date. If you
already have a timestamp, [`BadiMoment::at`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html#method.at) tells you which Badí‘ day
is in progress at a given [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html).

## Which type should I use?

| Type | Use it for | Jiff counterpart |
|---|---|---|
| [`BadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html) | A calendar date without a time or location, such as 1 Bahá 184 | [`jiff::civil::Date`](https://docs.rs/jiff/latest/jiff/civil/date/struct.Date.html) |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | A date and a wall-clock time at no particular location, such as `184-06-16 13:06` (13:06 on 16 Raḥmat 184 B.E. -- 9 July, 2027 -- Martyrdom of the Báb). | [`jiff::civil::DateTime`](https://docs.rs/jiff/latest/jiff/civil/datetime/struct.DateTime.html) |
| [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) | An exact instant at a [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) (coordinates and a time zone), such as sunset in Vancouver | [`jiff::ZonedDateTime`](https://docs.rs/jiff/latest/jiff/zoned/struct.ZonedDateTime.html) |

Import [`BadiDateLike`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html) for methods shared by all three types, such as
`holy_day`, `next_feast`, and `checked_add`. To list observances for a
month or a range of dates, use [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html).

### Adding a month

Arithmetic uses [Badí‘ calendar units](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#adding-and-subtracting)
unless the method name includes `gregorian`. One Badí‘ month after
Naw-Rúz 184 is 1 Jalál (9 April). One Gregorian month after Naw-Rúz
is 13 Jalál (21 April).

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMonth};
use jiff::ToSpan;

let naw_ruz = BadiDate::naw_ruz(184)?;

assert_eq!(naw_ruz + 1.month(), BadiDate::new(184, BadiMonth::Jalal, 1)?);
assert_eq!(
    naw_ruz.checked_add_gregorian(1.month())?,
    BadiDate::new(184, BadiMonth::Jalal, 13)?,
);
```

### Iterating in either direction

Use [`BadiDateLike::series`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#tymethod.series) to iterate forward or backward. Each value is
calculated from the starting value. [`BadiDate::iter_days`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.iter_days) is the
forward-only convenience for consecutive days.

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

A Badí‘ date starts at sunset and ends at the next sunset, so most dates
are a little longer or shorter than 24 hours. It follows that:

- **In spring, the sun sets later each day.** If sunset is at 19:00 today
  and 19:02 tomorrow, the date lasts 24 hours and 2 minutes. 19:01
  occurs _twice_: once today, just after it starts, and again tomorrow, just before
  it ends.
- **In fall, the sun sets earlier each day.** If sunset is at 19:02 today
  and 19:00 tomorrow, the date lasts 23 hours and 58 minutes. It has no
  19:01: today, 19:01 is just before the date starts, and tomorrow, 19:01
  is just after it ends.
- **Where clocks change for daylight saving time**, an hour is missing on the
  “spring forward” day and happens twice on the “fall back” day.
- **Where a clock repeats a civil day**, a wall-clock time near sunset can
  occur three times: twice on the repeated day and once on the next day.

That's why [`BadiDateTime::and_location`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html#method.and_location) and its shorthand [`Location::at`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.at)
return [`LocalMoments`](https://docs.rs/badi-date/latest/badi_date/enum.LocalMoments.html). Use `one()` if you need exactly one match:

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

### Errors and missing values

- Use [`BadiDate::new`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.new) and [`Coordinates::new`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html#method.new) to check user input.
  In a `const`, [`BadiDate::constant`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDate.html#method.constant) and [`Coordinates::constant`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html#method.constant)
  reject invalid values at compile time. Called at runtime, they panic
  on invalid input.
- `checked_add` and `checked_sub` return an [`Error`](https://docs.rs/badi-date/latest/badi_date/enum.Error.html) if the result
  falls outside the supported range. The `+` and `-` operators panic.
- `holy_day()` returns `None` on an ordinary day. If the Sun never sets,
  `Location::real_sunset` returns `Ok(None)`.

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

## The Badí‘ calendar at a glance

The Badí‘ calendar (also known as the Bahá’í calendar) is a solar calendar. Year 1 BE began at sunset on
20 March 1844. Its first day, 1 Bahá, corresponds to 21 March 1844.

| Part | How it works |
|---|---|
| Day | Begins and ends at local sunset. “_In regions where the days and nights grow long, let times of prayer be gauged by clocks..._” ([Bahá’u’lláh, The Kitáb-i-Aqdas, ¶10](https://www.bahai.org/r/151718082)). In this crate, at latitudes of 60° and above, a fallback of 18:00 replaces sunset, and 06:00 replaces sunrise. [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) designates exceptions decided by their respective National Spiritual Assemblies. |
| Week | 7 days. Saturday, Jalál (“Glory”), through Friday, Istiqlál (“Independence”). |
| Month | 19 months of 19 days each, from Bahá (“Splendour”) to ‘Alá’ (“Loftiness”). |
| Nineteen Day Feast | A gathering held by each Bahá’í locality on the first day of each month that serves as “[the bedrock of Bahá’í community life](https://www.bahai.org/action/institutional-capacity/nineteen-day-feast).” Each Feast includes three parts: devotional, consultative, and social. |
| Ayyám-i-Há | Four or five intercalary days between Mulk (“Dominion”) and ‘Alá’ complete the solar year, during which Bahá’ís are “to provide good cheer for themselves, their kindred and, beyond them, the poor and needy....” |
| The Fast | Bahá’ís fast from sunrise to sunset during the 19 days of ‘Alá’, the last month. |
| Holy Days | Eleven each year. Work is suspended on nine of them. |
| Naw-Rúz | Literally, “New Day.” The Bahá’í New Year on which a feast of celebration is held. One of the nine Holy Days on which work is suspended. |
| Twin Holy Birthdays | The Birth of the Báb and the Birth of Bahá’u’lláh, two of the nine Holy Days on which work is suspended. The only dates on a lunar schedule, taking place on the first and second day following the eighth new moon after Naw-Rúz. |
| [Váḥid and Kull-i-S͟hay’](https://docs.rs/badi-date/latest/badi_date/struct.BadiCycle.html) | Cycles of years. 19 named years, from Alif (“A”) to Váḥid (“Unity”), make a Váḥid. 19 Váḥids (361 years) make a Kull-i-S͟hay’ (“all things”). |

### How the dates are set

Since 172 BE (2015), the worldwide calendar has used Ṭihrán, Iran, the birthplace of
Bahá’u’lláh, as its reference point, following the
[Universal House of Justice's message of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1).

- **Naw-Rúz** (1 Bahá) is the Badí‘ day in Ṭihrán that contains the vernal
  (March) equinox. If the equinox occurs before sunset, Naw-Rúz is the day
  ending at that sunset; if at or after sunset, it is the day beginning at
  that sunset.
- **The Twin Holy Birthdays** celebrate the Birth of the Báb and the
  Birth of Bahá’u’lláh. They fall on the two days following the Badí‘
  day in Ṭihrán that contains the eighth new moon after Naw-Rúz.

The crate [calculates and checks these dates](https://github.com/bahai-day/badi-date-rs/blob/main/tools/year-table/README.md)
ahead of time, so a lookup needs no astronomical calculations.

| Years | Dates used by the crate |
|---|---|
| 1–171 BE | The [fixed Gregorian dates observed in the West](https://github.com/bahai-day/badi-date-rs/blob/main/docs/sources/README.md), including 21 March for Naw-Rúz. |
| 172–221 BE (2015–2064) | Every date matches the [Bahá’í World Centre table](https://www.bahai.org/action/devotional-life/calendar). |
| 222–1155 BE | Calculated by the same rules and unconfirmed. [`BadiDateLike::is_confirmed`](https://docs.rs/badi-date/latest/badi_date/trait.BadiDateLike.html#method.is_confirmed) returns `false`. |

The last supported year is 1155 BE. The next year ends in March 3000,
but `solar-positioning` estimates ΔT, the correction for Earth's uneven
rotation, only up to the start of 3000.

### Local times

A Badí‘ date corresponds to the same Gregorian date worldwide. Which
Badí‘ day is in progress **right now** depends on where you are.
A [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) combines coordinates for the Sun's position with a time
zone for the local clock. If you only know the time zone,
[`Location::approximate_from_time_zone`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.approximate_from_time_zone) uses its main city.

- **Sunrise and sunset.** [`Location::sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunrise) and [`Location::sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.sunset)
  give the times used for observance. For astronomical times, use
  [`Location::real_sunrise`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunrise) and [`Location::real_sunset`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html#method.real_sunset). These use
  [`solar-positioning`](https://docs.rs/solar-positioning) and the
  [US Naval Observatory definition](https://aa.usno.navy.mil/faq/RST_defs):
  the Sun's center is 50′ below a sea-level horizon.
- **Clock regions.** In the far north and south, some communities use
  fixed times. [`ClockRegion`](https://docs.rs/badi-date/latest/badi_date/enum.ClockRegion.html) lists the rules and their sources.
  Outside those regions, beyond 60° north or south, the crate uses
  18:00 for the start of the day and 06:00 for sunrise.
  See [how the regions are determined](https://github.com/bahai-day/badi-date-rs/blob/main/tools/clock-regions/README.md).
- **Noon and midnight.** `standard_noon` and `standard_midnight` use
  12:00 and 00:00 in standard time. With one hour of daylight saving,
  the clock reads 13:00 and 01:00. `solar_noon` and `solar_midnight`
  follow the Sun. On a Badí‘ date, midnight comes before noon.

### Edge cases

- **Skipped dates.** Samoa skipped 30 December 2011. The Badí‘ date
  ending on that day never occurred there. Moving a [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) to
  a skipped date takes it to the next date observed there.
- **Before a location had a clock.** For dates before an Antarctic
  station opened, for example, the crate uses the station's first
  standard time.
- **Leap seconds.** As in Jiff, second `60` becomes `59` when read from text
  or JSON, and also when converted from Chrono.
- **Sunset after midnight.** The crate does not represent a sunset after
  midnight. In Fairbanks, Alaska, for example, the Sun sets around 00:48
  in late June. The Badí‘ day there begins at a fixed clock time.

## Cargo features

All features are optional. The crate uses Jiff's bundled
[IANA time zone database](https://www.iana.org/time-zones) for named zones.

- **`serde`** enables serialization and deserialization for the crate's
  types and for dependencies that support it, including Jiff.
- **`unstable-format`** enables [formatting and parsing](https://docs.rs/badi-date/latest/badi_date/format/)
  in English and Arabic. The format codes may change.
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

Dates use `year-month-day`, with month `00` for Ayyám-i-Há.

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

A [`BadiMoment`](https://docs.rs/badi-date/latest/badi_date/struct.BadiMoment.html) is saved with its Badí‘ date, its Gregorian date and clock
time, and its place:

```rust
use badi_date::{BadiMoment, BadiMonth, Coordinates, Location};
use jiff::{civil::Time, tz};

let lima = Location::new(
    Coordinates::new(-12.0464, -77.0428)?,
    tz::get!("America/Lima"),
);
// The Feast of Qawl, at 19:00.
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

`moment` is in the form Jiff saves a
[`ZonedDateTime`](https://docs.rs/jiff/latest/jiff/zoned/struct.ZonedDateTime.html), and gives the exact instant.
`date` is there for people to read and for searching. When a moment is
read, its date is worked out again from `moment` and the place, so a
program that writes moments can leave `date` out:

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMoment, BadiMonth};

let moment: BadiMoment = serde_json::from_str(r#"{
  "moment": "2027-03-21T12:00:00+11:00[Australia/Sydney]",
  "latitude": -33.8688,
  "longitude": 151.2093
}"#)?;
assert_eq!(moment.date(), BadiDate::new(184, BadiMonth::Baha, 1)?);
```

An approximate [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html), or a moment at one, also has
`"approximate": true`. The time zone must be an IANA name or a fixed offset
(`±HH[:MM[:SS]]`). Serializing a POSIX or unknown time zone returns an
error.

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
