# badi-date

Upgrading from 0.2? See [Migrating from 0.2 to 0.3](#migrating-from-02-to-03).

<!-- cargo-rdme start -->

A Rust crate that provides types and conversions between the Gregorian and Badi (Bahá’í) calendars for the Rust language.

Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há are computed from
astronomy, under the rules in the
[Universal House of Justice letter of 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1).
For 172–221 BE (2015–2064) they agree with the official dates on that
page; later years are unconfirmed.

Expected failures return a [`Result`](https://doc.rust-lang.org/stable/core/result/enum.Result.html) with a [`BadiDateError`](https://docs.rs/badi-date/latest/badi_date/enum.BadiDateError.html); operations
that could leave the supported years (1–1155 BE) fail this way. A value
that can legitimately be absent is an [`Option`](https://doc.rust-lang.org/stable/core/option/enum.Option.html). Invalid public input
returns an error, not an undocumented panic. An `expect` or `unreachable!`
inside the crate asserts a condition the code guarantees; reaching it means
a bug in the crate, not an error for the caller to handle.

## The three date types

They follow chrono's three. "Naive" means no location is attached.

| Type | Holds | Use it for | Like chrono's |
|---|---|---|---|
| [`NaiveBadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.NaiveBadiDate.html) | a Badí‘ date | a calendar, a Holy Day | [`NaiveDate`](https://docs.rs/chrono/latest/chrono/struct.NaiveDate.html) |
| [`NaiveBadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.NaiveBadiDateTime.html) | a Badí‘ date and a clock time | a clock time announced on a date ("noon on 17 Raḥmat") | [`NaiveDateTime`](https://docs.rs/chrono/latest/chrono/struct.NaiveDateTime.html) |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | one moment at a location, and the Badí‘ date in progress there | now, a time from a database | [`DateTime`](https://docs.rs/chrono/latest/chrono/struct.DateTime.html) |

## Saved as JSON

Every type in this crate implements serde's `Serialize` and
`Deserialize`. An enum is saved by the name of its variant, as chrono's
`Month` is. In JSON:

| Type | Saved as |
|---|---|
| [`NaiveBadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.NaiveBadiDate.html) | `{"year":183,"month":"AyyamIHa","day":2}` |
| [`NaiveBadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.NaiveBadiDateTime.html) | `{"date":{"year":183,"month":"AyyamIHa","day":2},"time":"19:00:00"}` |
| [`Coordinates`](https://docs.rs/badi-date/latest/badi_date/struct.Coordinates.html) | `{"latitude":39.613319,"longitude":-105.016647}` |
| [`Location`](https://docs.rs/badi-date/latest/badi_date/struct.Location.html) | `{"coordinates":{"latitude":39.613319,"longitude":-105.016647},"time_zone":"America/Denver","approximate":false}` |
| [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) | `{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.613319,"longitude":-105.016647},"time_zone":"America/Denver","approximate":false}}` |
| [`BadiMonth`](https://docs.rs/badi-date/latest/badi_date/enum.BadiMonth.html) | `"Jalal"` |
| [`BadiWeekday`](https://docs.rs/badi-date/latest/badi_date/enum.BadiWeekday.html) | `"Jalal"` |
| [`YearName`](https://docs.rs/badi-date/latest/badi_date/enum.YearName.html) | `"Javab"` |
| [`BahaiHolyDay`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiHolyDay.html) | `"NawRuz"` |
| [`BahaiEvent`](https://docs.rs/badi-date/latest/badi_date/enum.BahaiEvent.html) | `"Feast"`, `{"HolyDay":"NawRuz"}` |
| [`DayChangeAction`](https://docs.rs/badi-date/latest/badi_date/enum.DayChangeAction.html) | `"Keep"` |
| [`CoordinatesError`](https://docs.rs/badi-date/latest/badi_date/enum.CoordinatesError.html) | `"LatitudeInvalid"` |

Example: save a [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html) and read it back:

```rust
use badi_date::{BadiDateTime, Coordinates, Location};
use chrono::TimeZone;

let denver: chrono_tz::Tz = "America/Denver".parse().unwrap();
let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), denver);
let moment = denver.with_ymd_and_hms(2026, 3, 20, 18, 0, 0).unwrap();
let badi = BadiDateTime::at(moment, littleton).unwrap();

let json = serde_json::to_string(&badi).unwrap();
assert_eq!(
    json,
    r#"{"moment":"2026-03-20T18:00:00-06:00","location":{"coordinates":{"latitude":39.613319,"longitude":-105.016647},"time_zone":"America/Denver","approximate":false}}"#,
);

let back: BadiDateTime = serde_json::from_str(&json).unwrap();
assert_eq!(back, badi);
```

## Example: create [`NaiveBadiDate`](https://docs.rs/badi-date/latest/badi_date/struct.NaiveBadiDate.html)

```rust
use badi_date::{NaiveBadiDate, BadiMonth, BadiDateLike};
let badi_date = NaiveBadiDate::new(181, BadiMonth::Ala, 19).unwrap();
assert_eq!(
    NaiveBadiDate::new(182, BadiMonth::Baha, 1).unwrap(),
    badi_date.add_days(1).unwrap(),
);
```

## Example: moments, sunsets and Holy Days at a location, as a [`BadiDateTime`](https://docs.rs/badi-date/latest/badi_date/struct.BadiDateTime.html)

```rust
use badi_date::{
    BadiDateLike, BadiDateTime, BadiMonth, BahaiHolyDay, Coordinates, Location, NaiveBadiDate,
};
use chrono::TimeZone;
use chrono_tz::Tz;

// Replace with your location: its WGS-84 coordinates and time zone
let denver: Tz = "America/Denver".parse().unwrap();
let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), denver);

// A specific moment before sunset
let date = denver.with_ymd_and_hms(2024, 3, 19, 18, 0, 0).unwrap();
let badi = BadiDateTime::at(date, littleton).unwrap();
assert_eq!(
    badi.date(),
    NaiveBadiDate::new(180, BadiMonth::Ala, 19).unwrap()
);

// Now, and the sunsets that begin and end today's Badí‘ date
let now = BadiDateTime::now(littleton).unwrap();
let start = now.date().start(littleton);
let end = now.date().end(littleton).unwrap();
assert!(start <= now && now < end);

// Location off: only the time zone is known, so use its main city
let approximate = Location::approximate_from_time_zone(denver).unwrap();
assert!(approximate.is_approximate());
let badi = BadiDateTime::at(date, approximate).unwrap();
assert_eq!(badi.date(), NaiveBadiDate::new(180, BadiMonth::Ala, 19).unwrap());

// Declaration of the Báb
let declaration = NaiveBadiDate::new(181, BadiMonth::Azamat, 8).unwrap();
assert_eq!(
    declaration.holy_day(),
    Some(BahaiHolyDay::DeclarationOfTheBab),
);
assert!(declaration.holy_day().unwrap().work_suspended());

let naw_ruz = NaiveBadiDate::new(182, BadiMonth::Baha, 1).unwrap();
let ascension = naw_ruz.previous_holy_day().unwrap();
assert_eq!(
    ascension,
    NaiveBadiDate::new(181, BadiMonth::Qawl, 6).unwrap()
);
assert_eq!(
    ascension.holy_day(),
    Some(BahaiHolyDay::AscensionOfAbdulBaha),
);
assert!(!ascension.holy_day().unwrap().work_suspended());
```

## Example: a clock time on a Badí‘ date, at a location

```rust
use badi_date::{BadiMonth, Coordinates, Location, NaiveBadiDate};
use chrono::NaiveTime;
let denver: chrono_tz::Tz = "America/Denver".parse().unwrap();
let littleton = Location::new(Coordinates::new(39.613319, -105.016647).unwrap(), denver);
let naw_ruz = NaiveBadiDate::new(181, BadiMonth::Baha, 1).unwrap();
let seven_pm = NaiveTime::from_hms_opt(19, 0, 0).unwrap();
// One moment, two or none: near sunset a clock time can happen twice or not at all.
let moment = naw_ruz.and_time(seven_pm).and_location(littleton);

// The same in one call, like chrono's `with_ymd_and_hms`, with a Badí‘ year, month and day
let same = littleton.with_ymd_and_hms(181, BadiMonth::Baha, 1, 19, 0, 0).unwrap();
assert_eq!(same, moment);
assert!(moment.single().is_some());
```

## Known limitations

The clock times in the far north and south (“Clock times in the far north
and south” in [docs/design.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/design.md))
follow national rules where the crate knows them. Several countries near
60° north or south have no rule the crate knows of; they are listed in
“Clock times beyond 60°, Shetland excepted” in
[DECISIONS.md](https://github.com/bahai-day/badi-date-rs/blob/main/DECISIONS.md).
If a National Spiritual Assembly keeps a different rule, please
[open an issue](https://github.com/bahai-day/badi-date-rs/issues) with its
source, and the crate will follow it.

## Background

The Bahá’í calendar, known as the Badí‘ calendar, is a **solar** calendar that simplifies the year with 19 months of 19 days each, with 4 or 5 intercalary days known as Ayyám-i-Há between months 18 and 19, and starts with year 1 on sunset, Naw-Rúz, 21 March, 1844.

Each Bahá’í / Badi day starts at sunset in the local area (thus, like other calendars, the start of the day is “rolling” across the world from east to west). In the case of extreme north and south latitudes, the start of day time is instead fixed by clocks (usually 18:00; the regions and clock times are in “Clock times in the far north and south” in [docs/design.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/design.md)). This crate includes calculation of local sunset times for a given latitude, longitude, and time zone.

The current Bahá’í Era (B.E.) year can be calculated by subtracting 1844 from the current Gregorian year prior to Naw-Rúz, or 1843 from the current Gregorian year after Naw-Rúz. Another way:
```text
bahai_year = current_gregorian_year - 1844
if current_date >= naw_ruz_of_current_gregorian_year
    bahai_year = bahai_year + 1
```

Ayyám-i-Há (the intercalary days) is fixed to start on the 342nd day of each Badi year, thus the month and day of the month prior to Ayyám-i-Há are calculated as follows:
```text
badi_month = 1 + (day_of_badi_year - 1) / 19
badi_day = 1 + (day_of_badi_year - 1) % 19
```

and after Ayyám-i-Há as follows:
```text
badi_month = 19
badi_day = day_of_badi_year - (341 + number_of_days_in_ayyamiha)
```

> “The Festival of Naw-Rúz falleth on the day that the sun entereth the sign of Aries, even should this occur no more than one minute before sunset.” – Bahá’u’lláh

Naw-Rúz falls on the Badí‘ day, from sunset to sunset in Ṭihrán, Iran (the birthplace of Bahá’u’lláh), in which the vernal equinox occurs. Due to the Gregorian calendar not being a true solar calendar, Naw-Rúz shifts between 20 and 21 March each year.

> “The adoption of a new calendar in each dispensation is a symbol of the power of Divine Revelation to reshape human perception of material, social, and spiritual reality. Through it, sacred moments are distinguished, humanity’s location in time and space reimagined, and the rhythm of life recast.” — <cite>[The Universal House of Justice, 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)</cite>

### Sources

- Rules: [The Universal House of Justice, 10 July 2014](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/20140710_001/1)
- Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há for 172–221 BE (2015–2064): [The Bahá’í Calendar, bahai.org](https://www.bahai.org/action/devotional-life/calendar). The crate is tested against these dates; see [docs/README.md](https://github.com/bahai-day/badi-date-rs/blob/main/docs/README.md).

Not an official library of the Bahá’í Faith, or endorsed by any Bahá’í institution. For more information about the Bahá’í Faith, visit [bahai.org](https://www.bahai.org).

<!-- cargo-rdme end -->

## Migrating from 0.2 to 0.3

1. **Update:** `cargo add badi-date@0.3`. If you used the `now` crate only for `tz.now()`, `cargo remove now`.

2. **Imports:** replace your `use badi_date::{...}` line with:
   ```rust
   use badi_date::prelude::*;
   ```
   The traits `BadiDateOps`, `HolyDayProviding`, `FromDateTime`, `ToDateTime` and `LocalBadiDateLike` are gone; their methods are now on `BadiDateLike`.

3. **Define your location once.** In 0.2 you passed a time zone and `Option<Coordinates>` around; in 0.3 they are one `Location`:
   ```rust
   let location = Location::new(Coordinates::new(39.613319, -105.016647)?, denver);
   // 0.2's `None` (no coordinates): use the time zone's main city instead
   let location = Location::approximate_from_time_zone(denver)?;
   ```

4. **Search and replace** (whole words):

   | 0.2 | 0.3 |
   | --- | --- |
   | `BadiDate` | `NaiveBadiDate` |
   | `LocalBadiDate::from_datetime(dt, coords)` | `BadiDateTime::at(dt, location)` |
   | `LocalBadiDate::new(y, m, d, tz, coords)` | `NaiveBadiDate::new(y, m, d)?`, then pass the location where you need it: `.start(location)`, `.end(location)?`, `.sunrise(location)?`, `.midnight(location)?`. For a clock time on that date: `location.with_ymd_and_hms(y, m, d, h, min, s)?` (one, two or no moments, as in chrono) |
   | `LocalBadiDate` (type) | `BadiDateTime` |
   | `tz.now()` then `from_datetime` | `BadiDateTime::now(location)` |
   | `.timezone()` | `.location().time_zone()` |
   | `.coordinates()` | `.location().coordinates()` (no longer an `Option`) |
   | `.start()`, `.end()`, `.midnight()` returning `DateTime<Tz>` | `.start().datetime()`, `.end()?.datetime()`, `.midnight().datetime()` |
   | `u8` for years | `u16` |
   | `error.message()` | `error.to_string()` |

5. **Add `?` where a call can fail.** These return `Result`: `add_days`, `add_months`, `next_day`, `previous_day`, `next_month`, `previous_month`, `next_feast`, `previous_feast`, `previous_or_current_feast`, `next_naw_ruz`, `previous_naw_ruz`, `end`, `NaiveBadiDate::{sunrise, midnight}`, `BadiMonth::number_of_days` and `BahaiHolyDay::day_of_year`. `NaiveBadiDate::start` and `BadiDateTime::{start, sunrise, midnight}` return a moment directly. `NaiveBadiDateTime::and_location` returns `MappedLocalTime` directly.

Before and after:
```rust
// 0.2
let coords = Some(Coordinates::new(39.613319, -105.016647).unwrap());
let badi = LocalBadiDate::from_datetime(date, coords).unwrap();
let sunset = badi.end();
let tomorrow = badi.next_day();

// 0.3
let location = Location::new(Coordinates::new(39.613319, -105.016647)?, denver);
let badi = BadiDateTime::at(date, location)?;
let sunset = badi.end()?.datetime();
let tomorrow = badi.next_day()?;
```

## CHANGELOG

See [CHANGELOG.md](CHANGELOG.md).

The crate is tested against the official dates, and at edge cases such as daylight-saving changes, sunsets after midnight, and the far north and south.

## Installation

```
cargo add badi-date@0.3
```

## Usage

```bash
cargo new test_badi_date
cd test_badi_date
cargo add badi_date@0.3
cargo add chrono@0.4
cargo add chrono-tz@0.10
```

## Contributions / Feedback Welcome

Contributions / feedback / **test cases** in interesting locations are very welcome. Please also let me know if any documentation is not clear.

This crate has an MIT license so, by opening an issue or pull request, you agree that your contribution also carries this license and becomes a public part of this project.

## Equivalent packages in other languages

Thanks to the following authors for their work that inspired / contributed to this crate:

| Language      | Package       | Author       |
| ------------- | ------------- | ------------ |
| JavaScript / TypeScript | [badidate](https://github.com/janrg/badiDate) | @janrg |
| Dart / Flutter | [badi_date](https://github.com/Soroosh/badi_date) | @Soroosh |

## Links

- [The Bahá’í Calendar (Official site of the Bahá’í World)](https://www.bahai.org/action/devotional-life/calendar)

- [Bahá’í calendar (Wikipedia)](https://en.wikipedia.org/wiki/Bah%C3%A1%CA%BC%C3%AD_calendar)

- [Live Badi Calendar at badi-calendar.com (Location permission required)](https://www.badi-calendar.com/today)
