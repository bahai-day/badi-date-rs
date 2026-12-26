# Roadmap

What is left to do.

## 0.3.0

- Migration guide (`docs/migration-0.3.md`): add the move from 0.2's
  `LocalBadiDate`, for the apps that use the crate (listed in `TIPS.md`).
- Read through the README, examples and `CHANGELOG.md` once more.
- Full test coverage (`just coverage`).

## Documentation

- Guide pages on docs.rs, from `docs/guide/`:
  - the Badí‘ calendar, for someone new to it;
  - when a day begins, with the far north and south;
  - how the dates are computed and checked;
  - formatting and reading text, with `docs/format.md` folded in;
  - the changelog.
- Move how each type behaves (equality, order, arithmetic, conversions, JSON
  form, errors) from `docs/design.md` and `src/lib.rs` onto that type's docs.
- `ARCHITECTURE.md`: why the crate is shaped as it is, its modules, the data
  built by tools, when code may panic, and the tests.
- When those hold everything in `docs/design.md`, delete it, and point the
  code comments, `src/lib.rs`, `AGENTS.md` and the tools' READMEs to the new
  places.
- Shorten the front page (`src/lib.rs`) to about half, with links to the
  guide pages.
- README, outside the generated part: add badges, and remove the repeated
  upgrade note and the "Links" section.

## Features

- Holy Day commemoration times, in the events API.
- More languages: Persian, Chinese and Russian, from the official sources in
  `TRANSLATIONS.md`.
- Names a program supplies: `Names`, with `format_with_names` and
  `parse_from_str_with_names` ("Names a program supplies" in
  `docs/design.md`).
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
