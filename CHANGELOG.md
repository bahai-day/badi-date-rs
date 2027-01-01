# badi-date CHANGELOG

## 0.3.0 (unpublished)

This is a major rewrite of badi-date, and code written for 0.2 will need changes. It replaces Chrono with Jiff, extends the calendar to 1155 BE, and adds dates with a time (`BadiMoment` and `BadiDateTime`), locations, sunrise and sunset, weekdays and events.

The public API will remain stable for the whole 0.3.x series: code written for 0.3.0 will work with every 0.3.x release. Only formatting, behind the `unstable-format` feature, can change.

See [`docs/migration-0.3.md`](docs/migration-0.3.md) for how to update your code.

### Breaking changes

Changes marked **RUNTIME** are changes in behavior that the compiler won't catch.

- [ceedf59][]: Require Rust 1.90 or newer.
- [515b0dd][]: Replace Chrono with Jiff. Chrono is deprecated and no longer maintained, and its maintainers recommend moving to Jiff.
- [515b0dd][]: Move conversions to and from Chrono and Chrono-Tz behind the new `chrono-compat` feature.
- [60f8d7b][]: Replace `LocalBadiDate` with `Location` (coordinates and time zone) and `BadiMoment` (an exact date and time at a location). `LocalBadiDate` held only a date: `from_datetime` dropped the time.
- [ef6247b][]: Require coordinates in `Location::new`. In 0.2 they were optional, and without them the day began at 18:00 instead of sunset. If you only know the time zone, use `Location::approximate_from_time_zone`.
- [834794e][]: Merge `BadiDateOps` and `HolyDayProviding` into `BadiDateLike`.
- [60f8d7b][]: Remove `LocalBadiDateLike`, `FromDateTime` and `ToDateTime`. The time zone and coordinates are now on `Location`.
- [515b0dd][]: Rename `with_ymd` to `with_year_month_day`, and `with_year_and_doy` to `with_day_of_year`.
- [f241737][]: Replace `add_days`, `add_months` and `DayChangeAction` with `+`, `-`, `checked_add` and `checked_sub`. As in Jiff, they take units: `1.day()`, `1.month()`, `1.year()`.
- [df3108b][]: Remove the argument of `next_month` and `previous_month`. Adding months now always skips Ayyám-i-Há, which is not one of the nineteen months.
- [bab0006][]: Replace numbered months with named ones: `BadiMonth::Month(14)` is now `BadiMonth::Qawl`. To get a month from its number, use `BadiMonth::try_from(14)`.
- [29736cc][]: Remove `BadiMonth::first` and `BadiMonth::last`. Use `BadiMonth::Baha` and `BadiMonth::Ala` instead.
- [bab0006][]: Remove `BadiMonth::validate`. A `BadiMonth` is now always valid.
- [8beb3a4][]: Return names as `&'static str` instead of `String`, so that they are not copied.
- [8beb3a4][]: Choose the language of a name with a tag, `langid!("en")`, instead of text, `"en"`.
- [505e3e9][]: Return the month's own name from `name` in English, such as `Qawl`. In 0.2 it returned the meaning, `Speech`, which `meaning` now returns.
- [3b4cacb][]: Remove `english` and `arabic`. Use `name` or `meaning` with a language instead.
- [29736cc][]: Remove `additional_meanings` and `description`, with no replacement.
- **RUNTIME** [242797f][]: Write month names with ‘ and ’ instead of ʻ and ʼ, as in Shoghi Effendi's transliteration.
- **RUNTIME** [f106388][]: Write Asmá’ and Ayyám-i-Há in Arabic with their hamza: `أسماء` and `أيام الهاء`. In 0.2 they were `اسماء` and `ايام الهاء`.
- **RUNTIME** [8beb3a4][]: Name the days of Riḍván as bahai.org does: `First Day of Riḍván`, `Ninth Day of Riḍván` and `Twelfth Day of Riḍván`. In 0.2 they were `1st day of Riḍván`, `9th day of Riḍván` and `12th day of Riḍván`.
- [59cdec0][]: Return a `Result` from methods that move to another date, such as `next_feast` and `next_day`. In 0.2, moving outside the supported years panicked.
- [3433dd0][]: Return a `Result` from `BadiMonth::number_of_days` and `BahaiHolyDay::day_of_year`, with an error for a year that is not supported.
- [a27936a][]: Return `Option<Commemoration>` from `holy_day()` instead of `Option<BahaiHolyDay>`. To get the Holy Day, call `holy_day()` on the `Commemoration`.
- [2f7cf80][]: Change years from `u8` to `u16`, to fit years up to 1155 BE.
- [ce3607a][]: Replace the fields of `Coordinates` with the methods `latitude()` and `longitude()`, so that they can't be set to invalid values.
- **RUNTIME** [59cdec0][]: Return an error for invalid `Coordinates`. 0.2 accepted any numbers.
- **RUNTIME** [6870bf7][]: Round `Coordinates` to 0.00001° (about 1 m), so that equal coordinates always have the same sunset.
- **RUNTIME** [22c553d][]: Print the latitude of `Coordinates` first. 0.2 printed the longitude first.
- **RUNTIME** [49ad2a7][]: Calculate sunset with the `solar-positioning` crate instead of `sunrise`, to agree with the US Naval Observatory. Sunset can be a few minutes earlier or later than in 0.2.
- **RUNTIME** [aa09846][]: Begin the day at 18:00 beyond 60° north or south, instead of beyond 66°. The National Spiritual Assembly of Canada set 60° for Canada; 66° had no source.
- **RUNTIME** [aa09846][], [aade1b0][], [468932f][]: Begin the day at a fixed time, such as 18:00, instead of sunset in Alaska, Finland, Iceland, Norway and northern Canada, as the Bahá’í communities there do. Shetland keeps sunset, although it is beyond 60° north. The new `ClockRegion` lists these regions, with the rule for each.
- [442f521][]: Move serde support behind the new `serde` feature. In 0.2 it was always on.
- **RUNTIME** [075866b][]: Serialize a `BadiDate` as text, `"183-14-05"`, as Jiff does with its dates. 0.3.0 can't read dates saved by 0.2.
- **RUNTIME** [bab0006][]: Serialize a `BadiMonth` as its name, `"Qawl"`, instead of `{"Month":14}`.
- [9dc1a9b][]: Rename `BadiDateError` to `Error`.
- [3fe4bcb][]: Merge `CoordinatesError` into `Error`, which is now the crate's only error type.
- [189ee50][]: Make `Error` non-exhaustive, so that new errors can be added without breaking your code. A `match` on it now needs a `_` arm.
- [3fe4bcb][]: Give `Error::DayInvalid` named fields.
- [971589f][]: Store the month's number in `Error::MonthInvalid` instead of a `BadiMonth`.
- [971589f][]: Remove `message()` from the errors. Use `to_string()` instead.
- [776e93f][]: Replace `midnight` with `standard_midnight`, which is 0:00 standard time. During daylight saving time, that is 1:00 on the clock, not 0:00. The new name tells it apart from `solar_midnight`.
- [a41ef5e][]: Add `LocalMoments::Multiple(Vec<T>)` for three or more occurrences in chronological order. A repeated civil day can produce three, and every valid candidate is now preserved. `LocalMoments` is still `Clone`, but is no longer `Copy`.

### Enhancements

- [3433dd0][]: Extend the calendar to 1155 BE (2999 CE), calculated from published astronomy. 0.2 stopped at 221 BE.
- [468932f][]: Add `Location::clock_region`, which returns the `ClockRegion` a location is in, if any.
- [4ad4efb][]: Add `ClockRegion::polygons` and `ClockRegion::bounds`, for drawing the regions on a map.
- [8e3ec50][], [515b0dd][]: Add conversions between `BadiDate` and Jiff's `Date`. The `Date` is the Gregorian day the Badí‘ date ends on.
- [df3108b][]: Support parsing a `BadiDate` from text: `"183-14-05".parse()`.
- [cf584d5][]: Add `BadiDateTime`, a date with a clock time.
- [515b0dd][]: Add `LocalMoments`, the result of looking up a clock time on a date at a location.
- [4939020][]: Add `sunrise` and `sunset`, the times used for observance at a location: the real sunrise and sunset, or a fixed time, such as 18:00, where the community uses one.
- [091b437][]: Add `noon`, the noon used for observance at a location: solar noon where sunrise goes by the Sun, and 12:00 standard time where it goes by the clock.
- [1e199ed][]: Add `real_sunrise` and `real_sunset`, which always follow the Sun.
- [776e93f][]: Add `solar_noon` and `solar_midnight`, which follow the Sun everywhere.
- [776e93f][]: Add `standard_noon`, which is 12:00 standard time. During daylight saving time, that is 13:00 on the clock.
- [dced55e][]: Add `BadiMoment::after_sunset`, which returns the time since the day began.
- [22b0b27][]: Add `BadiMoment::day_duration`, which returns the length of the day.
- [ae93178][]: Add `BahaiEvent`, for listing the Feasts, Holy Days, Fast and Ayyám-i-Há in a month or between two dates.
- [3fcdc57][]: Add `events`, which returns the events on a date.
- [3fcdc57][]: Add `next_day_with_events` and `previous_day_with_events`, which find the closest days with events.
- [a27936a][]: Add `Commemoration` and `CommemorationRule`, which give the time a Holy Day is commemorated: any time during the day, a set hour in standard time, or a set time after sunset. `BahaiHolyDay::commemoration` returns the rule. `Location::holy_day` also returns the exact time in a Badí‘ year at a location, if the rule sets one.
- [5d0f37c][]: Add `BadiWeekday`, for the weekdays.
- [fb2eaf9][]: Add `BadiCycle` and `YearName`, for the Váḥid, the Kull-i-S͟hay’ and the names of the years.
- [8d53a01][]: Add `Location::approximate_from_time_zone`, which returns an approximate location for a time zone: its main city.
- [ef6247b][], [22c553d][]: Add `Location::TEHRAN` and `Coordinates::TEHRAN`, the point of reference for Naw-Rúz and the Twin Holy Birthdays.
- [b5b112d][], [f6372bb][]: Support formatting and parsing dates with a format string, in English and Arabic, behind the `unstable-format` feature. For example, `%-d %B %Y` gives `5 Qawl 183`.
- [075866b][]: Add `badi_date::serde`, with formats for sharing saved dates with Badí‘ libraries in JavaScript, Swift, Python, C#, Java and Ruby.
- [5d26f7b][], [7bd5a5d][]: Serialize a `BadiMoment` with its Badí‘ date, its Gregorian date, clock time and time zone as Jiff writes them, and its location: `{"badi_date":"184-14-01","zoned_date_time":"2027-11-22T19:00:00-05:00[America/Lima]","location":{"latitude":-12.0464,"longitude":-77.0428,"time_zone":"America/Lima"}}`. When it is read, `zoned_date_time` and `location` decide the date. A `Location` has `latitude`, `longitude` and `time_zone`. `approximate` is written only when it is true.
- [f241737][]: Add `checked_add_gregorian` and `checked_sub_gregorian`, for adding and subtracting Gregorian months and years.
- [ddcf97f][]: Add `BadiDate::naw_ruz(year)` and `BadiDate::ayyamiha(year, day)`, which return Naw-Rúz or a day of Ayyám-i-Há in a Badí‘ year.
- [ddcf97f][], [963d961][]: Add `BahaiHolyDay::badi_date(year)` and `BahaiHolyDay::gregorian_date(year)`, which return the Badí‘ or Gregorian date of a Holy Day in a Badí‘ year.
- [515b0dd][]: Add `BadiDate::from_day_of_year`, which creates a date from a year and a day of that year.
- [f241737][]: Add `first_of_month` and `last_of_month`, which move to the first or last day of the month.
- [5416806][], [c5a3d69][]: Add `BadiDateLike::series(period)` to `BadiDate`, `BadiDateTime` and `BadiMoment`, with the public iterator types `BadiDateSeries` and `BadiMomentSeries`. Positive and negative periods iterate in either direction; a zero period repeats the start. `BadiMoment` skips duplicate instants across skipped civil dates. `BadiDate::iter_days()` is the forward-only convenience `date.series(1.day())`.
- [3433dd0][]: Add `is_confirmed`, which returns `true` for years 1–221 BE: years 1–171 use the historical fixed Gregorian dates observed in the West, and years 172–221 match the Bahá’í World Centre table. Later years use the same astronomical rules and are unconfirmed.
- [be71b40][]: Add `is_work_suspended`, which tells whether work is suspended on a date.
- [80e3030][], [8713e3c][]: Add `BadiDate::constant` and `Coordinates::constant`, for fixed values in your code. In a `const`, an invalid value does not compile.
- [bab0006][], [cd08f47][]: Add `ALL` to `BadiMonth`, `BadiWeekday`, `YearName` and `BahaiHolyDay`, with every value in order.
- [3fcdc57][], [29736cc][]: Implement `Copy` and `Hash` for `BadiDate`.
- [59cdec0][], [971589f][]: Implement `std::error::Error` and `Clone` for `Error`.
- [3fcdc57][]: Add `badi_date::prelude`, for importing the main types and traits in one line.
- [442f521][], [46fb536][], [4ad4efb][]: Add the examples `badi_calendar`, `gregorian_calendar`, `clock_time_on_date`, `date_never_happens` and `clock_regions_geojson`.

### Performance

- [6d8296a][]: Make adding many days or months as fast as adding a few. 0.2 counted them one at a time.

### Bug fixes

- [49ad2a7][]: Fix dates in Samoa, Tonga, Tokelau, Wallis and Futuna, the Chatham Islands, Kanton and Kiritimati. Every date started and ended two days late, and `from_datetime` returned an error on Naw-Rúz.
- [59cdec0][]: Fix panics in `start`, `end` and `midnight` on days when the clock changes at midnight, as in Cairo, Beirut, Havana, Santiago, Asunción and Ṭihrán, and on days the clock skipped, such as 21 August 1993 in Kwajalein.
- [59cdec0][]: Fix a panic in `from_datetime` for dates in Ṭihrán from 1 January until Naw-Rúz, in each year from 2016 to 2023.
- [59cdec0][]: Return the error `DayOfYearInvalid` for day 0 of a year. In 0.2, day 0 panicked in debug builds.

### Dependencies

- [515b0dd][]: Add `jiff`, and make `chrono` and `chrono-tz` optional.
- [49ad2a7][]: Replace `sunrise` with `solar-positioning`.
- [8beb3a4][]: Replace `rust-i18n` with `icu_locale_core`.
- [59cdec0][]: Add `wherror`, and remove `lazy_static` and `now`.
- [442f521][]: Make `serde` optional.

[075866b]: https://github.com/bahai-day/badi-date-rs/commit/075866b
[091b437]: https://github.com/bahai-day/badi-date-rs/commit/091b437
[189ee50]: https://github.com/bahai-day/badi-date-rs/commit/189ee50
[1e199ed]: https://github.com/bahai-day/badi-date-rs/commit/1e199ed
[22b0b27]: https://github.com/bahai-day/badi-date-rs/commit/22b0b27
[22c553d]: https://github.com/bahai-day/badi-date-rs/commit/22c553d
[242797f]: https://github.com/bahai-day/badi-date-rs/commit/242797f
[29736cc]: https://github.com/bahai-day/badi-date-rs/commit/29736cc
[2f7cf80]: https://github.com/bahai-day/badi-date-rs/commit/2f7cf80
[3433dd0]: https://github.com/bahai-day/badi-date-rs/commit/3433dd0
[3b4cacb]: https://github.com/bahai-day/badi-date-rs/commit/3b4cacb
[3fcdc57]: https://github.com/bahai-day/badi-date-rs/commit/3fcdc57
[3fe4bcb]: https://github.com/bahai-day/badi-date-rs/commit/3fe4bcb
[442f521]: https://github.com/bahai-day/badi-date-rs/commit/442f521
[468932f]: https://github.com/bahai-day/badi-date-rs/commit/468932f
[46fb536]: https://github.com/bahai-day/badi-date-rs/commit/46fb536
[4939020]: https://github.com/bahai-day/badi-date-rs/commit/4939020
[49ad2a7]: https://github.com/bahai-day/badi-date-rs/commit/49ad2a7
[4ad4efb]: https://github.com/bahai-day/badi-date-rs/commit/4ad4efb
[505e3e9]: https://github.com/bahai-day/badi-date-rs/commit/505e3e9
[515b0dd]: https://github.com/bahai-day/badi-date-rs/commit/515b0dd
[5416806]: https://github.com/bahai-day/badi-date-rs/commit/5416806
[59cdec0]: https://github.com/bahai-day/badi-date-rs/commit/59cdec0
[5d0f37c]: https://github.com/bahai-day/badi-date-rs/commit/5d0f37c
[5d26f7b]: https://github.com/bahai-day/badi-date-rs/commit/5d26f7b
[60f8d7b]: https://github.com/bahai-day/badi-date-rs/commit/60f8d7b
[6870bf7]: https://github.com/bahai-day/badi-date-rs/commit/6870bf7
[6d8296a]: https://github.com/bahai-day/badi-date-rs/commit/6d8296a
[776e93f]: https://github.com/bahai-day/badi-date-rs/commit/776e93f
[7bd5a5d]: https://github.com/bahai-day/badi-date-rs/commit/7bd5a5d
[80e3030]: https://github.com/bahai-day/badi-date-rs/commit/80e3030
[834794e]: https://github.com/bahai-day/badi-date-rs/commit/834794e
[8713e3c]: https://github.com/bahai-day/badi-date-rs/commit/8713e3c
[8beb3a4]: https://github.com/bahai-day/badi-date-rs/commit/8beb3a4
[8d53a01]: https://github.com/bahai-day/badi-date-rs/commit/8d53a01
[8e3ec50]: https://github.com/bahai-day/badi-date-rs/commit/8e3ec50
[963d961]: https://github.com/bahai-day/badi-date-rs/commit/963d961
[971589f]: https://github.com/bahai-day/badi-date-rs/commit/971589f
[9dc1a9b]: https://github.com/bahai-day/badi-date-rs/commit/9dc1a9b
[a27936a]: https://github.com/bahai-day/badi-date-rs/commit/a27936a
[a41ef5e]: https://github.com/bahai-day/badi-date-rs/commit/a41ef5e
[aa09846]: https://github.com/bahai-day/badi-date-rs/commit/aa09846
[aade1b0]: https://github.com/bahai-day/badi-date-rs/commit/aade1b0
[ae93178]: https://github.com/bahai-day/badi-date-rs/commit/ae93178
[b5b112d]: https://github.com/bahai-day/badi-date-rs/commit/b5b112d
[bab0006]: https://github.com/bahai-day/badi-date-rs/commit/bab0006
[be71b40]: https://github.com/bahai-day/badi-date-rs/commit/be71b40
[c5a3d69]: https://github.com/bahai-day/badi-date-rs/commit/c5a3d69
[cd08f47]: https://github.com/bahai-day/badi-date-rs/commit/cd08f47
[ce3607a]: https://github.com/bahai-day/badi-date-rs/commit/ce3607a
[ceedf59]: https://github.com/bahai-day/badi-date-rs/commit/ceedf59
[cf584d5]: https://github.com/bahai-day/badi-date-rs/commit/cf584d5
[dced55e]: https://github.com/bahai-day/badi-date-rs/commit/dced55e
[ddcf97f]: https://github.com/bahai-day/badi-date-rs/commit/ddcf97f
[df3108b]: https://github.com/bahai-day/badi-date-rs/commit/df3108b
[ef6247b]: https://github.com/bahai-day/badi-date-rs/commit/ef6247b
[f106388]: https://github.com/bahai-day/badi-date-rs/commit/f106388
[f241737]: https://github.com/bahai-day/badi-date-rs/commit/f241737
[f6372bb]: https://github.com/bahai-day/badi-date-rs/commit/f6372bb
[fb2eaf9]: https://github.com/bahai-day/badi-date-rs/commit/fb2eaf9

## 0.2.8

- FIX: before 172 BE (2015), the Declaration of the Báb is 7 ‘Aẓamat (23 May) and the Martyrdom of the Báb is 16 Raḥmat (9 July), as the West kept them; both were a day late
- FIX: a `BadiDate` or `LocalBadiDate` read from JSON is the date that was saved. Its day of the year was 0, so it was not equal to the saved date, had no Holy Day, and a `LocalBadiDate` began on the wrong day. A date that doesn't exist is now an error
- CHORE: remove the unused dependencies `once_cell` and `time`; make `serde_json` a dev-dependency, as only the tests use it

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
