# badi-date CHANGELOG

## 0.3.0 (unreleased)

0.3.0 is a major rewrite of badi-date, and code written for 0.2 needs changes. It replaces Chrono with Jiff, extends the calendar to 1155 BE, and adds dates with a time (`BadiMoment` and `BadiDateTime`), locations, sunrise and sunset, weekdays and events.

The public API will remain stable for the whole 0.3.x series: code written for 0.3.0 will work with every 0.3.x release. Only formatting, behind the `unstable-format` feature, can change.

What to change in your code: [`docs/migration-0.3.md`](docs/migration-0.3.md).

### Breaking changes

The compiler won't catch the changes marked **RUNTIME**.

- Rust 1.90 or newer is required.
- Jiff replaces Chrono. Chrono and Chrono-Tz conversions are behind the new `chrono-compat` feature.
- `LocalBadiDate` is replaced by `Location` (coordinates and time zone) and `BadiMoment` (an exact date and time at a location). `LocalBadiDate` held only a date: `from_datetime` dropped the time.
- Coordinates are required. Without them, 0.2 began the day at 18:00.
- `BadiDateLike` holds the methods of `BadiDateOps` and `HolyDayProviding`. `LocalBadiDateLike`, `FromDateTime` and `ToDateTime` are gone; the time zone and coordinates are on `Location`.
- `with_year_month_day` replaces `with_ymd`, and `with_day_of_year` replaces `with_year_and_doy`.
- `+`, `-`, `checked_add` and `checked_sub` with Jiff's units (`1.day()`, `1.month()`, `1.year()`) replace `add_days`, `add_months` and `DayChangeAction`.
- `next_month` and `previous_month` take no argument: adding months always passes over Ayyám-i-Há.
- Months are named, `BadiMonth::Qawl`, not numbered, `BadiMonth::Month(14)`. `BadiMonth::first`, `last` and `validate` are gone.
- Names are `&'static str`, and their language is a tag, `langid!("en")`, not text. In English, a month's `name` is `Qawl` and its `meaning` is `Speech`. `english`, `arabic`, `additional_meanings` and `description` are gone.
- **RUNTIME** Month names are written with ‘ and ’, not ʻ and ʼ. The days of Riḍván are `First Day of Riḍván`, `Ninth Day of Riḍván` and `Twelfth Day of Riḍván`, not `1st day of Riḍván` and so on.
- Moves such as `next_feast` and `next_day` return a `Result`, as do `number_of_days` and `BahaiHolyDay::day_of_year`. In 0.2, a move outside the supported years panicked.
- A year is a `u16`, not a `u8`.
- `latitude()` and `longitude()` replace the fields of `Coordinates`.
- **RUNTIME** `Coordinates` are checked, and rounded to 0.00001° (about 1 m); 0.2 accepted any numbers. They print latitude first.
- **RUNTIME** Sunset is calculated with `solar-positioning`, not `sunrise`. It can be a few minutes earlier or later than in 0.2.
- **RUNTIME** Beyond 60° north and south, the day begins at 18:00. In 0.2, that was beyond 66°.
- **RUNTIME** `ClockRegion` lists the regions with a rule of their own: clock times in Alaska, Finland, Iceland, Norway and northern Canada, and sunset in Shetland.
- Saving and reading with serde is behind the new `serde` feature.
- **RUNTIME** A `BadiDate` is saved by serde as text, `"183-14-05"`, and a `BadiMonth` as `"Qawl"`. Dates saved by 0.2 are not read.
- `BadiDateError` renamed to `Error`; holds every error; old `CoordinatesError` gone and folded in. `DayInvalid` has named fields, `MonthInvalid` holds the month's number, and `to_string()` replaces `message()`. A `match` needs a `_` arm.
- `standard_midnight` replaces `midnight`: 0:00 standard time, so 1:00 on the clock during daylight saving time, not 0:00.

### Enhancements

- Years to 1155 BE (2999 CE), from published astronomy. 0.2 stopped at 221 BE.
- `Location::clock_region`, the region a location is in, and `ClockRegion::polygons` and `bounds`, to draw the regions on a map.
- Converting a `BadiDate` to and from Jiff's `Date`, the Gregorian day it ends on.
- Reading a `BadiDate` from text, `"183-14-05".parse()`.
- `BadiDateTime`, a date with a clock time, and `LocalMoments`, for a clock time that happens once, twice or never on a date.
- Sunrise and sunset, as observed and as the real Sun; `solar_noon` and `solar_midnight`, the Sun's everywhere.
- `standard_noon`: 12:00 standard time, so 13:00 on the clock during daylight saving time.
- `BadiMoment::after_sunset`, the time since the day began, and `day_duration`, how long the day lasts.
- `BahaiEvent`: the Feasts, Holy Days, Fast and Ayyám-i-Há in a month or between two dates.
- `events`, the events on a date, and `next_day_with_events` and `previous_day_with_events`.
- Weekdays (`BadiWeekday`), and the Váḥid, Kull-i-S͟hay’ and year names (`BadiCycle`, `YearName`).
- Approximate locations from a time zone, `Location::approximate_from_time_zone`.
- `Location::TEHRAN` and `Coordinates::TEHRAN`, the point of reference for Naw-Rúz and the Twin Holy Birthdays.
- Formatting and reading dates as text in other forms, in English and Arabic, behind the `unstable-format` feature.
- `badi_date::serde`, forms for sharing saved dates with Badí‘ libraries in JavaScript, Swift, Python, C#, Java and Ruby.
- `checked_add_gregorian` and `checked_sub_gregorian`, for Gregorian months and years.
- `BadiDate::naw_ruz(year)`, `BadiDate::ayyamiha(year, day)`, `BahaiHolyDay::badi_date(year)` and `BahaiHolyDay::gregorian_date(year)`.
- `BadiDate::from_day_of_year`, `first_of_month` and `last_of_month`, and `iter_days`, to walk through the days forward or backward.
- `is_confirmed`, whether the year's dates are confirmed (to 221 BE), and `is_work_suspended`, whether work is suspended on a date.
- `BadiDate::constant` and `Coordinates::constant`, for fixed values in your code: an invalid one does not compile in a `const`.
- `ALL` on `BadiMonth`, `BadiWeekday`, `YearName` and `BahaiHolyDay`: every value, in order.
- `BadiDate` is `Copy` and `Hash`.
- `Error` implements `std::error::Error` and `Clone`.
- `badi_date::prelude`, to import the main types and traits in one line.
- Adding days or months is as fast for a long jump as for a short one. 0.2 counted them one at a time.
- Examples `badi_calendar`, `clock_time_on_date`, `date_never_happens` and `clock_regions_geojson`.

### Bug fixes

- In Samoa, Tonga, Tokelau, Wallis and Futuna, the Chatham Islands, Kanton and Kiritimati, every date started and ended two days late, and `from_datetime` gave an error on Naw-Rúz.
- `start`, `end` and `midnight` panicked on a day when the clock changes at midnight, as in Cairo, Beirut, Havana, Santiago, Asunción and Ṭihrán, and on a day the clock skipped, such as 21 August 1993 in Kwajalein.
- In Ṭihrán, `from_datetime` panicked from 1 January until Naw-Rúz in 2016 to 2023.
- Day 0 of a year is the error `DayOfYearInvalid`. In 0.2 it panicked in debug builds.

### Dependencies

- `jiff`, `solar-positioning`, `icu_locale_core` and `wherror` replace `sunrise`, `rust-i18n`, `lazy_static`, `once_cell`, `now`, `time` and `serde_json`; `chrono`, `chrono-tz` and `serde` are optional.

## 0.2.8

- FIX: before 172 BE (2015), the Declaration of the Báb is 7 ‘Aẓamat (23 May) and the Martyrdom of the Báb is 16 Raḥmat (9 July), as the West kept them; both were a day late
- FIX: a `BadiDate` or `LocalBadiDate` read from JSON is the date that was saved. Its day of the year was 0, so it was not equal to the saved date, had no Holy Day, and a `LocalBadiDate` began on the wrong day. A date that doesn't exist is now an error

## 0.2.7

- FIX: Birth of the Báb / Birth of Bahá’u’lláh in 190 BE (2033) are 10, 11 ‘Ilm (24, 25 Oct 2033), not 10, 11 Qudrat
- ADD: test checking Naw-Rúz, the Twin Holy Birthdays and Ayyám-i-Há for 172–221 BE against the official dates (see `docs/README.md` for sources)
- FIX: sunset no longer panics when there is none; the day starts at the 18:00 fallback instead
- CHORE: bump `sunrise` 1 → 3 (use `SolarEvent`), `rust-i18n` 3 → 4
- DOCS: disclaimer (not an official library of the Bahá’í Faith); repository moved to `bahai-day` org
- DOCS: example moved to `examples/basic.rs` (now included in the package); README asks for `chrono-tz@0.10`

## 0.2.6

- FIX: fix some dropped value errors
- FIX: remove `println!`s
- FIX: `BadiDateOps::previous_feast()` no longer returns 1 Ayyám-i-Há if `self` during Ayyám-i-Há
- ADD: `BadiDateLike::is_feast()`
- ADD: `BadiDateOps::previous_or_current_feast()` and tests/more tests for `previous_feast()`
- CHORE: bump chrono-tz
- CHORE: add sensible `#[derive(...`s to enums

## 0.2.5

- FIX: corrected the incorrect calculations around/during Ayyám-i-Há
- ADD: impl std::fmt::Display and serde::Serialize/Deserialize

## 0.2.4

- minor clippy linter fixes for Rust best practices

## 0.2.3

- update CHANGELOG

## 0.2.2

- holy day names
- fix README example

## 0.2.1

- Add holy day support:
  - `BahaiHolyDay` enum
  - `HolyDayProviding` trait
    - next, previous, current holy day info for `BadiDateLike`

## 0.2.0

### Breaking changes

- BadiDate renamed to LocalBadiDate; BadiDate is now without timezone/coordinates
- parameters order: LocalBadiDate::new(year, month, day, timezone, coordinates) to be consistent with other date/time libraries (ymd)
- parameter types (day: u16, year: u8) - to help avoid mixing up order of variables
- LocalBadiDate timezone no longer optional
- rename `LocalBadiDate::from_local` to `LocalBadiDate::from_datetime`
- BadiDate is now "generic" without timezone/coordinates

### Minor changes

- rename `ToGregorian` and `FromLocal` traits to `ToDateTime` and `FromDateTime`
- fix documentation so it shows up in docs.rs

## 0.1.0

### Initial release

- `BadiDate` and `BadiMonth` types
- Creation of `BadiDate`s via `BadiDate::new`
- Conversion from local Gregorian to `BadiDate` via `BadiDate::from_local`
- Conversion from `BadiDate` to local Gregorian via `BadiDate::start()`, `::midnight()`, and `::end()`
