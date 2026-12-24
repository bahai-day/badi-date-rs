# Docs plan: one home for everything, in the order a reader needs it

Tom's choices: a short calendar lead at the top of `lib.rs` with a full
calendar page on docs.rs; `docs/design.md` split three ways (user pages on
docs.rs, behaviour onto each type's docs, the reasons and internals into a
root `ARCHITECTURE.md`). The move from chrono to jiff is separate work.

Models: jiff (front page, then doc-only pages on docs.rs), icu_calendar
(cargo-rdme, a calendar primer on the type), std ("how to read this"), RFC
1687 (introduction, first example, then one section per feature).
Research notes: `research/docs-exemplars.md`.

## Where each kind of text lives

| Place | Who reads it | What goes there |
|---|---|---|
| `src/lib.rs` (→ README between the markers, and docs.rs front page) | everyone | what the crate is, the calendar lead, quick start, the types, common tasks, range and accuracy in brief, features, links to the guides, sources |
| README outside the markers | crates.io and GitHub visitors | badges, install, upgrading from 0.2, contributing, other Badí‘ libraries, licence |
| `docs/guide/*.md` → `badi_date::guide::*` on docs.rs | users who want the full story | the calendar, when a day begins, accuracy, formatting, changelog |
| each type's and method's doc comment | users of that item | how it behaves: equality, order, arithmetic, conversions, JSON form, errors |
| `ARCHITECTURE.md` (repo only) | contributors | why the crate is shaped as it is, how it is built, the data pipelines, the tests |
| `DECISIONS.md`, `ROADMAP.md`, `TIPS.md`, `AGENTS.md`, `tools/*/README.md` | contributors, agents | unchanged in purpose |
| `docs/sources/` (repo only) | anyone checking a fact | the stored letters, tables and their provenance |

Links: intra-doc links in `lib.rs`, the guide pages and doc comments, so
rustdoc checks every one; cargo-rdme turns `lib.rs`'s into docs.rs URLs.
Code comments (not docs) point to a file and heading.

## 1. `src/lib.rs` (and so the README), in this order

1. One line: dates and times in the Badí‘ calendar, the calendar of the
   Bahá’í Faith, and conversion to and from the Gregorian calendar.
2. **Lead, 3–6 sentences**, each term linked once to bahai.org: years
   counted from 1844 (BE); 19 months of 19 days plus Ayyám-i-Há; the year
   begins at Naw-Rúz, the March equinox, with Ṭihrán as the reference; the
   day begins at sunset. Then: "New to the calendar? Read [the calendar
   guide]. Know it already? Skip to [Quick start]."
3. **Quick start**: one short example: today's Badí‘ date at a location,
   and a Gregorian date to a Badí‘ date.
4. **The three date types**: the existing table (kept here only), plus one
   line each for `Location` and `Coordinates`. One sentence that the types
   mirror chrono's, so the jiff move changes few places.
5. **Common tasks**, each a short doc-tested example (from today's
   examples, trimmed): Gregorian ↔ Badí‘; now at a location; when a day
   begins and ends; Holy Days and Feasts; a clock time on a Badí‘ date.
6. **Supported years**: 1–1155 BE; 172–221 agree with the World Centre
   table; before 172 the old Western dates; later years computed and
   unconfirmed. Two sentences and a link to `guide::accuracy`.
7. **Errors**: two sentences: failures return `Result<_, BadiDateError>`;
   absent values are `Option`. (The sentence about `expect` inside the
   crate is a contributor rule: it moves to `ARCHITECTURE.md`.)
8. **Cargo features**: `unstable-format`; serde always on.
9. **Saving as JSON**: one sentence and the one round-trip example. Each
   type's JSON form moves onto that type's docs; the big table goes.
10. **Guides**: the list of guide pages, one line each.
11. **Sources**: the 10 July 2014 letter and bahai.org's calendar page;
    the existing "not an official library" line stays, small, last.

The "Known limitations" paragraph becomes one line in section 6 or 10,
linking to `guide::day_start`; the countries list stays in `DECISIONS.md`.
"Background" goes: its facts move to the lead and `guide::calendar`.

Target: the front page about half its present length.

## 2. README outside the markers

- Above: `# badi-date` and badges (crates.io, docs.rs, licence).
- Below: **Installation** (`cargo add badi-date`); **Upgrading from 0.2**
  (one line, link to the 0.3.0 entry in `CHANGELOG.md`); **Contributing**;
  **Other Badí‘ libraries** (the existing credit table); **Licence**.
- Removed: the top "Upgrading" line (moves below), "Usage" (only
  `cargo new` commands), "Links" (now in `lib.rs` sources and the guide),
  the sentence about testing (in `guide::accuracy`).

## 3. Guide pages: `docs/guide/` → `badi_date::guide` on docs.rs

`src/guide.rs`: `pub mod guide` with one empty module per page,
`#[doc = include_str!("../docs/guide/<page>.md")]`, as jiff and clap do.
Every page states its facts in full, quotes the core passage where its rule
is stated, and gives the source as a footnote.

- **`calendar.md`: The Badí‘ calendar.** For someone who has never seen it,
  encyclopedia style: the era (BE, from 1844); the year, Naw-Rúz and the
  equinox, Ṭihrán; 19 months of 19 days (names and meanings: link to
  `BadiMonth`, their one home); Ayyám-i-Há and its 4 or 5 days; the Fast
  in ‘Alá’; Feasts; the weekdays; Váḥid and Kull-i-S͟hay’; the Holy Days
  (link to `BahaiHolyDay`) and the Twin Holy Birthdays' new-moon rule; the
  day begins at sunset; how the calendar was unified at Naw-Rúz 172. From
  design "What the calendar fixes", "The rule", "Supported range" (the
  history), `docs/README.md`'s quotes, and lib.rs "Background". Ends with
  "Learn more" links to bahai.org.
- **`day-start.md`: When a day begins.** Sunset (USNO definition), which
  evening, days a clock skipped or repeated, clock times in the far north
  and south and the 60° fallback with its quotes, kept vs real sunrise,
  sunset and noon. From design "When a day begins" and its subsection.
- **`accuracy.md`: How the dates are computed and checked.** The year
  table, the theories table, ΔT, the checks, independence, the supported
  range and `is_confirmed()`. From design's Naw-Rúz section and "Supported
  range".
- **`formatting.md`** (feature `unstable-format`): today's `format.md` plus
  design "Formatting", "Reading dates from text" and "Names a program
  supplies". `src/format.rs` keeps a one-line doc linking here.
- **`changelog.md`**: `CHANGELOG.md` included as it is (it stays at the
  root, its one home), as jiff does.

## 4. Onto the types' own docs (from `docs/design.md`)

| Design section | New home |
|---|---|
| Types (rules, which to use) | `lib.rs` section 4; `BadiDateLike` docs for the one-trait note |
| Location and time zone (constructors, who uses what, zones with no location) | `Location` and `Coordinates` docs |
| Conversions table, `From`/`TryFrom` | the methods and impls themselves; the table's one-liners on `NaiveBadiDate` and `BadiDateTime` |
| A clock time on a Badí‘ date (Littleton table, `MappedLocalTime`) | `NaiveBadiDateTime::and_location` |
| Equality and order | each of the three date types |
| Arithmetic | `BadiDateLike` (moves) and `BadiDateTime` (share of the day, `DateNeverHappens`) |
| Weekday and Váḥid | `BadiWeekday`, `BadiCycle`, `YearName` |
| Errors table | `BadiDateError`'s variants (check each says the same; the table goes) |
| JSON forms (lib.rs table) | each type's docs, one line |

## 5. `ARCHITECTURE.md` (repo root, not shipped)

- **Why the crate is shaped like this**: types mirror chrono's (no
  `Date<Tz>`, one `BadiDateLike` trait, `From`/`TryFrom`, why not chrono's
  `format`), with design's reasons and citations. The jiff move adds here
  why the crate left chrono (chrono 0.4.46's notice, chronotope/chrono#1768,
  RUSTSEC-2026-0543); its CHANGELOG entry tells users what changed.
- **Layout**: the modules and what each holds; the convention that a method
  producing another type lives in that type's module.
- **Data built by tools**: the year table (`tools/year-table`), the clock
  regions (`docs/clock-regions.toml` → `tools/clock-regions` →
  `src/clock_regions/generated.rs`, the compile-time check), the zone
  locations from IANA; each points to its tool's README for detail.
- **Internals**: the stored weekday, `BadiCycle`'s `#[inline]` finding,
  the panic rules (`expect` and `unreachable!` only where the code
  guarantees it).
- **Tests**: sweep tests, the official-dates check, USNO data, `tools/verify`.
- Points to `DECISIONS.md` for Tom's decisions, not repeating them.

`docs/design.md` is then deleted, and `pub mod design` in `lib.rs` goes.
"Status…", "Open questions" and "Built before Formatting" are dropped
(history, not facts).

## 6. `docs/sources/`: the stored documents, one naming rule

`docs/letters/` becomes `docs/sources/`, since it also holds tables and a
book extract. Rule: `YYYY-MM-DD-<from>-to-<to>-<subject>.pdf` for letters;
`<date>-<publisher>-<title>.pdf` for others; lower case, hyphens.

| Now | New name |
|---|---|
| `letters/2014-07-10-uhj-to-bahais-of-the-world.pdf` | `2014-07-10-uhj-to-bahais-of-the-world.pdf` |
| `letters/0710-uhj-badi-calendar-english.pdf` (scan, same letter) | `2014-07-10-uhj-to-bahais-of-the-world-scan.pdf` |
| `uhj-provides-feast-dates-holy-days.pdf` ("Significant Bahá’í Dates 172 B.E.", 10 July 2014) | `2014-07-10-uhj-significant-bahai-dates-172.pdf` |
| `letters/2014-11-24-secretariat-twin-birthdays-new-moon.pdf` | `2014-11-24-secretariat-to-individual-twin-birthdays-new-moon.pdf` |
| `letters/2014-12-11-secretariat-to-nsas-with-50-year-table.pdf` | `2014-12-11-secretariat-to-nsas-50-year-table.pdf` |
| `letters/bahai-world-vol17-calendar-festivals.pdf` | `bahai-world-vol-17-calendar-festivals-and-dates.pdf` (the scan prints no year) |
| `bahai-calendar-festivals.pdf` | deleted: byte-identical to the one above |
| `bahai-org-dates-172-221.tsv` | `docs/sources/bahai-org-dates-172-221.tsv` |

`docs/README.md` becomes `docs/sources/README.md`: one line per file (what
it is, where it came from, when retrieved), plus the TSV's provenance and
the secondary copies. Its quotes move to `guide::calendar` (one home).
References to these paths are updated in code, tools, TIPS and AGENTS.md.

## 7. Clean-up

- **Stale**: `tests/official_dates.rs` does not exist; TIPS, the year-table
  README and the sources README point to the real check
  (`src/test_support.rs` and its callers).
- **CHANGELOG.md**: add 0.3.0, with the migration steps now in the README.
- **REFACTOR.md**: done in full; its "On hold" item moves to `ROADMAP.md`,
  then the file is deleted (git keeps it).
- **ROADMAP.md**: add "Move from chrono to jiff" under Later; mark this
  docs work done when committed.
- **AGENTS.md** "Where things live": design → `ARCHITECTURE.md` and
  `docs/guide/`; letters → `docs/sources/`.
- **The ~70 comments citing `"…" in docs/design.md`**: doc comments get
  intra-doc links to the new page or item; code comments get the new file
  and heading.
- **Cargo.toml `include`**: ship `src/`, `docs/guide/`, the TSV,
  `examples/`, `tests/`, `benches/`, README, CHANGELOG, LICENSE. Not
  shipped: PDFs (about 2 MB), TIPS, ROADMAP, DECISIONS, AGENTS, TRANSLATIONS,
  `tools/`.
- `Cargo.toml`'s comment and the tool READMEs' links to `docs/design.md`
  point to the new homes.

## Order of work, one commit each

1. `docs/sources/`: renames, the duplicate, its README; update paths.
2. Guide pages and `src/guide.rs`; `docs/format.md` folded in.
3. Behaviour onto the types' docs.
4. `ARCHITECTURE.md`; delete `docs/design.md`; repoint the comments.
5. `lib.rs` rewritten; README wrapper; `just readme`.
6. CHANGELOG 0.3.0, REFACTOR.md, ROADMAP, AGENTS.md, TIPS, Cargo.toml.

Each step: `cargo doc --all-features` with broken links as errors,
`cargo test --doc --all-features`, `just fix`; then the next step.
