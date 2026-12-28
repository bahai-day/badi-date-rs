# badi-date CHANGELOG

## 0.3.0

What to change in your code: [`docs/migration-0.3.md`](docs/migration-0.3.md).

- BREAKING: Jiff replaces Chrono. Chrono and Chrono-Tz conversions are behind the new `chrono-compat` feature.
- BREAKING: `LocalBadiDate` is replaced by `Location` (coordinates and time zone) and `BadiMoment` (an exact moment at a location).
- BREAKING: `BadiDateLike` holds the methods of `BadiDateOps`, `HolyDayProviding` and `LocalBadiDateLike`; `FromDateTime` and `ToDateTime` are gone.
- BREAKING: `+`, `-`, `checked_add` and `checked_sub` with Jiff's units (`1.day()`, `1.month()`, `1.year()`) replace `add_days`, `add_months` and `DayChangeAction`.
- BREAKING: months are named, `BadiMonth::Qawl`, not numbered, `BadiMonth::Month(14)`.
- BREAKING: moves such as `next_feast` and `next_day` return a `Result` instead of panicking past the last supported year.
- BREAKING: a year is a `u16`, not a `u8`.
- BREAKING: `Coordinates` are checked, and rounded to 0.00001° (about 1 m).
- BREAKING: saving and reading with serde is behind the new `serde` feature.
- BREAKING: a `BadiDate` is saved by serde as text, `"183-14-05"`.
- BREAKING: `BadiDateError` renamed to `Error`; holds every error; old `CoordinatesError` gone and folded in.
- BREAKING: `standard_midnight` replaces `midnight`: 0:00 standard time, so 1:00 on the clock during daylight saving time, not 0:00.
- ADD: years to 1155 BE (2999 CE), from published astronomy. 0.2 stopped at 221 BE.
- ADD: `ClockRegion`: where the Bahá’ís keep clock times instead of sunset, by each country's rule. Outside them, clock times begin beyond 60° north and south, not 66°.
- ADD: `BadiDateTime`, a date with a clock time, and `LocalMoments`, for a clock time that happens once, twice or never on a date.
- ADD: sunrise and sunset, as observed and as the real Sun; `solar_noon` and `solar_midnight`, the Sun's everywhere.
- ADD: `standard_noon`: 12:00 standard time, so 13:00 on the clock during daylight saving time.
- ADD: `BahaiEvent`: the Feasts, Holy Days, Fast and Ayyám-i-Há in a month or between two dates.
- ADD: weekdays (`BadiWeekday`), and the Váḥid, Kull-i-S͟hay’ and year names (`BadiCycle`, `YearName`).
- ADD: approximate locations from a time zone, `Location::approximate_from_time_zone`.
- ADD: formatting and reading dates as text, in English and Arabic, behind the `unstable-format` feature.
- ADD: `badi_date::serde`, forms for sharing saved dates with Badí‘ libraries in JavaScript, Swift, Python, C#, Java and Ruby.
- ADD: `checked_add_gregorian` and `checked_sub_gregorian`, for Gregorian months and years.
- ADD: `BadiDate::naw_ruz(year)`, `BadiDate::ayyamiha(year, day)` and `BahaiHolyDay::badi_date(year)`.
- ADD: `BadiDate::constant` and `Coordinates::constant`, for fixed values in your code: an invalid one does not compile in a `const`.
- FIX: before 172 BE, the Declaration of the Báb is 7 ‘Aẓamat (23 May) and the Martyrdom of the Báb is 16 Raḥmat (9 July), as the West kept them; both were a day late.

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
