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
- Done: `noon`, the noon observed at a location, beside `sunrise` and `sunset`.

## Next version

- Known issue: update Norway's border with Finland to the one of 2025, from
  Kartverket's new data. What to do and why are beside Norway's region in
  `docs/clock-regions.toml`.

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
- Settle `moment` vs `instant` in the crate docs now that the type is back to
  `BadiMoment`: use `moment` as the prose noun consistently (defined once as
  an instant in time at a `Location`, with the Badí‘ date and clock time
  there), and keep `date` and `clock time` for those two things. Keep
  `LocalMoments`, `MomentFormat`, `MomentItem` and the JSON `"zoned_date_time"` key as
  they are.
- Done: shorten the front page (`src/lib.rs`) to about half, with links to the
  guide pages.
- Done: README, outside the generated part: add badges, and remove the repeated
  upgrade note and the "Links" section.
- Done: put installation and a runnable sunset example first, clarify how
  Badí‘ dates map to Gregorian dates, and check the README's API links.

## Features

- Done: Holy Day commemoration times ("commemoration" is the term used in the
  letters; use it in the name and docs, not "celebration time"):
  - One call gives the Holy Day, its rule and, at a location, the exact time.
    `Commemoration` has private fields and getters:
    - `holy_day() -> BahaiHolyDay`;
    - `rule() -> CommemorationRule`;
    - `moment() -> Option<&BadiMoment>`: the exact time. `None` without a
      location, or when the rule is `AllDay`.
  - `CommemorationRule` is a public enum:
    - `AllDay`: Naw-Rúz, the Ninth and Twelfth Days of Riḍván, the Birth of the
      Báb, the Birth of Bahá’u’lláh and the Day of the Covenant;
    - `StandardTime(Time)`: the First Day of Riḍván (15:00), the Ascension of
      Bahá’u’lláh (3:00), the Martyrdom of the Báb (12:00) and the Ascension of
      ‘Abdu’l-Bahá (1:00);
    - `AfterSunset(SignedDuration)`: the Declaration of the Báb (2 hours).
  - `holy_day()` on `BadiDate`, `BadiDateTime` and `BadiMoment` returns
    `Option<Commemoration>` instead of `Option<BahaiHolyDay>`. `None` = not a
    Holy Day. Only `BadiMoment` fills in `moment()`. Add the change to
    `docs/migration-0.3.md`.
  - `Location::holy_day(holy_day, year) -> Result<Commemoration, Error>`, with
    `moment()` filled in.
  - `BahaiHolyDay::commemoration() -> Commemoration`, without a location.
  - Check calculation-failure handling at supported-range limits against
    sibling time methods (`sunrise`, `end`) at implementation.
  - Use `Location`'s existing standard-time offset machinery, as
    `standard_noon` does, so standard-time hours read one hour later on a
    daylight-saving clock (e.g. 1:00 standard = 2:00 on the clock).
  - Primary sources to cite before writing tests, adding the letters to
    `docs/sources/README.md` (retrieved 2026-12-30, except where noted):
    - The source of the rules: the letter written on behalf of the Universal
      House of Justice to an individual, 8 February 2012 (*Messages from the
      Universal House of Justice, 2001–2022*, ¶184.2–184.3,
      [PDF page 453](https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/muhj-2001-2022/muhj-2001-2022.pdf#page=453),
      retrieved 2026-12-29). It lists the five Holy Days with set times, to be
      kept "at local standard time, rather than daylight saving time". On other
      anniversaries the friends may gather "at any time during the day they
      find convenient".
    - Shoghi Effendi's letter on his behalf of 12 August 1944 (`Unfolding
      Destiny`, p. 170, <https://bahai-library.com/shoghi-effendi_unfolding_destiny>;
      *Principles of Bahá’í Administration*, pp. 56–57): times counted after
      sunset, commemorated "according to the sun and regardless of daylight
      saving time".
    - Letters written on behalf of the Universal House of Justice of
      15 March 1992 and 25 May 1997, and *Principles of Bahá’í Administration*
      p. 56 (quoted with citations in the official New Zealand NSA
      *Guidelines for Local Spiritual Assemblies*, ch. 8, "Times of Day for
      Commemorative Events",
      <https://guidelines.bahai.org.nz/wp-content/uploads/2022/07/GLSA-08-Holy-Days.pdf>):
      hours "measured according to standard time" (1:00 standard = 2:00 clock
      during DST); "if feasible" and "about" wording for First Day of Riḍván
      (about 15:00 standard), Martyrdom of the Báb (about noon), Ascension of
      Bahá’u’lláh (3:00 a.m. standard), Ascension of ‘Abdu’l-Bahá (1:00 a.m.
      standard), and Declaration of the Báb (Guardian: "about two hours after
      sunset"; Bayán's historical 2 h 11 min after sunset is in [*Selections
      from the Writings of the Báb*](https://www.bahai.org/library/authoritative-texts/the-bab/selections-writings-bab/5)).
      Note that reading the Tablet of Visitation within the program is
      discretionary (1997 letter).
- `Location::from_coordinates(coordinates)`: a place's own time zone found from
  its coordinates, with [`tzf-rs`](https://github.com/ringsaturn/tzf-rs). A
  feature, off by default, as its map adds about 4 MB to a program; it adds
  this function and changes no other.
- More languages beyond English and Arabic: extend built-in names and format
  data toward the languages covered by the other Badí‘ libraries (including
  Persian, Chinese and Russian in `TRANSLATIONS.md`, plus the remaining
  languages they carry).
  - The source policy lives in `TRANSLATIONS.md` and is settled there first:
    it currently allows official Bahá’í sources only and rejects other
    libraries' translations. Proposed change to decide there: use the other
    libraries' translations as candidates where two or more agree (or one
    where it alone has that language), then verify each candidate string
    verbatim against official Bahá’í texts in that language (Kitáb-i-Aqdas
    notes, bahai.org pages, official book editions) with a small checker
    tool in `tools/` written in Rust, and cite the attesting official source
    where each name is used.
- Names a program supplies, as ICU4X's formatters take a program's own data:
  - `Names`: one slot for each month, weekday, year in the Váḥid and Holy Day,
    for the name and for the meaning, each filled or empty:
    `Names::new().month(BadiMonth::Jalal, "Gloria")`. A slot holds fixed text
    or text loaded at runtime (`Cow<'static, str>`).
  - `format_with_names(&format, &language, &names)` and
    `parse_from_str_with_names`. An empty slot falls back to the crate's name
    in that language. The existing methods stay as they are.
  - No new dependency.
- Localized numerals (digit shapes) in `format_localized` and
  `parse_from_str_localized`. Deferred from 0.3.0: for now numbers print
  ASCII `0`–`9` and parsing reads only ASCII digits, as `docs/format.md`
  states. That is already real Bahá’í usage in Arabic — official Arabic
  [bahai.org](https://www.bahai.org/ar/action/devotional-life/calendar)
  writes Latin digits with Arabic names (retrieved 2027-01-01) — while
  official Persian writes `۱۸۳` (`arabext`, see `TRANSLATIONS.md`).
  - Research users' expectations by language and region with Bahá’í
    communities (and the World Centre where relevant) before settling
    defaults: expectations follow daily device and writing conventions,
    which differ within one language. CLDR `defaultNumberingSystem` gives
    `fa` → `arabext` (`۱۸۳`), `bn` → `beng`, `ar-EG`/`ar-SA` → `arab`
    (`١٨٣`), but bare `ar` and Maghreb `ar-MA`/`ar-DZ`/`ar-TN`/`ar-LY` →
    `latn` (`183`), and `hi`, `ur`, `th`, `zh` → `latn`. CLDR also lists
    `native` digits apart from the default (`otherNumberingSystems/native`:
    `ar` native is `arab`, `hi` native is `deva`).
  - Default proposal to test: CLDR `defaultNumberingSystem` for
    `format_localized`, plus a public `Numerals` choice to override it
    (`Latin`, `Native`, or a specific set such as `arab` vs `arabext`) and
    a small helper for formatting a single numeral or number with it.
    `.format(...)` (English), `BadiDate::to_string()` and
    `%F`/`YEAR_MONTH_DAY` stay Latin. Support only positional numeric
    systems (10-glyph sets); CLDR algorithmic systems (`hans`, `roman`,
    `hebr`, `hanidays`) are not digit substitutions and stay Latin.
    Comparison: Jiff and chrono never localize digits; Java
    `DateTimeFormatter` uses Latin unless given
    `DecimalStyle.of(locale)`; Moment and `badiDate` localize per
    language (`badiDate` `digitRewrite` in `src/formatter.ts` maps all
    `ar` to `arab`, which forces Egyptian digits on `ar-MA`).
  - API and data: `-u-nu-` overrides (`ar-EG-u-nu-latn`) live on `Locale`,
    not `LanguageIdentifier`, so take `Locale` input or an explicit
    `Numerals` argument. Prefer built-in `[char; 10]` tables that map
    ASCII digits after `Pad` padding (no new dependency, infallible,
    keeps spaces for `Pad::Space`) over optional `icu_decimal` (new
    dependency needs Tom's permission; `icu_decimal` 2.4.0 falls back to
    Latin for `fullwide` and algorithmic systems, though it handles
    `arab`, `arabext`, `deva`, `beng` and `pad_start` zero-padding well).
    Keep literal text and separators (`.`, `:`, `+`, `-`) unchanged.
    Decide whether to also add POSIX `%O` for native numerals on one
    field (POSIX has `%Od`, `%OH` etc. but no `%OY` for a full year;
    `Code::read` in `src/format/parse.rs` reads padding first, so `%-Od`
    fits there).
  - Parsing must change with formatting: `read_number` and
    `read_fraction` in `src/format/read.rs` must iterate characters
    (`char_indices()` — non-ASCII digits are multi-byte and the current
    byte slicing would split them) and accept both the active numerals
    and ASCII `0`–`9`. Add round-trip tests (`ar-EG`, `fa`, etc.) and
    update the ASCII-digit text in `docs/format.md` and `src/format.rs`
    when this lands. Settle while `unstable-format` is still enabled.
  - Sources (retrieved 2027-01-01): CLDR
    [numberingSystems.xml](https://github.com/unicode-org/cldr/blob/main/common/supplemental/numberingSystems.xml),
    [number.xml](https://github.com/unicode-org/cldr/blob/main/common/bcp47/number.xml),
    [ar.xml](https://github.com/unicode-org/cldr/blob/main/common/main/ar.xml)
    and [ar_EG.xml](https://github.com/unicode-org/cldr/blob/main/common/main/ar_EG.xml);
    [Jiff `strtime`](https://docs.rs/jiff/1.1.1/jiff/fmt/strtime/index.html)
    and [issue #4](https://github.com/BurntSushi/jiff/issues/4); Moment
    [`ar.js`](https://github.com/moment/moment/blob/develop/src/locale/ar.js)
    (`preparse`/`postformat`); `badiDate`
    [formatter.ts](https://github.com/janrg/badiDate/blob/master/src/formatter.ts)
    and [ar.ts](https://github.com/janrg/badiDate/blob/master/src/locale/ar.ts);
    POSIX `%O` in [strftime(3)](https://man7.org/linux/man-pages/man3/strftime.3.html)
    and glibc [fa_IR](https://github.com/bminor/glibc/blob/master/localedata/locales/fa_IR)
    (`alt_digits`).
- Settle the format codes, then remove the `unstable-format` feature so
  formatting is always on. First compare our codes (listed in
  `docs/format.md`, which already draws on chrono and `badidatetime`) against
  the format tokens of the other Badí‘ libraries that use format strings
  (`badiDate` in JS, `BadiDateSwift`, Python's `badidatetime`, Time4J, and any
  others found):
  - See which tokens we can adopt as the other libraries use them, rather
    than inventing different ones, and decide token changes while
    `unstable-format` still allows them.
  - Cite each borrowed token's library source, version or commit, URL and
    retrieval date in `docs/format.md`, as its existing footnotes do.
- Location-aware `BadiMoment` text parsing, after its display and format choices
  are settled. `Display` is human-friendly and need not be parseable. For a
  machine-readable form with an offset, use
  `BadiMoment::parse_with_location(text, &location)`: the offset determines the
  instant; check the zone and Badí‘ date, then call `BadiMoment::at`. Without an
  offset, return `LocalMoments<BadiMoment>`. Do not guess coordinates in a
  standalone `FromStr`; callers can explicitly choose
  `Location::approximate_from_time_zone` when an approximate place is suitable.
- Day-of-month names (the names of the days of the month, distinct from the
  weekday name):
  - Research primary Bahá’í sources for the day-of-month names before adding
    anything, including what applies to Ayyám-i-Há days; cite source,
    address and retrieval date where used.
  - Add a method (working name `day_name`) on `BadiDateLike` and a
    `DateName` variant and format code for it in `unstable-format`, with the
    name settled consistently with how weekday names are exposed today
    (`weekday()` plus `Named`, not `weekday_name()`).
- A sun-position convenience method on `BadiMoment` (like BadiDateSwift's
  `sunPosition`): whether it is night or daytime and the fraction through
  that segment (`start`–`sunrise` or `sunrise`–`end`), computed from the
  location's existing sunset and sunrise values.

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
