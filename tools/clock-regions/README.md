# Clock regions

Builds badi-date's clock regions, `src/clock_regions.bin`: the
shapes of the regions where the Badí‘ day begins at a clock time ("Clock
times in the far north and south" in [`docs/design.md`](../../docs/design.md)),
from national boundary data. Also writes the places that test them,
`tests/data/clock-region-places.tsv`.

## Run

Needs [uv](https://docs.astral.sh/uv/); `build.py` names its Python
libraries (shapely, pyproj, pyogrio, numpy), and uv fetches them. In this
folder:

```sh
uv run build.py
```

It downloads each source into `data/` (git-ignored) the first time, about
1.3 GB with the GeoNames files, and takes about a minute after that.

## Sources

Each region's sources (its Bahá’í rule, the law that sets its boundary,
and its data, with credits) are on its variant of `ClockRegion`
(`src/clock_regions.rs`, published on docs.rs). The tool also uses:

| Use | Source | Scale |
|---|---|---|
| Alaska, to keep Canada's region off it | US Census Bureau, TIGER/Line 2024, States: https://www2.census.gov/geo/tiger/TIGER2024/STATE/tl_2024_us_state.zip | full resolution |
| Which edges are near a neighbour's land | Natural Earth, Admin 0 – Countries: https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip | 1:10,000,000 |
| Test places | GeoNames, populated places by country: https://download.geonames.org/export/dump/; GeoNames (https://www.geonames.org), CC BY 4.0 | gazetteer |

Natural Earth only chooses each edge's tolerance; none of its lines is in
the shapes.

## Method

1. **Outlines.** Finland's and Norway's municipalities reach out to the
   territorial-sea line; Alaska's state outline, to its state waters
   (3 nautical miles), kept to 20 m along its land borders. Canada's outline is
   its land, at 1:1,000,000 (within about 500 m), with its territorial
   sea, 12 nautical miles (Oceans Act, section 4), added around it and its
   lakes filled. Shetland's is its council area from
   Boundary-Line, to mean low water springs, with the United Kingdom's
   territorial sea, 12 nautical miles, added around it, kept to 500 m.
2. **Only national rules, only where they change a time.** A region is
   kept only where a national rule differs from the fallback (sources in
   `docs/design.md`); Sweden and Alaska have none found and follow the
   fallback. Beyond 60° the fallback is 18:00 on the clock and sunrise
   06:00, the same as Norway's and Iceland's rule. So Norway is kept only
   south of 60.1° N, and Iceland (from 63° N) needs no shape. Canada is
   kept at and north of 60° N (its Assembly's words; the cut is 1 m south
   of 60°), without Greenland's land and without Alaska's outline as
   simplified here, and only east of the 141st meridian, Canada's line in
   the Beaufort Sea. The United Kingdom keeps sunset, which differs from
   the fallback only beyond 60°, so Shetland is kept only north of
   59.9° N.
3. **Simplified, two ways.** Within 3 km of a neighbour's land, each edge is
   kept to 20 m of the official line; elsewhere it is at sea, kilometres
   from land, and kept to 500 m (Canada's to 2 km).
   So no land or island is cut off, and land borders are exact to 20 m.
4. **Packed.** Points to 1/100,000 of a degree (about 1 m), each as the step
   from the one before, as zigzag varints (`pack` in `build.py`;
   `unpack` in `src/clock_regions.rs`).

## Checks

`build.py` prints, for each region, its points and how far its outline is
from the official one, along land borders and anywhere.

The test places are GeoNames' populated places within 5 km of an official
border, or within 0.1° of 60° N, each with its rule from the official,
unsimplified borders. Places within 30 m of a border (closer than the shapes
are kept to) are left out, and so are places whose country in GeoNames
disagrees with the official borders: errors in the gazetteer, such as
rounded coordinates. `tests/clock_region_borders.rs` checks each one's
start of day and sunrise on three evenings.

## Which boundary

Every region, added or updated, follows these rules, in this order:

1. **The civil boundary.** A region's outline is the territory as the civil
   government that defines it by law sets it: a nation, or a part of one
   (a state, province or council area), from that government's official
   data. Record which government, which law, and which data. Cite every
   source as `AGENTS.md` says. A Bahá’í
   national community's own area does not change it: Alaska has its own
   National Spiritual Assembly, but its territory is the one the United
   States defines. Disputed territory is not handled.
2. **The National Spiritual Assembly's rule.** Within that territory, the
   clock times, and any line such as Canada's 60°, are the National
   Spiritual Assembly's ("Clock times in the far north and south" in
   [`docs/design.md`](../../docs/design.md)).
3. **Simplified, for space only.** The official outline is changed only to
   keep the crate small, and only where it affects no one: kept to 20 m
   along land borders, and more loosely at sea, kilometres from land
   ("Method", step 3). Any other difference from the civil boundary is a
   mistake to fix.

## Adding a region

In this order:

1. **The rule.** Find the national Bahá’í rule, cite it, and add it to the
   country table in "Clock times in the far north and south" in
   [`docs/design.md`](../../docs/design.md).
2. **The data source.** Find the civil boundary ("Which boundary"): the
   government and law that define it, and its official data. From the
   data's own documentation, cite how far out to sea its outline reaches.
   Bring the source to Tom; record his decision, with the citations, in
   [`DECISIONS.md`](../../DECISIONS.md).
3. **The method.** An outline that reaches the territorial sea is used as
   it is, as Finland's and Norway's are; an outline of land only gets the
   territorial sea its country's law sets, as Canada's and Shetland's get
   12 nautical miles.
4. **Tests first.** In `src/clock_regions/tests/borders.rs`, add places
   whose rule changes and places whose rule must not, and watch them fail.
5. **The tool.** Add the source's download link to `SOURCES` in
   `build.py`, the region, its test places, and any exception with its
   reason; add the region to `src/clock_regions.rs`.
6. **Build.** Run `uv run build.py`; it downloads, unzips and builds.
   Never download anything by hand, not even to see a file name: if the
   tool fails, fix the tool.
7. **Docs.** Cite and credit the source in "Sources" above,
   and update "Clock times in the far north and south" in
   `docs/design.md`.
8. **Finish.** Run the tests, mark the item done in the roadmap, and
   commit.

## Updating a region

The regions are taken as right until someone shows one is wrong. Then, in
this order, as strictly as adding one:

1. **The problem.** Write down what is wrong and its source: a changed
   national Bahá’í rule, a changed civil boundary, a new edition of the
   data, or a mistake in the tool. Bring it to Tom; record his decision,
   with the citations, in [`DECISIONS.md`](../../DECISIONS.md).
2. **The fix.** A newer official source or a fix to the tool's code, under
   "Which boundary"; never a hand edit of the data or the shapes.
3. **Tests first.** Add the places that show the problem to
   `src/clock_regions/tests/borders.rs`, and watch them fail.
4. **The rest.** Steps 5–8 of "Adding a region".

## Why not badiDate's polygons

badiDate's polygons (`src/clockLocations.ts`, commit 89baa49) are drawn
coarsely: its Finland has 235 points, up to 12.5 km from the official
border, leaving out 1,685 km² of Finland and its waters and taking in
1,135 km² outside. Of GeoNames' 330,078 populated places north of 50° N,
45 got a different start of day from them than from their country's or
county's rule: among them Tornio, Finland (20,932 people), on Sweden's 18:00,
and Högsäter, Sweden, at 59.9° N, on Norway's. The shapes built here differ
from the official borders for none of them, apart from gazetteer errors.
