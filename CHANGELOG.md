# badi-date CHANGELOG

## 0.3.0

- BREAKING: use Jiff 1.1.1 internally and in the default public API; Chrono and Chrono-Tz are optional behind the new `chrono-compat` feature. See [`docs/migration-0.3.md`](docs/migration-0.3.md).
- BREAKING: rename the domain types to `BadiDate`, `BadiDateTime` and `BadiMoment`, with corresponding iterator and format names.
- BREAKING: replace `chrono::MappedLocalTime` with `LocalMoments::{None, One, Two { earlier, later }}` and use `SignedDuration` with `checked_add` / `checked_sub`.
- BREAKING: `Location` and `BadiMoment` are `Clone`, not `Copy`. `Location` implements `Hash` manually to match its timezone-name equality; `BadiMoment` still compares, orders and hashes only by timestamp.
- BREAKING: rename date/month methods (`next`, `previous`, `from_day_of_year`, `with_day_of_year`, `with_year_month_day`, `Location::at`, `local`, and `zoned`).
- ADD: standard Jiff conversions and optional Chrono conversions, `at_chrono`, and the `chrono_compat` helpers for time, duration and zones.
- ADD: explicit `LeapSecondNotSupported` for Chrono leap seconds, including second-60 parsing.
- ADD: bundled-only IANA timezone behavior through Jiff; JSON shapes remain unchanged.
- DOCS: migration guide, design, sources and compatibility caveats, including Chrono-Tz's potentially stale rules.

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
