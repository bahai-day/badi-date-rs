# Roadmap

What is left to do.

## 0.3.0

- Done: migration guide (`docs/migration-0.3.md`): add the move from 0.2's
  `LocalBadiDate`, for the apps that use the crate (listed in `TIPS.md`).
- Done: list the published files in `Cargo.toml`; remove duplicated code and
  test helpers; rewrite the changelog as changes since 0.2.7.
- Done: `BadiDate::naw_ruz(year)`, `BadiDate::ayyamiha(year, day)` and
  `BahaiHolyDay::badi_date(year)`.
- Done: remove the checks against DE440; why the Paris formulas are used is in
  `docs/dates.md`.
- Done: read through the README, examples and `CHANGELOG.md` once more.
- Done: full test coverage (`just coverage`): every path a program can reach.
- Done: add Jiff-style `series(period)` on all three date types, with
  `BadiDate::iter_days()` as the forward convenience and duplicate-instant
  suppression for `BadiMoment`.
- Done: preserve three or more local moments with `LocalMoments::Multiple`,
  in chronological order and without duplicates.
- Done: clarify date confirmation and astronomy panic contracts, document the
  Rust toolchains, and link public copies of the source documents.
- Done: add GitHub Actions CI for tests, features, MSRV, quality, WebAssembly,
  generators, examples, packaging, audits and coverage, with protected
  tag-triggered crates.io publication; update Cargo dependencies and Actions
  weekly with Dependabot.

## Documentation

- Guide pages on docs.rs (`src/guide.rs`):
  - Done: the Badí‘ calendar, for someone new to it;
  - Done: when a day begins, with the far north and south;
  - Done: how the dates are computed and checked;
  - Done: the sources, with links to the originals;
  - formatting and reading text, with `docs/format.md` folded in;
  - the changelog.
- Each type's docs say how it behaves: equality, order, arithmetic,
  conversions, JSON form and errors.
- `ARCHITECTURE.md`: why the crate is shaped as it is, its modules, the data
  built by tools, when code may panic, and the tests.
- Done: shorten the front page (`src/lib.rs`) to about half, with links to the
  guide pages.
- Done: README, outside the generated part: add badges, and remove the repeated
  upgrade note and the "Links" section.
- Done: put installation and a runnable sunset example first, clarify how
  Badí‘ dates map to Gregorian dates, and check the README's API links.

## Features

- Holy Day commemoration times, in the events API.
- `Location::from_coordinates(coordinates)`: a place's own time zone found from
  its coordinates, with [`tzf-rs`](https://github.com/ringsaturn/tzf-rs). A
  feature, off by default, as its map adds about 4 MB to a program; it adds
  this function and changes no other.
- More languages: Persian, Chinese and Russian, from the official sources in
  `TRANSLATIONS.md`.
- Names a program supplies, as ICU4X's formatters take a program's own data:
  - `Names`: one slot for each month, weekday, year in the Váḥid and Holy Day,
    for the name and for the meaning, each filled or empty:
    `Names::new().month(BadiMonth::Jalal, "Gloria")`. A slot holds fixed text
    or text loaded at runtime (`Cow<'static, str>`).
  - `format_with_names(&format, &language, &names)` and
    `parse_from_str_with_names`. An empty slot falls back to the crate's name
    in that language. The existing methods stay as they are.
  - No new dependency.
- Settle the format codes, then remove the `unstable-format` feature so
  formatting is always on.

## To research

- An ICU4X/CLDR calendar implementation, only long after 0.3.0 is published
  and thoroughly tested.
- The four groups of months in the Persian Bayán (Váḥid 5, chapter 3):
  3 months of glorification, 4 of praise, 6 of unification, 6 of
  magnification. Seen so far only in E. G. Browne's abridged translation (in
  Moojan Momen, ed., *Selections from the Writings of E. G. Browne*, 1987),
  quoted in [Velasco's review of Mihrshahi, "Symbolism in the Badí‘
  Calendar"](https://bahai-library.com/pdf/v/velasco_mihrshahi_badi_calendar.pdf),
  which also cites Nader Saiedi, *Gate of the Heart*, pp. 327–328. Find the
  primary text before deciding.
