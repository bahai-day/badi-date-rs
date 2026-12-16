# Roadmap

What is left to build. How each piece works is in `docs/design.md`.

## 0.3.0

- The redesign: "Steps" in `docs/design.md`.
- Naw-Rúz and the Twin Holy Birthdays from astronomy; after 221 BE, marked as
  estimates ("Naw-Rúz and the Twin Holy Birthdays" in `docs/design.md`).
- README: the method, its sources, and "Independence" from `docs/design.md`.
- Check whether the SOFA licence terms in `sofars` apply to a crate that only
  calls it (`LICENSE` in <https://github.com/astro-xao/sofars>).
- Events: `BTreeSet` instead of `HashSet`; remove leftover `println!` and
  template comments in tests (`src/events.rs`,
  `src/badi_date/from_datetime.rs`); finish the doc on `is_fallback_day`.
- Fix: `Display for Coordinates` prints longitude before latitude.
- Decide: edition 2024 and `rust-version`.
- Version 0.3.0 in `Cargo.toml`.

## Later

- Sunrise and solar noon. Fast times come from sunrise and sunset.
- Holy Day commemoration times, in the events API.
- The cycles: Váḥid (19 years) and Kull-i-Shay' (361 years), with the
  position of a year in each and the names of the 19 years of a Váḥid.
- Weekday names.
- Formatting and parsing dates as text.
- More languages.
- Times of day counted from sunset, such as "two hours after sunset".
- An optional `serde` feature.

## To research

- Far north: badiDate's per-country regions compared with the crate's 66°.
  Later, not now.
- A primary source for Ayyám-i-Há before 172 BE (5 days when February has
  29). The Kitáb-i-Aqdas notes say only "five in a leap year" and point to
  *The Bahá'í World* vol. XVIII, calendar section (note 27:
  <https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/12#855683339>;
  note 147: <https://www.bahai.org/library/authoritative-texts/bahaullah/kitab-i-aqdas/15>).
- The four groups of months in the Persian Bayán (Váḥid 5, chapter 3):
  3 months of glorification, 4 of praise, 6 of unification, 6 of
  magnification. Seen so far only in E. G. Browne's abridged translation (in
  Moojan Momen, ed., *Selections from the Writings of E. G. Browne*, 1987),
  quoted in [Velasco's review of Mihrshahi, "Symbolism in the Badí'
  Calendar"](https://bahai-library.com/pdf/v/velasco_mihrshahi_badi_calendar.pdf),
  which also cites Nader Saiedi, *Gate of the Heart*, pp. 327–328. Find the
  primary text before deciding.
- Existing translations to reuse, and their licenses: badiDate (TypeScript,
  MIT, <https://github.com/janrg/badiDate>) has many locales, its Swift port
  (<https://github.com/arminhaghi/BadiDateSwift>) has 12 languages, Glen
  Little's tools (<https://github.com/glittle>) have many (license not
  found).
