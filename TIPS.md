# Tips

- **How Naw-Rúz and the Twin Holy Birthdays are set:** the Universal House of
  Justice letter of 10 July 2014, quoted with its link in `docs/README.md`
  ("Primary sources").
- **Per-year dates:** `src/badi_year.rs` (`naw_ruz`, `ayyamiha_days`,
  `birth_of_bab`, cached per year) on top of `src/astronomy.rs`.
  `tests/official_dates.rs` checks them against `docs/bahai-org-dates-172-221.tsv`.
- **Astronomy speed:** one Sun–Moon elongation costs about 0.4 ms; each
  VSOP2013 or ELP/MPP02 series run is about 0.1 ms. `Vsop2013Earth` runs the
  Moon series inside it (Earth = barycentre − Moon share,
  `celestial-ephemeris-0.5.0/src/earth.rs`). Unoptimized, it is far slower, so
  `Cargo.toml` builds the math crates at `opt-level = 3` in dev and test; apps
  using the crate need the same lines.
- **Sunset:** `get_sunset` in `src/badi_date/util.rs`. `solar-positioning` 0.8
  works in UT Julian days: `SolarEvents::next_set_from_julian(start, end, ..)`
  searches `(start, end]` and returns `Result<Option<f64>>`; ΔT is an argument,
  from `delta_t::estimate(decimal_year)`, which errors after the year 3000.
  Its default features pull in `jiff`; the crate uses `default-features = false`.
- **USNO sunsets to check against:**
  `https://aa.usno.navy.mil/api/rstt/oneday?date=YYYY-MM-DD&coords=LAT,LON&tz=-7&dst=true`
  (JSON, rounded to the minute). The Rambla browser can't run scripts on it; use `curl`.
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
