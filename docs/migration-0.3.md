# Migrating to badi-date 0.3

Version 0.3.0 uses [Jiff](https://docs.rs/jiff/) internally and in its
default public application programming interface (API). Chrono and Chrono-Tz
are optional behind the
`chrono-compat` feature.

## Why Jiff?

1. **Chrono is deprecated and no longer maintained**, and its maintainers
   recommend moving to Jiff ([Chrono's
   README](https://github.com/chronotope/chrono/blob/main/README.md),
   [issue #1768](https://github.com/chronotope/chrono/issues/1768) and
   [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html),
   retrieved 2026-12-27).
2. **Jiff handles Internet Assigned Numbers Authority (IANA) time zones correctly**,
   with a bundled time zone
   database and full support for daylight saving time transitions and
   historical rules.

## Default Jiff API

Add Jiff alongside badi-date:

```toml
[dependencies]
badi-date = "0.3"
jiff = "1"
```

Use `civil::Date` and `civil::Time` for civil values, `Timestamp` or
`ZonedDateTime` for moments, `tz::TimeZone` for a location's clock, and
`SignedDuration` for elapsed time.

```rust
use badi_date::{BadiDateLike, BadiMoment, Coordinates, Location};
use jiff::{SignedDuration, civil::{Date, Time}, tz};

let zone = tz::get!("Europe/Berlin");
let berlin = Location::new(Coordinates::new(52.5200, 13.4050)?, zone.clone());
let civil = Date::new(2027, 3, 20)?.at(18, 0, 0, 0);
let moment = zone.to_zoned_datetime(civil)?;
let badi = BadiMoment::at(moment, &berlin)?;
assert_eq!(badi.badi_date().to_string(), "183-19-19");

let later = badi.checked_add(SignedDuration::from_mins(30))?;
let local = later.local();
assert_eq!(local.time(), Time::new(18, 30, 0, 0)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`BadiMoment::at` accepts a `Timestamp`, an owned `ZonedDateTime`, or a
borrowed `&ZonedDateTime`. The `Location` always supplies the coordinates
and output clock; the input value's original zone is not used as the Badí‘
location.

`BadiDate` and `BadiDateTime` are `Copy`. `Location` and `BadiMoment`
are cheap to clone, not `Copy`. Methods that need a location take `&Location`.

For the current moment, use `BadiMoment::now(&location)` or `location.now()`.

For values you know are good, `BadiDate::constant` and
`Coordinates::constant` return the value itself and panic if it is invalid.
Both work in a `const`, where an invalid value does not compile. `new` still
returns a `Result`.

## From `LocalBadiDate`

`LocalBadiDate` in 0.2 held a date, a time zone and optional coordinates. In
0.3.0 these are separate:

- `Location`: the coordinates and time zone. Make it once and pass it as
  `&location`.
- `BadiDate`: the date alone. Use it for calendar work, such as the next Feast.
- `BadiMoment`: an exact moment at a location, with its Badí‘ date.

In 0.2:

```rust,ignore
let badi = LocalBadiDate::from_datetime(now, Some(coordinates))?;
let feast = badi.next_feast();
let begins = feast.start();
```

In 0.3.0:

```rust
use badi_date::{BadiDate, BadiDateLike, BadiMoment, BadiMonth, Coordinates, Location};
use jiff::{civil::Date, tz};

let zone = tz::get!("America/Mexico_City");
let location = Location::new(Coordinates::new(19.4326, -99.1332)?, zone.clone());
let now = zone.to_zoned_datetime(Date::new(2027, 3, 20)?.at(18, 0, 0, 0))?;

let badi = BadiMoment::at(now, &location)?;
let feast = badi.badi_date().next_feast()?;
let begins = feast.start(&location);

assert_eq!(feast, BadiDate::new(184, BadiMonth::Baha, 1)?);
assert_eq!(begins.zoned_date_time().date(), Date::new(2027, 3, 20)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Call `next_feast` and the like on the `BadiDate`, then `start`. On a
`BadiMoment` they keep the moment's place in the day, so they don't land on
the sunset that begins it.

| 0.2 | 0.3.0 |
|-----|-------|
| `LocalBadiDate::from_datetime(now, Some(coordinates))` | `BadiMoment::at(now, &location)` |
| `LocalBadiDate::from_datetime(now, None)` | the same, with `Location::approximate_from_time_zone(zone)?` |
| `LocalBadiDate::new(year, month, day, zone, coordinates)` | `BadiDate::new(year, month, day)`, with the `Location` kept beside it |
| `date.start()` | `date.start(&location)`: a `BadiMoment`. Its `zoned_date_time()` is the Gregorian date and time |
| `date.midnight()` | `date.standard_midnight(&location)`: 0:00 standard time, so 1:00 on the clock during daylight saving time. For 0:00 on the clock: `date.and_time(Time::midnight()).and_location(&location)?.earliest()` |
| `date.end()` | `date.end(&location)?` |
| `date.timezone()`, `date.coordinates()` | `location.time_zone()`, `location.coordinates()` |
| `BadiDateOps`, `HolyDayProviding` | `BadiDateLike` |
| `FromDateTime`, `ToDateTime`, `LocalBadiDateLike` | removed: no import needed |
| `with_ymd` | `with_year_month_day` |
| `with_year_and_doy` | `with_day_of_year`: a day not in the year is now `DayOfYearInvalid`, not `DayInvalid` |
| `BadiMonth::Month(14)` | `BadiMonth::Qawl`, or `BadiMonth::try_from(14)?` |
| `BadiMonth::first()`, `BadiMonth::last()` | `BadiMonth::Baha`, `BadiMonth::Ala` |
| the number in `BadiMonth::Month(number)` | `month.number()`: 0 for Ayyám-i-Há |
| `month.validate()` | removed: a `BadiMonth` is always valid |
| `month.english()`, `month.name("en")` | `month.meaning(&langid!("en"))`: `Speech`. `month.name(&langid!("en"))` is now `Qawl` |
| `month.arabic()`, `month.name("ar")` | `month.name(&langid!("ar"))` |
| `month.name("tl")` | `month.transliteration()` |
| `month.additional_meanings()`, `month.name("extra")`, `month.description()` | removed |
| `holy_day.english()`, `holy_day.name("en")` | `holy_day.name(&langid!("en"))` |
| `coordinates.latitude`, `coordinates.longitude` | `coordinates.latitude()`, `coordinates.longitude()` |
| `const` with `Coordinates { latitude, longitude }` | `Coordinates::constant(latitude, longitude)` |
| `CoordinatesError` | `Error::LatitudeInvalid`, `LongitudeInvalid` |
| `BadiDateError::DayInvalid(month, day, max_day)` | `Error::DayInvalid { month, day, days_in_month }` |
| `BadiDateError::MonthInvalid(month)` | the same, with the number instead of a `BadiMonth` |
| `error.message()` | `error.to_string()` |

Import `badi_date::Named` for the month names and `badi_date::langid` for the
language. Names are now `&'static str`, not `String`.

`langid!` only takes a string literal at compile time. For a language tag
that comes at run time (a user setting, a database or a browser's language
header), parse it into `LanguageIdentifier` with `LanguageIdentifier::try_from_str`:

```rust
use badi_date::{BadiMonth, LanguageIdentifier, Named};

let from_config = "ar-EG";
let language = LanguageIdentifier::try_from_str(from_config).expect("a valid language tag");
assert_eq!(BadiMonth::Qawl.name(&language), "قول");
```

Only the language subtag counts, so `ar-EG` is Arabic. Built-in languages
and fallbacks for other tags are listed under [Named](crate::Named).

What behaves differently:

- **Results.** `next_feast`, `previous_feast`, `next_naw_ruz`, `next_day` and
  the others like them return a `Result`; in 0.2 they panicked past the
  supported years. So do `number_of_days` and `BahaiHolyDay::day_of_year`.
- **Holy Days.** `date.holy_day()` returns an `Option<Commemoration>`, not an
  `Option<BahaiHolyDay>`. For the Holy Day itself, use
  `date.holy_day().map(|c| c.holy_day())`. A `Commemoration` also has the rule
  for when the Holy Day is commemorated, `rule()`, and at a location the exact
  time, `moment()`, if the rule sets one.
- **Years** are `u16`, not `u8`, and run to year 1155 of the Bahá’í Era (BE), not 221.
- **No coordinates.** In 0.2, the day then began at 18:00.
  `approximate_from_time_zone` uses sunset at the time zone's main city.
- **Coordinates are checked** and rounded to five decimals, about 1 meter.
  `Coordinates::new` refuses values out of range; 0.2 accepted any.
- **Sunset** can be a few minutes earlier or later than in 0.2, so a moment
  that close to sunset can have a different date.
- **Clock times instead of sunset** apply beyond 60° north or south, and in
  the regions listed by `ClockRegion`. In 0.2 they applied beyond 66°.
- **Equality.** Two `LocalBadiDate`s were equal on the same date in the same
  time zone. Two `BadiMoment`s are equal only at the same instant. To compare
  dates, or keep them in a `HashSet`, use `BadiDate`.
- **Text.** `BadiDate` still prints as `183-14-05`. To print a `BadiMoment`,
  print its `local()` or `zoned_date_time()`, or turn on the `unstable-format`
  feature, which prints and parses the whole moment.
  `Coordinates` print only with that feature too, with the latitude first:
  `12.0464S,77.0428W`, or `12.04640° S, 77.04280° W` with `{:#}`. Without it,
  print `latitude()` and `longitude()`.
- **Names.** Months are written with ‘ and ’ (U+2018, U+2019), not ʻ and ʼ
  (U+02BB, U+02BC): `‘Alá’`. The days of Riḍván are `First Day of Riḍván`,
  `Ninth Day of Riḍván` and `Twelfth Day of Riḍván`, not `1st day of Riḍván`
  and so on.
- **Serde is opt-in.** In 0.2 it was always on. If your program saves or reads
  dates, turn on the `serde` feature:
  `badi-date = { version = "0.3", features = ["serde"] }`.
- **Saved JavaScript Object Notation (JSON).** A `BadiDate` is saved as text, `"183-14-05"`, not
  `{"year":183,"month":{"Month":14},"day":5}`, so 0.3.0 doesn't read dates
  saved by 0.2. Read the old numbers with your own type and pass them to
  `BadiDate::new`. A saved `LocalBadiDate` also has a `timezone` and
  `coordinates`, for its `Location`. A `BadiMonth` is saved as `"Qawl"`, not
  `{"Month":14}`. Saved `Coordinates` and `BahaiHolyDay` values still read.
  Other saved forms are in [`badi_date::serde`](https://docs.rs/badi-date/latest/badi_date/serde/).

## Adding and subtracting

All three date types take Jiff's own units, with `+` and `-` or with
`checked_add` and `checked_sub`. They are Badí‘ units; for Gregorian ones use
`checked_add_gregorian` and `checked_sub_gregorian`. The docs of `BadiDateLike`
say what each unit means.

| Before | 0.3.0 |
|--------|-------|
| `date.add_days(5)` | `date + 5.days()` or `date.checked_add(5.days())?` |
| `next_month(true)`, `previous_month(true)` | `next_month()?`, `previous_month()?` |
| `next_month(false)`, `previous_month(false)`, `add_months` with `false` | removed: adding months always passes over Ayyám-i-Há. `BadiMonth::next` and `BadiMonth::previous` still include it |
| `date.add_months(1, DayChangeAction::Keep, true)` | `date + 1.month()` or `date.checked_add(1.month())?` |
| `DayChangeAction::FirstInMonth` | add the months, then `.first_of_month()` |
| `DayChangeAction::LastInMonth` | add the months, then `.last_of_month()` |

Import `jiff::ToSpan` for the units. A `BadiMoment` moved onto a date that its
location's clock skipped lands on the next date that happens there.

## Iterating a series

All three date types implement `BadiDateLike::series(period)`, following
Jiff's one-way series pattern. The first value is the starting value. Positive
periods run forward, negative periods backward, and a zero period repeats the
starting value indefinitely. Sub-day periods on `BadiDate` may repeat dates.
Each value is calculated from the start in constant work and memory.

```rust
use badi_date::{BadiDate, BadiDateLike};
use jiff::ToSpan;

let start = BadiDate::naw_ruz(184)?;
let forward: Vec<_> = start.series(1.week()).take(3).collect();
assert_eq!(forward, [start, start + 1.week(), start + 2.weeks()]);

let backward: Vec<_> = start.series(-1.day()).take(2).collect();
assert_eq!(backward, [start, BadiDate::new(183, badi_date::BadiMonth::Ala, 19)?]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A `BadiMoment` series suppresses duplicate instants when a skipped civil date
makes two steps land on the same moment. Series end at the supported calendar
or Jiff `Span` limits and implement `FusedIterator`.

`BadiDate::iter_days()` is the forward-only convenience
`date.series(1.day())`. Use `next_day()` and `previous_day()` for cursor-style
browsing and revisiting dates.

## Resolving a local clock time

`LocalMoments::Multiple(Vec<T>)` holds three or more occurrences in
chronological order when a repeated civil day produces them. `one()` returns
`None` for `Multiple`; `earliest()`, `latest()`, `map()` and iteration include
every occurrence. `LocalMoments` is `Clone` but not `Copy`, because `Multiple`
owns a `Vec`.

## Optional Chrono compatibility

Enable the feature explicitly:

```toml
[dependencies]
badi-date = { version = "0.3", features = ["chrono-compat"] }
jiff = "1"
chrono = { version = "0.4", features = ["serde"] }
chrono-tz = { version = "0.10", features = ["serde"] }
```

```rust
# #[cfg(feature = "chrono-compat")]
# {
use badi_date::{BadiMoment, Coordinates, Location, chrono_compat};
use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::{Asia::Tokyo, Tz};

let tokyo = Location::new(
    Coordinates::new(35.6895, 139.6917)?,
    chrono_compat::to_jiff_time_zone(Tokyo)?,
);
let moment = Utc.with_ymd_and_hms(2027, 3, 21, 0, 0, 0).unwrap();
let badi = BadiMoment::at_chrono(moment, &tokyo)?;
let back = DateTime::<Tz>::try_from(badi)?;
assert_eq!(back, moment.with_timezone(&Tokyo));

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

A leap second, `23:59:60`, becomes `23:59:59`, as in Jiff.

## Error sources and equality

`Error` now implements `std::error::Error` and `Clone`. It does not
implement `Eq` or `PartialEq`, as `CoordinatesError` did: its wrapped
`jiff::Error` values do not support equality. Match error variants and compare
their domain fields instead of comparing whole errors or their display text. A
`match` needs a `_` arm.

Expected Badí‘ outcomes keep their specific domain variants. Otherwise,
`Error::Jiff` retains an unclassified Jiff failure, and the timezone conversion variants retain both the zone name and their source.
`CalculationFailed` holds the message of a failed astronomical calculation,
whether from this crate or from `solar-positioning`. Use
`std::error::Error::source()` to inspect a wrapped source.

## Timezone and serialization behavior

Zones the crate loads by name come from Jiff's bundled IANA database, never
host zoneinfo files. A zone your program loads itself keeps the rules it was
loaded with. Update Jiff to receive timezone-rule updates.

`Location::TEHRAN` is defined with `jiff::tz::get!("Asia/Tehran")`.
