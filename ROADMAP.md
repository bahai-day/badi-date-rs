# Roadmap

What is left to build. How each piece works is in `docs/design.md`.

## 0.3.0

In order; each item needs the ones before it.

1. **Done.** Sunset from `solar-positioning` ("When a day begins" in
   `docs/design.md`), `Result` everywhere.
2. **Done.** Years as `u16` instead of `u8`, so they can pass 255 BE.
3. **Done.** Naw-Rúz and the Twin Holy Birthdays from astronomy ("Naw-Rúz and the
   Twin Holy Birthdays" in `docs/design.md`; working code in
   `tools/verify/src/`): tested against the World Centre table for
   172–221 BE; fixed dates before 172 BE; 222–1155 BE from the formulas,
   unconfirmed (`is_confirmed()`); `DateNotSupported` after 1155 BE, where the
   astronomy ends ("Supported range"), checked fast so large jumps fail at
   once. Ayyám-i-Há follows from the next Naw-Rúz. Ends by deleting
   `YEAR_SPECIFICS` and moving the 221 BE limit (`LAST_YEAR_SUPPORTED` in
   `src/statics.rs`, its error message and the doc comments that cite it) to
   1155 BE.
4. **Done.** The year table ("How the crate computes them" in `docs/design.md`):
   `tools/year-table/` generates it from the astronomy, with a README on
   how and from what; the library reads it as constant arrays and keeps
   only sunset. `src/astronomy.rs` and the Sun and Moon crates move to the
   tool. Tests: the table against the World Centre table, and every year
   against the astronomy (in the tool). The tool also compares Naw-Rúz with
   Noda Time's table ("How it was checked").
5. **Done.** Date arithmetic at chrono's speed: `add_days` through a day count from
   Naw-Rúz, `add_months` as a counter, no long-jump guards
   (`tests/date_arithmetic.rs`). `add_months` with `Keep` lowers the day
   only in the month landed in ("Arithmetic"); other results stay as today.
   New `add_years` (5 Ayyám-i-Há → 4 in a 4-day year).
6. **Done.** `NaiveBadiDate` to and from a Gregorian `NaiveDate` ("Conversions").
7. **Done.** `Location` ("Location and time zone"), `NaiveBadiDateTime` and
   `BadiDateTime`, the other conversions, the sweep tests, checked
   deserializing; remove `LocalBadiDate` and `LocalBadiDateLike`.
8. **Done.** Clock times in the far north and south ("Clock times in the
   far north and south" in `docs/design.md`): badiDate's regions and times;
   elsewhere beyond 60° north or south, 18:00 (`tests/clock_regions.rs`).
9. **Done.** `Location::approximate_from_time_zone`: fetch `zone.tab` and
   `zone1970.tab` from IANA, check them against real locations, embed them, and
   map other names (such as `US/Mountain`) to
   their zones.
10. **Done.** Events: `BTreeSet` instead of `HashSet`; remove leftover `println!` and
   template comments in tests (`src/events.rs`,
   `src/badi_date/from_datetime.rs`); finish the doc on the Twin Holy
    Birthdays' Gregorian anniversaries before 172 BE.
11. **Done.** One shared trait, `BadiDateLike` ("Types" in
    `docs/design.md`), on `NaiveBadiDate`, `NaiveBadiDateTime` and
    `BadiDateTime`: the parts, Feasts, Holy Days, events and moves, written
    once; `BadiDateOps`, `HolyDayProviding` and `BahaiEventsProviding`
    removed. `BadiDateTime` moves keep the clock time and location, or return
    `ClockTimeNotSingle` ("Arithmetic"). `NaiveBadiDate::midnight`, and
    `start()`, `end()` and `midnight()` on `BadiDateTime` ("Conversions").
12. **Done.** A United Kingdom region where the real sun is kept: Shetland
    beyond 60° ("Clock times beyond 60°, Shetland excepted" in
    `DECISIONS.md`), built by `tools/clock-regions` from Ordnance Survey's
    Boundary-Line with the territorial sea; Canada's sea widened to its
    territorial sea; `ClockRegion` public, with each region's sources
    ("Regions follow the civil boundary" in `DECISIONS.md`;
    `src/clock_regions/tests/borders.rs`).
13. **Done.** Real sunrise and sunset on `BadiMoment` everywhere,
    `real_sunrise()` and `real_sunset()`, each an `Option`; `sunrise()`
    stays the sunrise as kept there, as badiDate's; `Location`'s renamed
    `real_sunrise` and `real_sunset` ("Real sunrise and sunset everywhere"
    in `DECISIONS.md`; `src/badi_date_time/tests.rs`).
14. **Done.** No switch for clock times; "Known limitations" in the crate
    docs instead ("No switch for clock times" in `DECISIONS.md`).
15. **Done.** `tools/clock-regions` in Rust, with its sources, regions and
    rules in `clock-regions.toml`, tests on small shapes, and a `compare` command;
    about 2 seconds instead of 2 minutes. What differs from the Python
    version: "The earlier Python version" in its `README.md`.
16. README, example and CHANGELOG: the method, its sources, and
    "Independence" from `docs/design.md`; notes for apps moving from
    `LocalBadiDate` (bahai.day, bahaiminder-rs and the bahai-date
    command-line tool; paths in `TIPS.md`); include `docs/design.md` in the
    crate documentation.
17. Full test coverage (`just coverage`).
18. **Done.** Version 0.3.0 in `Cargo.toml`.
19. **Done.** Migrate the default API, implementation, tests, tools, examples and
   benchmarks from Chrono/Chrono-Tz to Jiff, with bundled-only timezone data,
   `LocalMoments`, `SignedDuration`, the final domain names and the opt-in
   `chrono-compat` feature and migration guide.
20. **Done.** `constant` and `now` as in Jiff, and the sunrise, sunset and solar
    noon methods of a `BadiMoment` without a `Result` ("Errors" in
    `docs/design.md`; `src/badi_moment/tests.rs`).

## Later

- **Done.** The day's sunrise, as badiDate gives it: the real sunrise, or a
  clock time where the day begins at one (`tests/sunrise.rs`).
- **Done.** `Location::with_ymd_and_hms`, as chrono's
  `TimeZone::with_ymd_and_hms`, with a Badí‘ year, month and day
  (`tests/naive_badi_date_time.rs`).
- **Done.** Faster sunset: the textbook sunset as a guess, then a narrow
  search around it. `BadiDateTime` keeps the sunsets that begin and end its
  date, so `start()`, `end()` and `sunrise()` reuse them.
- **Done.** Our own sunset search: straight lines through the Sun's exact
  heights from the textbook guess, to within 20 ms of the crossing; one
  sunset about 7 µs instead of 14. The full search stays as the fallback.
- **Done.** `BadiDateTime` moves keep the share of the day ("Arithmetic" in
  `docs/design.md`), so they always land on the new date;
  `ClockTimeNotSingle` is replaced by `DateNeverHappens`, for a date whose
  day the location's clock skipped (`tests/sweep_moves.rs`).
- **Done.** `BadiDateTime::after_sunset`: the time elapsed since the sunset
  that began its date ("Conversions" in `docs/design.md`).
- **Done.** Nothing before 1 BE: `Location::sunset` (then `get_sunset`) for an evening before
  20 March 1844, and `Location::sunrise` and `Location::solar_noon` for a day
  before 21 March 1844, are `DateNotSupported` ("Supported range" in
  `docs/design.md`; `tests/rollover.rs`).
- **Done.** Each evening's sunset is searched from one mean solar noon to
  the next instead of clock noon, so a clock far from the Sun's time
  (Dhaka on UTC) gives one sunset every evening, and a sunset is the same
  moment on any clock (`tests/sunset_near_clock_noon.rs`). Speed benchmark:
  `cargo bench` (`benches/sunset.rs`); about 1–2% slower.
- **Done.** Clock regions only where a national rule sets a clock time,
  from national boundary data instead of badiDate's polygons
  (`tools/clock-regions`): Finland, Norway south of 60.1° N, and Canada at
  and north of 60°, within 20 m along land borders, packed into 35 KB.
  Sweden and Alaska, with no rule found, follow the 60° fallback
  (`tests/clock_region_borders.rs`).
- **Done.** Every country's Bahá’í rule, or that none was found, with its
  sources, in one file (`[[rulings]]` in
  `tools/clock-regions/clock-regions.toml`, renamed from `regions.toml`);
  the tool writes each region's docs and the table of every country,
  shown on `ClockRegion` (`tools/clock-regions/tests/tool.rs`).
- **Done.** `BadiDateTime::day_duration`: how long its date lasts, sunset to
  sunset ("Conversions" in `docs/design.md`).
- **Done.** Naw-Rúz of a year as a Gregorian date, public (`naw_ruz`;
  `tests/gregorian.rs`).
- **Done.** Walking through days, like chrono's `NaiveDate::iter_days`,
  forward to the last supported day or backward to the first
  (`tests/iter_days.rs`).
- **Done.** The official events for a Badí‘ month, a Gregorian month or a
  date range (`tests/events_range.rs`).
- **Done.** Named months, like chrono's `Month`: `BadiMonth` as 20 named
  months (Bahá … Mulk, Ayyám-i-Há, ‘Alá’), numbered 1–19 with Ayyám-i-Há
  0; a month from a number, and the 20 in year order (`BadiMonth::ALL`),
  through Strum; saved by name. bahai.org numbers the months 1–19 and gives
  Ayyám-i-Há no number
  (<https://www.bahai.org/action/devotional-life/calendar>;
  `tests/badi_month.rs`).
- **Done.** Names by language (`tests/names.rs`): month and Holy Day names from fixed lists in the
  code, one per language, chosen by an ICU4X language tag
  (`icu_locale_core::LanguageIdentifier`, `langid!`); a month falls back to
  its transliteration, a Holy Day to English. Replaces `rust-i18n`. English
  names as on <https://www.bahai.org/action/devotional-life/calendar>.
- **Done.** `is_work_suspended` on `BadiDateLike`: whether work is
  suspended on the date (`tests/badi_date_like.rs`).
- **Done.** The Gregorian date of a Holy Day in a given year
  (`BahaiHolyDay::gregorian_date`; `tests/holy_day_dates.rs`).
- **Done.** Clean-up before 0.3.0: the `badi_date` umbrella module, `util.rs`
  and `statics.rs` dissolved into one module per type (`src/sun.rs` for the
  astronomy); `get_sunset` became `Location::day_end`, with `day_start`;
  the real `Location::real_sunset` and `Location::real_sunrise`, `Option`, whatever
  clock time the Bahá’ís keep there; one `Named` trait for month, weekday
  and year names; `NaiveBadiDate::from_yo`; `midnight()` on a date the
  clock skipped is `DateNeverHappens`; the tests live in each module
  (`src/*/tests.rs`), only `tests/one_import.rs` outside.
- **Done.** Solar noon: `solar_noon()` as the Bahá’ís there keep it and
  `real_solar_noon()`, when the Sun crosses the meridian, every day, from
  `solar-positioning` (design: "Clock times in the far north and south";
  tests `real_solar_noon`, `noon_by_each_rule` and `borders.rs`). The Fast
  runs from sunrise to sunset, which the crate already gives.
- **Done.** Every region's times (day start, sunrise, noon) and the
  fallback's are settings in `clock-regions.toml`, beside their rules,
  written by the tool into the crate's data and summaries; nothing about a
  region is in the crate's code. One `clip` box, in degrees. Norway is
  whole, Svalbard and Jan Mayen included, from one source, Kartverket's
  territorial area; the tool reads GML rings in pieces.
- **Done.** badiDate's times where no Bahá’í source gives one, cited:
  Iceland a region (noon 13:00; the area the Coast Guard's territorial-sea
  line closes), Alaska a region (standard time), Finland the real noon
  during ‘Alá (`borders.rs`, `noon_by_each_rule`). The tool keeps a
  download that is not a zip file, and reads boundary lines as the areas
  they close.
- **Done.** The regions' source of truth is `docs/clock-regions.toml`, so it
  ships with the crate; `just fix` covers the tool too.
- Holy Day commemoration times, in the events API.
- **Done.** `BadiCycle`: the Kull-i-S͟hay’, Váḥid and year in the Váḥid
  (`YearName`, the 19 named years), with `cycle()`, `kull_i_shay()`, `vahid()` and `year_in_vahid()` on
  `BadiDateLike`, and back to a year (design: "Weekday and Váḥid";
  `tests/badi_cycle.rs`).
- **Done.** `BadiWeekday`: Jalál (Saturday) … Istiqlál (Friday), numbered
  1–7, to and from chrono's `Weekday`, stored on the date and given by
  `weekday()` on `BadiDateLike` (design: "Weekday and Váḥid";
  `tests/badi_weekday.rs`).
- **Done.** Weekday names and the names of the 19 years of a Váḥid:
  transliteration, English and Arabic, and `name` by language as for
  months, from one shared helper (`tests/names.rs`).
- **Done.** Names in three forms, for formatting ("Formatting" in
  `docs/design.md`): `name` as the language writes it (the
  transliteration in English), `transliteration`, and `meaning` in the
  language (`tests/names.rs`).
- **Done.** Formatting dates and date-times as text, such as "5 Qawl 183",
  behind the `unstable-format` feature ("Formatting" in `docs/design.md`;
  codes in `docs/format.md`; `tests/format.rs`).
- **Done.** A format for each type: `DateFormat`, `NaiveDateTimeFormat`
  and `DateTimeFormat`, the last with chrono's time zone codes, formatted
  from the `BadiDateTime` itself (`tests/format.rs`).
- **Done.** Location pieces in a `BadiDateTime`'s format (coordinates,
  known or approximate): checked badiDate and badidatetime, which have no
  such codes; none added ("Formatting" in `docs/design.md`).
- **Done.** Reading dates and naive date-times from text, such as
  "5 Qawl 183", with the same formats ("Reading dates from text" in
  `docs/design.md`; `tests/read.rs`).
- **Done.** Names read as a search engine reads them: normalized (accents,
  marks, apostrophes, hyphens; Arabic letter forms as in Lucene) and with a
  few typing mistakes allowed, as Elasticsearch's fuzziness `AUTO`
  (`tests/read.rs`).
- **Done.** The formatting and reading errors only with `unstable-format`;
  `BadiDateError` marked as able to grow (doc tests on `BadiDateError`).
- More languages.
- Names a program supplies: `Names`, with `format_with_names` and
  `parse_from_str_with_names` ("Names a program supplies" in
  `docs/design.md`).
- Times of day counted from sunset, such as "two hours after sunset".
- **Done.** The regions' names from their data: the tool writes the
  `ClockRegion` enum, its docs and the region data as Rust,
  `src/clock_regions/generated.rs`, so adding a region needs no change to
  the crate's code; `Location::clock_region()` gives a location's region
  (`regions_are_read` in `src/clock_regions/tests.rs`).
- **Done.** Each region's shape, to draw on a map: `ClockRegion::polygons()`
  and `ClockRegion::bounds()`, as `Coordinates`, checked as the crate
  compiles so they cannot panic, and
  `examples/clock_regions_geojson.rs`, which writes every region as GeoJSON
  (`polygons_are_closed_rings`, `places_lie_in_their_polygons` and
  `bounds_are_the_regions_extent` in `src/clock_regions/tests.rs`).
- **Done.** Arithmetic as Jiff's: `+`, `-`, `checked_add` and `checked_sub` with
  Jiff's units in the Badí‘ calendar, `checked_add_gregorian` and
  `checked_sub_gregorian` in the Gregorian one ("Arithmetic" in
  `docs/design.md`; `tests/arithmetic.rs`).
- One home for each region's description: `docs/clock-regions.toml`, with
  `DECISIONS.md`, `docs/design.md` and the tool's `README.md` pointing to
  it instead of describing the regions again.

## To research

- A possible ICU4X/CLDR calendar implementation, only long after 0.3.0 is
  published and thoroughly tested. It is not part of the Jiff migration.
- The four groups of months in the Persian Bayán (Váḥid 5, chapter 3):
  3 months of glorification, 4 of praise, 6 of unification, 6 of
  magnification. Seen so far only in E. G. Browne's abridged translation (in
  Moojan Momen, ed., *Selections from the Writings of E. G. Browne*, 1987),
  quoted in [Velasco's review of Mihrshahi, "Symbolism in the Badí‘
  Calendar"](https://bahai-library.com/pdf/v/velasco_mihrshahi_badi_calendar.pdf),
  which also cites Nader Saiedi, *Gate of the Heart*, pp. 327–328. Find the
  primary text before deciding.
- Translations of the month names and other words into more languages:
  badiDate (<https://github.com/janrg/badiDate>) has many locales, its Swift
  port (<https://github.com/arminhaghi/BadiDateSwift>) has 12 languages, Glen
  Little's tools (<https://github.com/glittle>) have many.
