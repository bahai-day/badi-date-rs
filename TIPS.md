# Tips

- **How Naw-Rúz and the Twin Holy Birthdays are set:** the Universal House of
  Justice letter of 10 July 2014, quoted with its link in `docs/README.md`
  ("Primary sources").
- **Year table:** `YEAR_SPECIFICS` in `src/statics.rs`, one row per year 172–221 BE:
  `YearSpecifics::new(birth_of_bab_day_of_year, leapday, naw_ruz_on_march_21)`.
  `tests/official_dates.rs` checks it against `docs/bahai-org-dates-172-221.tsv`.
- **Sunset:** `get_sunset` in `src/badi_date/util.rs`. In `sunrise` 3.0,
  `Coordinates::new` and `SolarDay::new(..).event_time(SolarEvent::Sunset)` both
  return `Option`.
- **Date + clock time → moment, DST-safe:** `local_datetime` in `src/badi_date/util.rs`.
- **chrono local time:** `NaiveDateTime::and_local_timezone` and
  `TimeZone::from_local_datetime` return `MappedLocalTime`, an alias of `LocalResult`
  (`chrono-0.4.46/src/offset/mod.rs`): `Single(t)`, `Ambiguous(earliest, latest)`,
  `None`. `None` also covers errors (missing tz data, overflow), not only DST gaps.
  `.single()`, `.earliest()`, `.latest()` return `Option`.
- **chrono-tz `Tz`:** derives only `Clone, Copy, PartialEq, Eq, Hash`; no `Ord`.
  Sort by `tz.name()`. Generated at build time:
  `target/debug/build/chrono-tz-*/out/timezones.rs`.
- **Littleton sunsets:** `~/badi-date-scratch/sunset-window` prints them exactly as
  the crate computes them.
- **Apps using the crate:** bahai.day `crates/core/src/calendar.rs`;
  bahaiminder-rs `src/events/` and `src/consts.rs`; the bahai-date command-line
  tool by Mitch Effendi, `src/main.rs` (https://github.com/bahaidev/bahai-date-rust).
- **bahai.org paragraphs:** `https://www.bahai.org/r/<id>` opens the page at that
  paragraph; in the Rambla browser, `document.body.innerText` gives the text.
- **Semver check:** `cargo semver-checks` is installed.
