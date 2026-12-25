# Decisions

Tom's decisions for badi-date and the reasons for them. How each one works:
`docs/design.md`. The work still to do: `ROADMAP.md`.

## Jiff by default, Chrono by opt-in

Version 0.3.0 uses Jiff 1.1.1 or a compatible later 1.x release, internally
and in the default public API. Jiff has a stability commitment and covers the
required years through 2999. It does not replace the Badí‘ domain types:
`BadiDate`, `BadiDateTime` and `BadiMoment`. The local-resolution result is
`LocalMoments::{None, One, Two { earlier, later }}`; two moments can fall on
two Gregorian days. Elapsed arithmetic uses `SignedDuration` with
`checked_add` and `checked_sub`, never unchecked operators on public paths.
Jiff's documentation: <https://docs.rs/jiff/1.1.1/jiff/>, retrieved
2026-12-24.

Jiff always uses its bundled IANA database, with its host zoneinfo features
disabled. This makes calculations reproducible across hosts; timezone updates
come through Jiff releases. `Location::TEHRAN` uses
`jiff::tz::get!("Asia/Tehran")`.

Chrono and Chrono-Tz move behind `chrono-compat`, which provides conversions
only, not source compatibility with 0.2.7. Chrono leap seconds return
`LeapSecondNotSupported`, never clamping or normalization. Chrono-Tz can have
older rules than Jiff: converting a zone by name uses Jiff's rules; converting
the instant back preserves it but can show Chrono-Tz's older offset. Chrono is
also marked unmaintained by the informational
[RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
advisory, retrieved 2026-12-24.

`BadiDate` and `BadiDateTime` stay `Copy`; `Location` and `BadiMoment` are
cheap to clone. `Location` implements `Hash` manually: IANA zones hash by the
same name used for equality; other zones hash their deterministic debug
representation. `BadiMoment` still compares, orders and hashes only by
timestamp. Serialization keeps the existing offset-only `moment` form rather
than Jiff's annotated zoned form. The complete migration guide is
[`docs/migration-0.3.md`](docs/migration-0.3.md).

## Clock times beyond 60°, Shetland excepted

Where no national rule is known, the day begins at 18:00 and sunrise is
06:00 beyond 60° north or south, the line Canada's National Assembly set
for Canada ("Clock times in the far north and south" in `docs/design.md`).
The United Kingdom, the only country lying south of 60° that crosses it,
keeps the real sun in Shetland (to 60.85° N): its National Assembly gives
the Holy Days and the Fast by sunset, with no exception for the
north.[^uk]

No Bahá’í institution has named a latitude. Countries with land on both
sides of each line, from Natural Earth, Admin 0 – Countries, 1:10m
(<https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip>):

| Line | Countries split, besides Russia, the United States (Alaska), Sweden, Canada and Norway |
|---|---|
| 57.8–58.0° N | Latvia, Estonia, United Kingdom |
| 58.1–59.6° N | Estonia, United Kingdom |
| 60.0° N | Finland, Greenland, United Kingdom (Shetland, to 60.85° N) |
| 60.9–61.3° N | Finland, Greenland |
| 61.4–62.3° N | Finland, Greenland, Faroe Islands |
| 62.4–63.3° N | Finland, Greenland |
| 59.5–60.5° S | none |
| 60.6–64° S | Antarctica |

- Every line from 57° to 64° N splits Russia, the United States (Alaska) and
  Sweden.
- Canada, Norway and Finland have their own rules, so a split there
  changes nothing: Canada's line is 60°, and Norway (from 57.96° N, Pysen)
  and Finland (from 59.50° N, Bogskär) keep clock times across the
  country.[^extreme]
- 60° is also where badiDate draws Canada and Sweden (60.0° and 60.2° N,
  `src/clockLocations.ts`, <https://github.com/janrg/badiDate>).
- Every line runs through some city. 60° runs through northern Saint
  Petersburg (centre 59.94° N). 61° would run through Khanty-Mansiysk
  (61.00° N), Mora (61.01° N) and the Municipality of Anchorage, between
  Girdwood (60.94° N) and the city (61.22° N).[^geonames]
- No rule was found for the Faroe Islands. The National Spiritual Assembly
  of Denmark gives the day as beginning at sunset and names no exception
  for the Faroe Islands or Greenland.[^denmark]

[^uk]: The National Spiritual Assembly of the Bahá’ís of the United
    Kingdom; quote and link on `ClockRegion::UnitedKingdom`
    (`src/clock_regions.rs`).

[^extreme]: Wikipedia, "Extreme points of Norway",
    <https://en.wikipedia.org/wiki/Extreme_points_of_Norway>; "Extreme points
    of Finland", <https://en.wikipedia.org/wiki/Extreme_points_of_Finland>.

[^geonames]: GeoNames, populated places by country,
    <https://download.geonames.org/export/dump/>.

[^denmark]: Bahá’í-samfundet i Danmark, "Helligdage",
    <https://www.bahai.dk/deltag/helligdage/>: "i Badi kalenderen
    (bahá’íernes kalender) begynder dagen ved solnedgang" (in the Badí‘
    calendar the day begins at sunset).

## Regions follow the civil boundary

Every clock region follows three rules, in this order ("Which boundary"
in `tools/clock-regions/README.md`):

1. The territory as the civil government that defines it by law sets it,
   from that government's official data. Bahá’ís obey the civil
   government: a national Bahá’í community's own area, such as Alaska's,
   does not change the territory the government defines.
2. The National Spiritual Assembly's rule within that territory.
3. The outline simplified only to keep the crate small, and only where it
   affects no one. Exact shapes around every coastline would be too much
   data to keep.

So each region rests on law, not on the crate's opinion. Disputed
territory is not handled.

In the Beaufort Sea, where Canada and the United States have not agreed on
their sea boundary (Global Affairs Canada, joint statement, 24 September
2024,
<https://www.canada.ca/en/global-affairs/news/2024/09/joint-statement-on-creation-of-joint-task-force-to-negotiate-beaufort-sea-boundary.html>),
Canada's region follows Canada's line, the 141st meridian.

Norway's region is all of Norway, Svalbard and Jan Mayen included, from one
source: Kartverket's "Norges maritime grenser", feature `Territorialområde`,
"statens suverenitetsområde, gjelder alt landområde og havområde innenfor
territorialgrensa" (the state's sovereign territory, all land and sea within
the territorial limit; sources in Norway's ruling in `clock-regions.toml`).
Bouvetøya, uninhabited, in the South Atlantic, is
left out. The National Spiritual Assembly's rule is for all Bahá’ís in
Norway, and its noon, 13:00 in summer time, differs from the fallback's.

Where no Bahá’í source gives a time, the crate keeps badiDate's and cites
it: Iceland's sunrise 06:00 and noon 13:00, Alaska's 06:00, 12:00 and
18:00 in standard time, and the real sun in Finland during ‘Alá (sources
in each ruling in `clock-regions.toml`). Iceland's region is the area its
territorial-sea line closes, from the Icelandic Coast Guard; Alaska's is
its state outline.

Every country's Bahá’í rule, or that none was found, and each region's
sources (the law that sets its boundary, and its data) are kept in one
file, `docs/clock-regions.toml`, readable by people, agents
and the tool. The tool writes them into the docs of the public
`ClockRegion`, so anyone reading the crate's docs can see where each region
comes from and check it. Canada keeps its shape: its Assembly's sunrise, 06:30, differs from
the fallback's 06:00.

## Real sunrise and sunset everywhere

`BadiDateTime` gives the real sunrise and sunset at its location everywhere,
also where the day begins at a clock time: `.real_sunrise()` and
`.real_sunset()`, each an `Option`, `None` on a day the sun does not rise
or set; `Location`'s are `real_sunrise` and `real_sunset` too. The day's
start and end stay as they are, and `.sunrise()` stays the sunrise as the
Bahá’ís there keep it, as badiDate's `sunrise` is, so apps that call it
keep working. The solar noon is the same: `.solar_noon()` as the Bahá’ís
there keep it, as badiDate's `solarNoon` is, and `.real_solar_noon()`
everywhere; where no rule sets a noon, 12:00 on the clock, as badiDate.

Prayer and daily devotion follow the sun: the short obligatory prayer
"between noon and sunset", the medium one "in the morning, at noon, and in
the evening"[^prayer]; gatherings for the Holy Word "between dawn and two
hours after sunrise".[^uhj-1974]

[^prayer]: "Prayer", <https://www.bahai.org/beliefs/life-spirit/devotion/prayer>.

[^uhj-1974]: The Universal House of Justice, Naw-Rúz 1974, to all National
    Spiritual Assemblies,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/19740321_001/1>.

## No switch for clock times

Clock times cannot be turned off. A rule the crate does not know is fixed
in the crate's regions, from its source, as the time zone database is fixed
when a country changes its clocks; the crate docs list this under "Known
limitations". The real sunrise and sunset stay available everywhere ("Real
sunrise and sunset everywhere").

- Time libraries offer no switch to override a zone's rules: chrono,
  chrono-tz, java.time, Noda Time, Python's zoneinfo, Temporal and ICU have
  none to turn off daylight saving; a fixed offset is a separate zone.
  java.time: "A provider cannot be registered if it supplies a zone ID that
  has already been registered."[^java] Temporal removed user-defined time
  zones: "Large increase in complexity of proposal for relatively little
  gain."[^temporal]
- Sunset-based religious libraries give no time where the sun does not set,
  and have no switch. KosherJava returns `null`: "the lack of a rise/set or
  twilight is not an exception, but an expected condition in many parts of
  the world."[^kosherjava]

[^java]: `ZoneRulesProvider.registerProvider`,
    <https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/zone/ZoneRulesProvider.html>.

[^temporal]: "Remove time zone and calendar protocols and classes",
    <https://github.com/tc39/proposal-temporal/issues/2826>.

[^kosherjava]: `AstronomicalCalendar.java`, class documentation,
    <https://github.com/KosherJava/zmanim>.

## Names in other languages only from official sources

A language gets the crate's names only from an official Bahá’í source.
Bahá’í names carry a spiritual meaning: the literal translation may not be
the one used, and one name can have more than one accepted translation, so
the crate makes none of its own. A language with no source is left out.
The other libraries' translations are not sources: badiDate and Glen
Little's badi-chrome-ext state none, and some of badi-chrome-ext's were
made with an AI tool (<https://github.com/glittle/badi-chrome-ext>, pull
request #25).

Accepted:

- Persian and Chinese, from bahai.org's calendar pages: the month names,
  Ayyám-i-Há, the Holy Days and the era. Neither page has weekday or year
  names.[^bahai-org-calendars]
- Russian month names, from the Russian edition of J. E. Esslemont's
  *Bahá’u’lláh and the New Era*, published by the Bahá’í community of
  Russia.[^esslemont-ru]

[^bahai-org-calendars]: "تقویم بهائی",
    <https://www.bahai.org/fa/action/devotional-life/calendar>; "巴哈伊历法",
    <https://www.bahai.org/zh/action/devotional-life/calendar>; both
    retrieved 2026-12-23.

[^esslemont-ru]: «Бахаулла и Новая Эра», ch. 11 «Календарь бахай»,
    pp. 172–173,
    <https://www.bahai.ru/public/uploads/books/bahaulla-i-novaja-jera.pdf>,
    retrieved 2026-12-23.

## One error type, generated region data, `sunset` as the kept time's name

Decided for the refactor in `REFACTOR.md`:

- One error type, `BadiDateError`; `CoordinatesError` is folded into it.
  Every constructor then fails the same way, and `?` works everywhere.
- The clock regions ship as generated Rust source
  (`src/clock_regions/generated.rs`), written by `tools/clock-regions`, as
  chrono-tz generates its zone tables: nothing is parsed or can fail at run
  time, the kept times are readable in the source, and adding a region
  touches only `docs/clock-regions.toml`.
- The three kept times are named after the Sun's events: `sunset`,
  `sunrise`, `noon` (the TOML key `day_start` becomes `sunset`). "Day start"
  keeps its one meaning: the moment a Badí‘ date begins at a location.

## Names: two prefixes, no invented words

`BahaiHolyDay` and `BahaiEvent` keep their prefix beside `BadiMonth`,
`BadiWeekday` and `BadiCycle`: Holy Days and events belong to the Faith,
months, weekdays and cycles to the calendar, and each prefix says which.

Every other name must mean something to a reader who has not read the
crate: plain English, or a word the calendar, chrono or astronomy already
uses. So `SunEvent`, `SunTimes`, `Rule`, `Location::sunset`, "a day the
clock skipped"; not "kept", "shown", "crossing", "holds", "metric".
chrono's names are used where chrono has the same thing (`succ`, `pred`,
`naive_local`).

## A month is one of the nineteen

`add_months`, `next_month` and `previous_month` move through the nineteen
months and never land in Ayyám-i-Há, as Time4J (`BadiCalendar.java`,
"interprete ayyam-i-ha as extension of month 18") and Noda Time
(`BadiYearMonthDayCalculator.cs`, "Ayyam-i-Ha are counted as extra days at
the end of month 18") do. From Ayyám-i-Há the crate follows Noda Time: one
month on is ‘Alá’ and one month back is Mulk, its neighbours, and the day is
kept (3 Ayyám-i-Há + 1 month = 3 ‘Alá’, − 1 month = 3 Mulk). Time4J instead
treats Ayyám-i-Há as part of Mulk in both directions, so a month back from
it lands in S͟haraf, and it sets the day to 19. There is no switch, as
neither library has one and chrono gives each method one meaning. Ayyám-i-Há
is reached by name (`with_month(BadiMonth::AyyamIHa)`) or by days;
`BadiMonth::succ`/`pred` step through all twenty periods of the year, which
is a different question (the next page of a calendar).

## No user-set line or clock times

Users cannot set their own latitude line or their own clock times. chrono
does not let users move midnight either, and no other Badí‘ library found
lets users set a latitude.
