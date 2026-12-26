# Migrating to badi-date 0.3

Version 0.3.0 uses [Jiff](https://docs.rs/jiff/) internally and in its
default public API. Chrono and Chrono-Tz are optional behind the
`chrono-compat` feature.

## Why Jiff?

1. **Chrono was deprecated**, and its author recommended moving to Jiff.
2. **Jiff handles IANA time zones correctly**, with a bundled time zone
   database and full support for daylight saving time transitions and
   historical rules.

## Default Jiff API

Add Jiff alongside badi-date:

```toml
[dependencies]
badi-date = "0.3"
jiff = "1.1.1"
```

Use `civil::Date` and `civil::Time` for civil values, `Timestamp` or
`ZonedDateTime` for moments, `tz::TimeZone` for a location's clock, and
`SignedDuration` for elapsed time.

```rust
use badi_date::{BadiDateLike, BadiMoment, Coordinates, Location};
use jiff::{SignedDuration, civil::{Date, Time}, tz};

let zone = tz::get!("America/Denver");
let littleton = Location::new(
    Coordinates::new(39.613319, -105.016647)?,
    zone.clone(),
);
let civil = Date::new(2026, 3, 20)?.at(18, 0, 0, 0);
let moment = zone.to_zoned_datetime(civil)?;
let badi = BadiMoment::at(moment, &littleton)?;
assert_eq!(badi.date().to_string(), "182-19-19");

let later = badi.checked_add(SignedDuration::from_mins(30))?;
let local = later.local();
assert_eq!(local.time(), Time::new(18, 30, 0, 0)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`BadiMoment::at` accepts a `Timestamp`, an owned `ZonedDateTime`, or a
borrowed `&ZonedDateTime`. The `Location` always supplies the coordinates
and output clock; the input value's original zone is not used as the Badí‘
location.

`BadiDate` and `BadiDateTime` remain `Copy`. `Location` and `BadiMoment`
are cheap to clone, not `Copy`. Methods that need a location take `&Location`.
`Location` implements `Hash` manually, using the same IANA names as its
equality and a deterministic representation for other zones. `BadiMoment`
still compares, orders and hashes only by its absolute timestamp.

These `BadiMoment` methods return their value directly, so remove the `?` or
`unwrap()` after them:

| Method | Returns |
|--------|---------|
| `now`, `sunrise`, `solar_noon`, `midnight` | `BadiMoment` |
| `real_solar_noon` | `ZonedDateTime` |
| `real_sunrise`, `real_sunset` | `Option<ZonedDateTime>`: `None` on a day the Sun does not rise or set |

So do `start`, `sunrise`, `solar_noon` and `midnight` of a `BadiDate`, each with
a `&Location`.

For the Badí‘ date at a real sunrise, sunset or solar noon, pass the time to
`BadiMoment::at`. `Location::now()` is a shorthand for `BadiMoment::now`.

For values you know are good, `BadiDate::constant` and
`Coordinates::constant` return the value itself and panic if it is invalid.
Both work in a `const`, where an invalid value does not compile. `new` still
returns a `Result`.

## Adding and subtracting

All three date types take Jiff's own units, with `+` and `-` or with
`checked_add` and `checked_sub`. They are Badí‘ units; for Gregorian ones use
`checked_add_gregorian` and `checked_sub_gregorian`. The docs of `BadiDateLike`
say what each unit means.

| Before | 0.3.0 |
|--------|-------|
| `date.add_days(5)` | `date + 5.days()` or `date.checked_add(5.days())?` |
| `next_month(true)`, `previous_month(true)` | `next_month()?`, `previous_month()?` |
| `date.add_months(1, DayChangeAction::Keep, true)` | `date + 1.month()` or `date.checked_add(1.month())?` |
| `DayChangeAction::FirstInMonth` | add the months, then `.first_of_month()` |
| `DayChangeAction::LastInMonth` | add the months, then `.last_of_month()` |

Import `jiff::ToSpan` for the units. A `BadiMoment` moved onto a date that its
location's clock skipped lands on the next date that happens there.

## Optional Chrono compatibility

Enable the feature explicitly:

```toml
[dependencies]
badi-date = { version = "0.3", features = ["chrono-compat"] }
jiff = "1.1.1"
chrono = { version = "0.4", features = ["serde"] }
chrono-tz = { version = "0.10", features = ["serde"] }
```

```rust
# #[cfg(feature = "chrono-compat")]
# {
use badi_date::{BadiMoment, Coordinates, Location, chrono_compat};
use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::{America::Denver, Tz};

let littleton = Location::new(
    Coordinates::new(39.613319, -105.016647)?,
    chrono_compat::to_jiff_time_zone(Denver)?,
);
let moment = Utc.with_ymd_and_hms(2026, 3, 21, 0, 0, 0).unwrap();
let badi = BadiMoment::at_chrono(moment, &littleton)?;
let back = DateTime::<Tz>::try_from(badi)?;
assert_eq!(back, moment.with_timezone(&Denver));

let jiff_time = chrono_compat::to_jiff_time(chrono::NaiveTime::from_hms_opt(18, 30, 0).unwrap());
let chrono_duration = chrono::TimeDelta::minutes(30);
let jiff_duration = chrono_compat::to_jiff_duration(chrono_duration);
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

Chrono-Tz can contain older timezone rules than Jiff's bundled database.
Converting a zone by name uses Jiff's rules. Converting the resulting instant
back preserves that instant, but Chrono-Tz may render an older offset. The
compatibility layer does not repair Chrono-Tz's rules.

A leap second, `23:59:60`, becomes `23:59:59`, as in Jiff ("Conversions" in
`docs/design.md`).

## Error sources and equality

`BadiDateError` remains `Clone`, but no longer implements `Eq` or `PartialEq`:
its wrapped `jiff::Error` values do not support equality. Match error variants
and compare their domain fields instead of comparing whole errors or their
display text.

Expected Badí‘ outcomes keep their specific domain variants. Otherwise,
`BadiDateError::Jiff` retains an unclassified Jiff failure, and the timezone conversion variants retain both the zone name and their source.
`CalculationFailed` holds the message of a failed astronomical calculation,
whether from this crate or from `solar-positioning`. Use
`std::error::Error::source()` to inspect a wrapped source.

## Renames

| Before | 0.3.0 |
|--------|-------|
| `NaiveBadiDate` | `BadiDate` |
| `NaiveBadiDateTime` | `BadiDateTime` |
| located `BadiDateTime` | `BadiMoment` |
| `NaiveBadiDateDaysIterator` | `BadiDateDaysIterator` |
| `NaiveDateTimeFormat` | `DateTimeFormat` |
| located `DateTimeFormat` | `MomentFormat` |
| `NaiveDateTimeItem` | `DateTimeItem` |
| located `DateTimeItem` | `MomentItem` |
| `BadiMonth::succ` | `BadiMonth::next` |
| `BadiMonth::pred` | `BadiMonth::previous` |
| `NaiveBadiDate::from_yo` | `BadiDate::from_day_of_year` |
| `BadiDateLike::with_yo` | `with_day_of_year` |
| `BadiDateLike::with_ymd` | `with_year_month_day` |
| located `checked_add_signed` | `BadiMoment::checked_add` |
| located `checked_sub_signed` | `BadiMoment::checked_sub` |
| located `naive_local` | `BadiMoment::local` |
| located `datetime` | `BadiMoment::zoned` |
| `Location::with_ymd_and_hms` | `Location::at` |
| `chrono::MappedLocalTime` | `LocalMoments` |

`LocalMoments` has `None`, `One`, and `Two { earlier, later }`. Use `one()`,
`earliest()`, `latest()`, and `map()`. `Two` can be on two different
Gregorian days, not just a DST fold. `BadiMoment::zoned()` returns a reference
to the moment's `ZonedDateTime`.

The format types use our own `Pad` enum rather than Chrono's.

## Timezone and serialization behavior

Zones the crate loads by name come from Jiff's bundled IANA database, never
host zoneinfo files; for zones your program loads, see "Location and time
zone" in `docs/design.md`. Update Jiff to receive timezone-rule updates. Existing JSON shapes, including offset-form `moment` values and
IANA zone names in locations, are unchanged.

`Location::TEHRAN` is defined with `jiff::tz::get!("Asia/Tehran")`.
