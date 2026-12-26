# Refactor plan: one design, not a patchwork

Status: every item is done and committed; "On hold" lists the one naming
choice still open. Kept as the record of what changed and why.

A review of the crate as a senior Rust engineer would do it before release.
Each item says **what** to change, **why**, and gives the implementing agent
enough direction to do it. Implementation details are left to the agent.
Items marked **Decision** need Tom's choice; the recommended option is first.

Rules for every item: test first; `just fix` once per piece; no new
dependencies; `README.md` is generated (`just readme`); mark `ROADMAP.md`
when a piece is done; cite sources where data is used. Keep the public
names Tom chose: `sunrise`/`solar_noon`/`day_end` as kept, `real_*` as the
Sun.

## What is already right and stays

- The year table and `badi_year.rs`: one table, generated, read in
  nanoseconds; fixed dates before 172 BE in code (worldwide, never varies).
- `BadiDateLike`: one trait, each type gives only `date()` and
  `with_date()`; everything else written once.
- `sun.rs`: the search, the textbook guess, the fallback to the full search.
- `BadiCycle`, `YearName`, `BadiWeekday`, `NaiveBadiDateTime`,
  `zone_locations.rs` (IANA files copied unchanged), the sweep tests,
  the tool's readers and geometry.
- `docs/clock-regions.toml` as the one source of truth for every regional
  exception, and the rule "a region's times, else the fallback beyond the
  latitude, else the Sun".

## Part 1. Foundations (small changes, wide effect)

### 1. Make the date types `Copy`, as chrono's are — done

**What.** Derive `Copy` on `NaiveBadiDate`, `NaiveBadiDateTime` and
`BadiDateTime`; then remove the `.clone()` calls (46 in `src/`), take dates
by value instead of `&NaiveBadiDate`, and pass `DateTime<Tz>` by value in
`Coordinates::*_between` and `Location::sunrise_during`.

**Why.** `NaiveBadiDate` is five small integers; `BadiDateTime` holds only
`Copy` fields (`DateTime<Tz>`, `Location`). chrono's `NaiveDate`,
`NaiveDateTime` and `DateTime<Tz>` are all `Copy`. The clones are noise
that makes a reader ask "why is this cloned?" when nothing is owned.

### 2. One error type — done

**Decision.** Fold `CoordinatesError::{LatitudeInvalid, LongitudeInvalid}`
into `BadiDateError` and delete `CoordinatesError`. Alternative: keep two
types (then say why in the design).

**Why.** Every other constructor returns `BadiDateError`; `docs/design.md`
already lists the coordinate errors in the same table. One type lets `?`
work everywhere and gives users one thing to match on.

**Also.** Give every multi-field variant named fields (`DayInvalid { month,
day, days_in_month }`), as `DayOfYearInvalid` has. Order the variants:
calendar, range, location, calculation, then the `unstable-format` ones.
Update the `compile_fail` doc test and the JSON table in `lib.rs`.

### 3. Public API trims and renames — done

**What**, one item per line:

- Remove `pub use badi_year::naw_ruz`. It duplicates
  `BahaiHolyDay::NawRuz.gregorian_date(year)`; a free function at the root
  is out of place. Keep it crate-private.
- `BadiMonth`: remove the 19 English `pub const` aliases (`SPLENDOUR` …
  `LOFTINESS`), `translit_english`, `additional_meanings` (Wikipedia, not
  an official source: "Names in other languages only from official
  sources" in `docs/design.md`), `first()` and `last()` (use `ALL`). Rename
  `next`/`previous` to `succ`/`pred` as chrono's `Month` has. Make
  `description` private (only the error message uses it).
- `BahaiHolyDay`: `ALL` through strum's `VariantArray` like the other
  enums; `work_suspended` as a `matches!`; `map_holy_days` renamed
  `days_of_year`; `is_fallback_day` made private (its name collides with
  the clock-time fallback) and the comment citing the Dart library replaced
  by the bahai.org calendar page for the fixed days of the year.
- `BadiEvent::events()` returns a `BTreeSet` (empty when none) instead of
  `Option<BTreeSet>`. Rust style returns the empty collection.
- `BadiDateLike::with_year_and_doy` → `with_yo`, matching `from_yo`.
- `BadiCycle::of_year` → a name that says it is unchecked
  (`for_supported_year`), so it is not confused with `from_year`.
- Getters on `Copy` types take `&self` throughout (`Coordinates::latitude`
  takes `self` today, `Location::coordinates` takes `&self`).

**Why.** The public surface is where a reader forms a view of the crate.
Duplicates and leftovers from 0.1 (aliases, convenience strings) make it
look assembled rather than designed.

### 4. One voice in the docs — done

**What.** Rewrite the doc comments still in the old voice to the voice of
the newer modules: `BadiDateLike`'s methods ("Returns a copy with the given
`year` (checks input for validity)", "Convenience method to goto next Badi
month"), `DayChangeAction`, `Coordinates`, `BahaiHolyDay`, `BahaiEvent`,
`NaiveBadiDate` ("A structure that holds…"). In `lib.rs`, cut the first
line's "for the Rust language" and the "Background" formulas
(`badi_month = 1 + …`), which repeat `docs/design.md` and the code; point
to the design instead. State once, in `naive_badi_date.rs`'s module doc,
the convention that a method producing another type lives in that type's
module (`and_time`, `start`, `format`), as chrono does.

**Why.** Two voices in one crate tell the reader it was written in pieces.

## Part 2. Clock times: one mechanism, driven by data

This is the heart of the review. Today the rule "which time is kept" and
the work "find that moment" are interleaved in three places in
`location.rs` (`day_end`, `sunrise_during`, `solar_noon_during`), each with
its own "if a clock time, return it; else search the Sun; else
`CalculationFailed`" block, and `Times` has three near-identical methods
with the Fast computed three ways. One mechanism should do it.

### 5. One `Crossing` enum shared by the Sun and the kept times — done

**What.** `sun.rs` already has `Crossing { Rise, Set, Noon }`. Make it the
crate's one vocabulary for the three events: rename to `Sunrise`, `Sunset`,
`Noon` (crate-private), and:

- `Times` keeps one `Kept` per `Crossing`: `fn kept(&self, Crossing) ->
  Kept` (fields or a `[Kept; 3]`, whichever reads better). Delete
  `Times::day_start`, `sunrise`, `noon`.
- One function, `Crossing::at(location, day)`: looks up `Times::at`, picks
  the rule for the crossing, decides "in the Fast" in one place (for
  `Sunset`: the date or the next date is in ‘Alá, since the sunsets that
  begin and end each day of ‘Alá are real; for `Sunrise` and `Noon`: the
  date is in ‘Alá), and either returns the clock moment (`on_clock`, then
  `in_standard_time`) or calls the one real-Sun function for that crossing
  and turns "no crossing" into `CalculationFailed` through one helper.
- `Location` gets six public functions in two matching rows, named as
  `BadiDateTime`'s are: `sunset(day)`, `sunrise(day)`, `solar_noon(day)`
  as the Bahá’ís there keep them, each one line through `Crossing::at`;
  `real_sunset`, `real_sunrise`, `real_solar_noon` for the Sun, the only
  places that search it. `day_start`, `day_end`, `sunrise_during` and
  `solar_noon_during` go; `NaiveBadiDate::start/end(location)` stay the
  way to ask for a date's two sunsets. (Done.)
- In item 6's generated file, the enum `Kept` becomes `Rule` (`Sun`, or
  `Clock { time, standard_time, sun_in_fast }`) and `Times::kept` becomes
  `Times::rule`, so "kept" names nothing in the code.
- Add `this_or_previous_day_shown` beside `this_or_next_day_shown`, and
  use it in `day_end` (today a recursion) and `real_sunset` (today an
  inline `if`).

**Why.** A human can then read one function and know exactly how any kept
time is found anywhere on Earth: region → fallback → Sun, clock time or
search. The three copies disagree in small ways today (`day_start` takes a
Gregorian day and swallows a conversion error with `.ok()`; the others take
a Badí‘ date). One path cannot disagree with itself.

### 6. Generated Rust instead of a binary blob and a reader — done

**Decision.** The tool writes `src/clock_regions/generated.rs` (Rust source,
as chrono-tz generates its zone tables) instead of `clock_regions.bin`.
Alternative: keep the binary and only generate the enum (item 7).

**What the generated file holds.** The `ClockRegion` enum with its doc
comments (text now in `src/clock_regions/docs/*.md`, inlined so those files
go away); `FALLBACK_LATITUDE` and the fallback `Times`; and one `static` per
region (`ClockRegion`, `Times`, polygons as 32-bit integers in 1/100,000°,
about 11,300 points, roughly 90 KB compiled). `Times`, `Kept`, `Bounds` and
the point-in-polygon test stay hand-written in `clock_regions.rs`; the
polygon bounds are computed once in a `LazyLock`, or written by the tool.

**What goes away.** In the crate: `unpack`, `Reader`, the varint code, the
name→variant `match`, the `expect("embedded clock regions must be
valid")`, the `dead_code` attribute on `Region.region`, and the "a bad file
is an error" tests. In the tool: `pack.rs`'s duplicate reader; `compare`
reads the tool's own generated file with a small line-based parser (the
tool writes one polygon per line), so the format has one writer and one
reader, both in the tool.

**Why.** Nothing to parse at run time and nothing that can fail at run
time; the data is readable in the source ("Finland keeps 18:00 standard
time, the Sun in the Fast") instead of inside a binary; and adding a region
touches only the TOML (the roadmap's open item "the regions' names from
their data"). chrono-tz does exactly this.

### 7. Adding a region touches no crate code — done

**What.** Follows from item 6: the enum, its docs and the data are
generated. Update "Adding a region" in the tool's `README.md` (drop step
"Add the region to `src/clock_regions.rs`"), and `AGENTS.md`'s wording that
the tool writes "`src/clock_regions.bin`". The region tests in
`clock_regions/tests.rs` that list the six regions keep listing them: that
is the test's job.

### 8. Say which rule applies: `Location::clock_region()` — done

**What.** A public `fn clock_region(&self) -> Option<ClockRegion>`, and the
module doc of `clock_regions.rs` stating the rule in one sentence (a
region's times; else, beyond the fallback latitude, the fallback's; else
the Sun).

**Why.** badiDate exposes `clockLocation`; apps can show "the day begins at
18:00 here because Finland's National Assembly says so". It also makes
`Region.region` a used field. Making the kept `Times` public can wait.

### 9. The kept times are named after the Sun's events — done

**Decision.** In `docs/clock-regions.toml`, rename `times.day_start` to
`times.sunset`, so the three keys are `sunset`, `sunrise`, `noon`, matching
`Crossing`. Alternative: keep `day_start` and map it to `Crossing::Sunset`
in the tool.

**Why.** Today "day start" means two things: the kept sunset time in the
TOML, and `Location::day_start(ends_on)`, the moment a date begins. One
word per idea.

### 10. The tool: one pipeline for every region — done

**What.** In `tools/clock-regions/src/region.rs`, replace the two branches
(`near`: simplify an official outline that reaches the sea; `sea`: buffer
land, take land out) with one sequence every region goes through, each
step on or off by its own TOML field: read and join the features → add
`sea` metres of territorial sea if set → simplify (two tolerances where
`near` lists neighbours, `sea_tolerance` otherwise) → take out `without` →
cut to `clip`. `Config::check` then enforces only what the steps need.
Update the TOML comments and "Method" in the README to describe the steps.

**Why.** Today `without` works only in the `sea` branch and simplification
differs by branch; a reader of the TOML cannot tell which fields combine.
A fixed sequence of optional steps is what "declarative" means.

## Part 3. Names, ready for more languages

### 11. Seal `Named` and make languages data — done

**What.** `Named` becomes a sealed trait (private supertrait), so only the
crate's four types implement it; remove its `# Panics` sections and the
`expect` in `listed`, since a sealed trait's lists are checked by the
crate's tests. Replace the per-language consts (`ENGLISH`, `ARABIC`, and
`name`/`meaning`'s `if is_arabic`) with one table per type: a list of
`(language, names, meanings)` entries, so Persian, Chinese and Russian
(accepted in `docs/design.md`, collected in `TRANSLATIONS.md`) are added as
data rows with their sources, and the lookup is one function. Give
`BahaiHolyDay` the same table shape (today `name` ignores its language
argument). Drop the duplicate `Named::ALL` in favour of each type's
inherent `ALL`.

**Why.** Adding a language today means a new const on the trait and a new
arm in two methods on four types. A table is one row. It also leaves the
slot for program-supplied names ("Names a program supplies" in the design)
to fall back into.

### 11a. No invented words in names — done

**What.** Rename, so every name is either plain English or a term the
calendar or astronomy already uses:

- Public: `NameForm::Language` → `NameForm::Name` (the name as the language
  writes it; beside `Transliteration` and `Meaning`).
- Crate-private: `Crossing` → `SunEvent`; `Times` → `SunTimes`; the clock's
  "shown" family after the design's own words, a day the clock *skipped*:
  `clock_shows(date)` → `!clock_skipped(date)`, `next_day_shown` →
  `next_day_not_skipped`, `previous_day_shown` →
  `previous_day_not_skipped`, `this_or_next_day_shown` →
  `this_or_next_day_not_skipped` (and the `previous` one); `FIRST_YEAR`
  (172, the table's first year) → `FIRST_TABLE_YEAR`; in formatting,
  `Holds` → `FormatKind`, `small()` → inline `u8::try_from(..).unwrap_or(u8::MAX)`
  with a comment, or `to_u8_saturating`.
- The TOML: `metric` → `projection`; `in_crate` → `the_crate` (the table's
  column is "The crate").
- `BahaiHolyDay` and `BahaiEvent` keep their prefix (Tom's decision): Holy
  Days and events belong to the Faith, months and weekdays to the calendar.
- `Named`'s `index()` and `TRANSLITERATION` move into the sealed part, so
  the public trait shows only `name(language)`, `transliteration()` and
  `meaning(language)`.
- The `skip_ayyamiha: bool` of `add_months`, `next_month` and
  `previous_month` is gone: a month is one of the nineteen, as in Time4J
  and Noda Time, and the methods have one meaning ("A month is one of the
  nineteen" in `docs/design.md`). An enum was tried first and dropped.
- `BadiDateTime::naive()` → `naive_local()`, chrono's name for the same
  thing.
- TOML `[places]`: `beyond` / `otherwise` → `beyond_fallback_latitude` /
  `within_fallback_latitude`.
- In the generated file, each clock time as a short `clock(18, 0)` call
  (a `const fn` in `clock_regions.rs`) instead of the long
  `from_hms_opt(..).expect(..)`, and the enum's variants in alphabetical
  order, as before, with the data in TOML order.

**Why.** Tom's test: a name must mean something to a person who has not
read the crate. "Kept", "shown", "crossing", "holds", "metric" fail it.

## Part 4. Formatting module tidy

### 12. Plain-text `FromStr` without the feature — done

**What.** `NaiveBadiDate: FromStr` for `"183-14-05"` moves to
`naive_badi_date.rs` as a small hand parser (split on `-`, three numbers),
available always; `Display` already is. The fuzzy reader under
`unstable-format` keeps `parse_from_str`.

**Why.** A type whose `Display` is always on but whose `FromStr` needs a
feature flag is lopsided.

### 13. One `Formatted` type (optional) — done

**What.** Replace `FormattedDate`, `FormattedNaiveDateTime` and
`FormattedDateTime` with one generic `Formatted<T, F>` and a private trait
on the three date types that writes one item; the three `Display` impls
become one. Keep the three `*Format` types: they are what makes a time
code in a date's format a parse error.

**Why.** Three identical structs and three near-identical `Display` impls.
Low priority; do it last.

## Part 5. Panics and last checks

### 14. Panic audit — done

Every `expect`/`unreachable!` outside tests was reviewed. All but one
assert a true crate invariant with its reason written. Fix the one:

- `Location::on_clock`'s last resort (`unwrap_or_else(from_utc_datetime)`)
  returns a wrong moment for a case that cannot happen. Replace it with an
  `expect` whose message gives the reason (every caller passes a day the
  clock shows, and no clock gap exceeds 24 hours), and say in the doc that
  the date must be one the clock shows.
  Done as a `Result`: the `expect` could be reached on chrono's last day,
  so `on_clock` returns `DateNotSupported` there. Along the way a bug was
  found and fixed: `sunrise` and `solar_noon` on a day the clock skipped,
  at a place with a clock rule, gave midnight of the next day.

Items 6 and 11 remove three more (`embedded clock regions must be valid`,
`listed`, `read_name`'s "at least one name"). `BadiMonth::additional_meanings`'s
goes with item 3.

### 15. Docs and records — done

- `docs/design.md`: "Clock times in the far north and south" describes the
  one mechanism (item 5), the generated data (item 6) and `clock_region()`.
- `AGENTS.md`: the tool writes `src/clock_regions/generated.rs`.
- `docs/design.md`: Tom's choices on items 2, 6 and 9, with reasons.
- `ROADMAP.md`: mark "The regions' names from their data" done; add the
  languages (item 11) under "More languages" as the next step.
- `TIPS.md`: where the generated file is and how `compare` reads it.

## On hold

- Whether to keep chrono's short names `from_yo` / `with_yo` (year and
  ordinal, chrono's word for the day of the year) or use plain long ones
  (`from_year_and_day_of_year`, `with_year_and_day_of_year`). Tom is
  undecided; the names stay as they are until he chooses.

## Order of work

Each step leaves the tests green and is one commit:

1. Item 1 (Copy), then items 3 and 4 together.
2. Item 2 (one error type).
3. Item 5 (one mechanism), with the border tests unchanged as the proof.
4. Items 6, 7 and 9 together (generated data, TOML key), then 8.
5. Item 10 (tool pipeline); `compare` old against new must show 0 m apart.
6. Item 11 (names).
7. Items 12, 14, 15; item 13 if wanted.
