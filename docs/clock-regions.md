# Clock regions

In some places the Badí‘ day begins at a clock time instead of sunset. This
page gives the reasons, the boundaries, and how the regions are built.
[`ClockRegion`](crate::ClockRegion) lists every country's rule with its
sources.

## Clock times in the far north and south

The Kitáb-i-Aqdas says that "in regions where the days and nights grow long",
times are "gauged by clocks".[^aqdas-10] This means "territories situated in
the extreme north or south", and "applies also to
fasting".[^aqdas-note-17][^synopsis] The Universal House of Justice leaves
the line to each National Spiritual Assembly in "the high latitudes", and
the clock may also fix "the ending of each day in the Bahá’í
calendar".[^uhj-1976-1978] No official source gives a latitude.

Where the crate has a region's rule — from a National Spiritual Assembly, or
from badiDate where no national rule was found — `sunset()` and `sunrise()`
keep the times that rule sets. Outside every region, the fallback beyond 60°
north or south sets 18:00 and 06:00, and closer to the equator the real Sun is
used. A clock time for when the day begins is kept on the Gregorian evening the
Badí‘ date ends on, and its clock time for sunrise on that Gregorian morning.
Standard noon and standard midnight have one rule
everywhere, so no region sets them: [`BadiDate::standard_noon`](crate::BadiDate::standard_noon)
and [`BadiDate::standard_midnight`](crate::BadiDate::standard_midnight).

`noon()` goes with sunrise, one rule for every place, so no region sets it
either:

- On a day when sunrise goes by the Sun, noon is solar noon.
- On a day when sunrise goes by the clock, noon is 12:00 standard time. During
  daylight saving time, clocks show that as 13:00.

Noon is the middle of the day, between sunrise and sunset. When the clock sets
those at about 06:00 and 18:00, the middle is 12:00. A clock sunrise and sunset
spare people from calculating the Sun's times, and a solar noon between them
would bring the calculation back. In the far north in midwinter the Sun stays
below the horizon all day, so nobody can see solar noon. During the Fast, near
the equinox, the Sun rises and sets at ordinary times even in Finland, and its
National Spiritual Assembly goes by the Sun then
([`ClockRegion::Finland`](crate::ClockRegion::Finland)).

The regions are Rust source, which the crate compiles: nothing is read or can
fail at run time. The crate checks that data as it compiles: every region has
an entry with at least one polygon, and every point and bound is within ±90°
and ±180°. A mistake in it stops the build, so these cannot panic:
[`Location::clock_region`](crate::Location::clock_region), which finds a
location's region, and [`ClockRegion::polygons`](crate::ClockRegion::polygons)
and [`ClockRegion::bounds`](crate::ClockRegion::bounds), which give each
region's shape to draw on a map.

The sunrise kept, as the Bahá’ís there keep it, is `sunrise()`, on the
Badí‘ date in progress at that moment, as badiDate's `sunrise` is. The real
ones everywhere are `real_sunrise()` and `real_sunset()`, measured as sunset
is, `None` where the sun does not rise or set. They are times on the
location's clock, without a Badí‘ date: the sunset that ends the last
supported date begins a date the crate does not have. `solar_noon()` and
`solar_midnight()` are the Sun's everywhere, from `solar-positioning`: when
it crosses the meridian, and the opposite side, which happens every day.
badiDate's `solarNoon` is a clock time in its clock regions.

Prayer and daily devotion follow the sun: the short obligatory prayer
"between noon and sunset", the medium one "in the morning, at noon, and in
the evening"[^prayer]; gatherings for the Holy Word "between dawn and two
hours after sunrise".[^uhj-1974]

### Why 60°

60° is a fallback where no national rule is known, chosen from the data. It is
the line Canada's National Assembly set for Canada. No Bahá’í institution has
confirmed it for anywhere else:

- The clock rule is confirmed from 58.0° N, Norway's southern coast
  (`ClockRegion::Norway`), and in Finland from 59.8° N, its southern
  edge (`ClockRegion::Finland`).
- Every location with a confirmed sunset rule lies closer to the equator
  than 60°, apart from Shetland, to 60.86° N (`ClockRegion::UnitedKingdom`):
  Dublin, 53.3° N, is "too far south for the application of this
  law";[^uhj-1969] New Zealand, to 47° S, keeps sunset.[^nz]
- No Bahá’í source was found for any location beyond 55° S; no town lies
  there.
- At the June solstice the day lasts 17 hours at Dublin, 19 at 60°, 21 at
  64°; the sun stops setting at 65.7°. Computed as sunset is above.
- 66°, which the crate used before, has no source: it comes from Soroosh's
  Dart library,[^soroosh] where it marks "the poles".

Countries with land on both sides of each line, from Natural Earth, Admin 0 –
Countries, 1:10m
(<https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip>):

| Line | Countries split, besides Russia, the United States (Alaska), Sweden, Canada and Norway |
|---|---|
| 57.8–58.0° N | Latvia, Estonia, United Kingdom |
| 58.1–59.6° N | Estonia, United Kingdom |
| 60.0° N | Finland, Greenland, United Kingdom (Shetland) |
| 60.9–61.3° N | Finland, Greenland |
| 61.4–62.3° N | Finland, Greenland, Faroe Islands |
| 62.4–63.3° N | Finland, Greenland |
| 59.5–60.5° S | none |
| 60.6–64° S | Antarctica |

- Every line from 57° to 64° N splits Russia, the United States (Alaska) and
  Sweden.
- Canada, Norway and Finland have their own rules, so a split there
  changes nothing: Canada's line is 60°, and Norway (from 57.76° N) and
  Finland (from 59.46° N) keep clock times across the country. Both are the
  southern edges of the crate's regions, territorial sea included, from the
  government boundaries in `clock-regions.toml`.
- 60° is also where badiDate draws Canada and Sweden (60.0° and 60.2° N,
  `src/clockLocations.ts`, <https://github.com/janrg/badiDate>).
- Every line runs through some city. 60° runs through northern Saint
  Petersburg (centre 59.94° N). 61° would run through Khanty-Mansiysk
  (61.00° N), Mora (61.01° N) and the Municipality of Anchorage, between
  Girdwood (60.94° N) and the city (61.22° N).[^geonames]
- No rule was found for the Faroe Islands. The National Spiritual Assembly
  of Denmark gives the day as beginning at sunset and names no exception
  for the Faroe Islands or Greenland.[^denmark]

The United Kingdom keeps the real sun in Shetland, beyond 60°: its National
Assembly gives the Holy Days and the Fast by sunset, with no exception for the
north.[^uk]

### No switch, and no line or times set by the user

Clock times cannot be turned off, and users cannot set their own latitude line
or clock times. A rule the crate does not know is fixed in the crate's regions,
from its source, as the time zone database is fixed when a country changes its
clocks. No other Badí‘ library found lets users set a latitude. The real sunrise
and sunset stay available everywhere.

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

## Which boundary

Bahá’ís obey the civil government, so each region rests on law, not on the
crate's opinion. Where no Bahá’í source gives a time, the crate keeps
badiDate's and cites it. Each region's choices and their reasons are beside it
in `docs/clock-regions.toml`, in the crate's package.

Every region, added or updated, follows these rules, in this order:

1. **The civil boundary.** A region's outline is the territory as the civil
   government that defines it by law sets it: a nation, or a part of one
   (a state, province or council area), from that government's official
   data. A Bahá’í national community's own area does not change it: Alaska
   has its own National Spiritual Assembly, but its territory is the one the
   United States defines. Disputed territory is not handled.
2. **The National Spiritual Assembly's rule.** Within that territory, the
   [clock times](#clock-times-in-the-far-north-and-south), and any line such
   as Canada's 60°, are the National Spiritual Assembly's.
3. **Simplified, for space only.** The official outline is changed only to
   keep the crate small, and only where it affects no one: kept to 20 m
   along land borders, and [more loosely at sea](#method), kilometres from
   land. Any other difference from the civil boundary is a mistake to fix.

## Sources

[`ClockRegion`](crate::ClockRegion) lists every country's Bahá’í rule and each
region's sources: the law that sets its boundary, and its data, with credits.
The tool writes them there from `[[rulings]]` in `docs/clock-regions.toml`. It
also uses:

| Use | Source | Scale |
|---|---|---|
| Which edges are near a neighbour's land | Natural Earth, Admin 0 – Countries: <https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip> | 1:10,000,000 |
| Test places | GeoNames, populated places by country: <https://download.geonames.org/export/dump/>; GeoNames (<https://www.geonames.org>), CC BY 4.0 | gazetteer |

Natural Earth only chooses each edge's tolerance; none of its lines is in
the shapes.

## Method

The tool `tools/clock-regions`, in the crate's repository, builds the regions,
and anyone can run it to reproduce them. Steps 1 to 5 run in order for each
region, and a step whose field (named in parentheses) is not set in
`docs/clock-regions.toml` is skipped. Step 6 always runs.

1. **Outlines** (`source`). Finland's municipalities reach out to the
   territorial-sea line; Norway's territorial area, from Kartverket's
   maritime boundaries, is all its land and sea within the territorial
   limit; Iceland's is the area its territorial-sea line, from the
   Icelandic Coast Guard, closes; Alaska's state outline reaches its state
   waters (3 nautical miles). Canada's outline is its land, at
   1:1,000,000 (within about 500 m); Shetland's is its council area from
   Boundary-Line, to mean low water springs.
2. **Territorial sea** (`sea`), around an outline of land only: Canada's,
   12 nautical miles (Oceans Act, section 4), and the United Kingdom's
   around Shetland, 12 nautical miles; lakes are filled. Each territorial
   sea is drawn from the coastline kept to 1/100 of its breadth (222 m),
   as GEOS's buffer drops shallower detail
   (`OffsetCurveBuilder::SIMPLIFY_FACTOR`).
3. **Simplified** (`near` or `sea_tolerance`). Against neighbours
   (`near`): within 3 km of a neighbour's land, each edge is kept to 20 m
   of the official line; elsewhere it is at sea, kilometres from land, and
   kept to 500 m. So no land or island is cut off, and land borders stay
   within 20 m of the official line. Otherwise to one tolerance all round (`sea_tolerance`):
   Canada's to 2 km, Shetland's to 500 m.
4. **Land taken out** (`without`). Canada's region is without Greenland's
   land and without Alaska's outline as simplified here, so the two meet
   exactly. So do Norway's and Finland's: Norway's is without Finland's,
   which has the newer border (known issue:
   [`ClockRegion::Norway`](crate::ClockRegion::Norway)).
5. **Only where a time differs from the fallback** (`clip`). A region is
   kept only where its times (`[[rulings]]` in `clock-regions.toml`), from
   a national rule or, where none is found, from badiDate, differ from the
   fallback (`[fallback]`); Sweden has none found and follows the
   fallback. Each region's cut, and the reason for it, is beside it in
   `clock-regions.toml`.
6. **Generated.** Written as Rust into the crate's
   `src/clock_regions/generated.rs`: the enum `ClockRegion`, a variant per
   region with its docs, the fallback, and each region's times and polygons,
   points to 1/100,000 of a degree (about 1 m) as 32-bit integers, with each
   polygon's and region's bounds.

## Checks

The tool prints, for each region, its points and how far its outline is
from the official one, along land borders and anywhere.

The test places are GeoNames' populated places within 5 km of an official
border, or within 0.1° of 60° N, each with its rule from the official,
unsimplified borders. Places within 30 m of a border (closer than the shapes
are kept to) are left out, and so are places whose country in GeoNames
disagrees with the official borders: errors in the gazetteer, such as
rounded coordinates. `src/clock_regions/tests/borders.rs` checks each one's
region, and its start of day and sunrise on three evenings.

## Why not badiDate's polygons

badiDate's polygons (`src/clockLocations.ts`, commit 89baa49) are drawn
coarsely: its Finland has 235 points, up to 12.5 km from the official
border, leaving out 1,685 km² of Finland and its waters and taking in
1,135 km² outside. Of GeoNames' 330,078 populated places north of 50° N,
45 got a different start of day from them than from their country's or
county's rule: among them Tornio, Finland (20,932 people), on Sweden's 18:00,
and Högsäter, Sweden, at 59.9° N, on Norway's. The shapes built here differ
from the official borders for none of them, apart from gazetteer errors.

[^aqdas-10]: Bahá’u’lláh, *The Kitáb-i-Aqdas*, ¶10,
    <https://www.bahai.org/r/474608985>, retrieved 31 December 2026.

[^aqdas-note-17]: *The Kitáb-i-Aqdas*, Notes, note 17,
    <https://www.bahai.org/r/896863119>, retrieved 31 December 2026.

[^synopsis]: *The Kitáb-i-Aqdas*, Synopsis and Codification,
    <https://www.bahai.org/r/195359824>, retrieved 31 December 2026.

[^uhj-1976-1978]: Letters written on behalf of the Universal House of
    Justice, 27 July 1976 and 13 June 1978, in *Notes on Obligatory Prayers
    and Ablutions*, quoted in *Lights of Guidance*, "In High Latitudes the
    National Spiritual Assembly May Fix Hours of Prayer and Fasting by the
    Clock", <https://oceanoflights.org/lights-of-guidance-039-en/>,
    retrieved 31 December 2026.

[^prayer]: "Prayer", <https://www.bahai.org/beliefs/life-spirit/devotion/prayer>,
    retrieved 31 December 2026.

[^uhj-1974]: The Universal House of Justice, Naw-Rúz 1974, to all National
    Spiritual Assemblies,
    <https://www.bahai.org/library/authoritative-texts/the-universal-house-of-justice/messages/19740321_001/1>,
    retrieved 31 December 2026.

[^uhj-1969]: The Universal House of Justice, letter to the National
    Spiritual Assembly of the British Isles, 8 August 1969, in *Lights of
    Guidance*, "Fasting in High Latitudes",
    <https://oceanoflights.org/lights-of-guidance-016-en/>, retrieved
    31 December 2026.

[^nz]: The National Spiritual Assembly of the Bahá’ís of New Zealand,
    guidelines for Local Spiritual Assemblies, "Holy Days", revised 2022:
    "The Bahá’í day ends and a new one begins at sunset",
    <https://guidelines.bahai.org.nz/wp-content/uploads/2022/07/GLSA-08-Holy-Days.pdf>,
    retrieved 31 December 2026.

[^soroosh]: Soroosh, `badi_date` (Dart), `lib/badi_date.dart`, commit
    90c40b8, <https://github.com/Soroosh/badi_date>, retrieved
    31 December 2026.

[^geonames]: GeoNames, populated places by country,
    <https://download.geonames.org/export/dump/>, retrieved
    20 December 2026.

[^denmark]: Bahá’í-samfundet i Danmark, "Helligdage",
    <https://www.bahai.dk/deltag/helligdage/>, retrieved 31 December 2026:
    "i Badi kalenderen (bahá’íernes kalender) begynder dagen ved solnedgang"
    (in the Badí‘ calendar the day begins at sunset).

[^uk]: The National Spiritual Assembly of the Bahá’ís of the United
    Kingdom; quote and link on
    [`ClockRegion::UnitedKingdom`](crate::ClockRegion::UnitedKingdom).

[^java]: `ZoneRulesProvider.registerProvider`,
    <https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/zone/ZoneRulesProvider.html>,
    retrieved 31 December 2026.

[^temporal]: "Remove time zone and calendar protocols and classes",
    <https://github.com/tc39/proposal-temporal/issues/2826>, retrieved
    31 December 2026.

[^kosherjava]: `AstronomicalCalendar.java`, class documentation,
    <https://github.com/KosherJava/zmanim>, retrieved 31 December 2026.
