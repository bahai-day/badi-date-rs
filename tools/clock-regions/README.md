# Clock regions

Builds badi-date's clock regions, `src/clock_regions/generated.rs`: the
enum `ClockRegion` with its docs, the times kept, and the shapes of the
regions where the Badí‘ day begins at a clock time ("Clock times in the
far north and south" in [`docs/design.md`](../../docs/design.md)), from
national boundary data. Also writes the places that test them,
`tests/data/clock-region-places.tsv`.

A Rust program of its own (not part of the crate, not published), since
the crate's data is built from it.

## Run

In this folder:

```sh
cargo run
```

It downloads each source into `data/` (git-ignored) the first time, about
1.3 GB with the GeoNames files, and builds in about 2 seconds after that,
on all cores. It prints each region's points and checks ("Checks"), and
writes both files.

| Command | Does |
|---|---|
| `cargo run` | Builds `src/clock_regions/generated.rs` and `tests/data/clock-region-places.tsv` |
| `cargo run -- --output F --places G` | Writes the two files elsewhere, to compare before replacing |
| `cargo run -- --config F --data D` | Another regions file or download folder |
| `cargo run -- compare A B` | Compares two generated files, region by region: points in each, how far apart at most (m), and area in one only (km²) |
| `cargo run -- --help` | Lists the options |
| `cargo test` | Tests the tool on small made-up shapes (`tests/`) |

To check a change: build to other files, `compare` them with the crate's
`src/clock_regions/generated.rs`, `diff` the places, then build in place
and run the crate's tests.

## Files

- [`docs/clock-regions.toml`](../../docs/clock-regions.toml), in the
  crate's docs so it ships with the crate: everything particular to a region, as data: the
  tolerances, the projections, each source (download link, file, CRS),
  each region (source, features, `clip` box in degrees, neighbours or
  territorial sea, land taken out, and its test places' rule), the test
  places' rules, every country's Bahá’í rule with its sources
  (`[[rulings]]`), and the times each region keeps and the fallback's
  (`[fallback]`), which the tool writes into the crate's generated file.
  Its comments explain each field. A region's exception goes here, with
  its reason.
- `src/`: the steps, the same for every region.
  - `main.rs`: the command line (clap).
  - `lib.rs`: the run: regions on all cores (each after any region it
    takes land from), GeoNames read alongside, then the two files; and
    `compare`.
  - `region.rs`: one region, from its source to its shape in degrees.
  - `shape.rs`: the geometry: the outline index (distance and inside, with
    rstar), the two-tolerance simplification, the territorial sea, repairs,
    cuts and the checks (with geo).
  - `project.rs`: projections (proj4rs).
  - `read.rs`: GeoPackage, shapefile, GeoJSON and GML readers; a GML ring
    may come in pieces, joined end to end.
  - `fetch.rs`: downloads and unzips.
  - `generate.rs`: the generated file, and the line reader `compare`
    uses; `places.rs`: the test places.
  - `docs.rs`: the crate's docs on the regions, from the rulings: one per
    region, on its variant, and the table of every country, on
    `ClockRegion`.
- `tests/tool.rs` and `tests/fixtures/`: the tests. Their answers come from
  hand, from formulas, from pyproj (a separate implementation), or from a
  slower method (every segment one by one).
- `TIPS.md`: how the libraries behave.

## The earlier Python version

The tool was first written in Python (shapely, pyproj); its last version is
`tools/clock-regions/build.py` in commit bed0c71. It took about 2 minutes
and 8.8 GB of memory; this one takes about 2 seconds and 1.4 GB. On the
same data it writes the same test places, line for line, and shapes within
the tolerances: Finland within 149 m of the Python's, Norway 395 m,
Shetland 519 m, Canada 2.1 km (its tolerance is 2 km); areas within 0.01%.
Where it differs:

1. **Territorial sea.** The coastline is kept to 1/100 of the sea's
   breadth by Douglas–Peucker before the buffer; GEOS's buffer drops only
   shallow inward detail of that size (`BufferInputLineSimplifier`). Both
   put the sea's edge within 222 m of the exact line. Without it, geo's
   buffer of Canada ran past 2 minutes and 5 GB.
2. **Simplifying.** Douglas–Peucker, as in GEOS, but without its topology
   checks: a crossing it makes is repaired by the even-odd rule (as
   `make_valid` repaired the Python's), or, for a sea outline, by a union.
   A ring thinner than the tolerance stays a triangle, as in GEOS. GEOS may
   drop a ring's first point; this tool keeps it.
3. **A lost outer ring.** When an outer ring simplifies to under three
   points, the polygon is dropped with its holes; the Python's
   `Polygon(rings[0], rings[1:])` would have made its first hole the outer
   ring. In the current data no simplified polygon has a hole.
4. **Repairs.** Outlines straight from a union, difference or cut are not
   repaired again: the overlay's output is valid, and the Python's
   `make_valid` there changed nothing.
5. **The border check** measures from the points within 3 km of a
   neighbour's land, instead of cutting both outlines at 3 km.
6. **Neighbours' land** is cut to within 2° of the region before it is
   projected; only the land within 3 km is used.

## Sources

Every country's Bahá’í rule and each region's sources (the law that sets
its boundary, and its data, with credits) are in `[[rulings]]` in
`clock-regions.toml`; the tool writes them into the crate's docs, shown on
`ClockRegion` on docs.rs. The tool also uses:

| Use | Source | Scale |
|---|---|---|
| Which edges are near a neighbour's land | Natural Earth, Admin 0 – Countries: <https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip> | 1:10,000,000 |
| Test places | GeoNames, populated places by country: <https://download.geonames.org/export/dump/>; GeoNames (<https://www.geonames.org>), CC BY 4.0 | gazetteer |

Natural Earth only chooses each edge's tolerance; none of its lines is in
the shapes.

## Method

Every region goes through steps 1 to 5 in order (`build` in
`src/region.rs`); a step is skipped where the region's field for it in
`clock-regions.toml` is not set.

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
   kept to 500 m. So no land or island is cut off, and land borders are
   exact to 20 m. Otherwise to one tolerance all round (`sea_tolerance`):
   Canada's to 2 km, Shetland's to 500 m.
4. **Land taken out** (`without`). Canada's region is without Greenland's
   land and without Alaska's outline as simplified here, so the two meet
   exactly.
5. **Only where a time differs from the fallback** (`clip`). A region is
   kept only where its times (`[[rulings]]` in `clock-regions.toml`), from
   a national rule or, where none is found, from badiDate, differ from the
   fallback (`[fallback]`); Sweden has none found and follows the
   fallback. Iceland (noon 13:00) and Alaska (standard time) are kept
   whole, as badiDate gives them. Norway's noon, 13:00 in summer time,
   differs from the fallback's 12:00, so Norway is kept whole, Svalbard
   and Jan Mayen included, Bouvetøya left out. Canada is kept at and north
   of 60° N (its Assembly's words; the cut is 1 m south of 60°), and only
   east of the 141st meridian, Canada's line in the Beaufort Sea. The
   United Kingdom keeps sunset, which differs from the fallback only
   beyond 60°, so Shetland is kept only north of 59.9° N.
6. **Generated.** Written as Rust into the crate's
   `src/clock_regions/generated.rs` (`src/generate.rs`): the enum
   `ClockRegion`, a variant per region with its docs, the fallback, and
   each region's times and polygons, points to 1/100,000 of a degree
   (about 1 m) as 32-bit integers, with each polygon's and region's
   bounds; one polygon per line. The types it fills are in the crate's
   `src/clock_regions.rs`.

## Checks

The tool prints, for each region, its points and how far its outline is
from the official one, along land borders and anywhere.

The test places are GeoNames' populated places within 5 km of an official
border, or within 0.1° of 60° N, each with its rule from the official,
unsimplified borders. Places within 30 m of a border (closer than the shapes
are kept to) are left out, and so are places whose country in GeoNames
disagrees with the official borders: errors in the gazetteer, such as
rounded coordinates. `src/clock_regions/tests/borders.rs` checks each one's
start of day, sunrise and noon on three evenings.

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

1. **The rule.** Find the national Bahá’í rule and add it, with its
   sources, to the country's entry in `[[rulings]]` in
   `clock-regions.toml`.
2. **The data source.** Find the civil boundary ("Which boundary"): the
   government and law that define it, and its official data. From the
   data's own documentation, find how far out to sea its outline reaches.
   Cite each in the ruling (`boundary` and `data` sources). Bring the
   source to Tom; a choice he makes goes in
   [`DECISIONS.md`](../../DECISIONS.md).
3. **The method.** An outline that reaches the territorial sea is used as
   it is, as Finland's and Norway's are; an outline of land only gets the
   territorial sea its country's law sets, as Canada's and Shetland's get
   12 nautical miles.
4. **Tests first.** In `src/clock_regions/tests/borders.rs`, add places
   whose rule changes and places whose rule must not, and watch them fail.
5. **The tool.** In `clock-regions.toml`, add the source and its download link,
   the region, its test places' rule, the times it keeps (`times` in its
   ruling, beside the rule), and any exception with its reason;
   a file format or step the tool lacks goes into its `src/`, with a test.
   No crate code changes: the build writes the region's variant of
   `ClockRegion`.
6. **Build.** Run `cargo run`; it downloads, unzips and builds.
   Never download anything by hand, not even to see a file name: if the
   tool fails, fix the tool.
7. **Docs.** The build writes the region's docs from its ruling, on its
   variant; update "Clock times in the far north and south" in
   `docs/design.md` where its text changes.
8. **Finish.** Run the tests, mark the item done in the roadmap, and
   commit.

## Updating a region

The regions are taken as right until someone shows one is wrong. Then, in
this order, as strictly as adding one:

1. **The problem.** Write down what is wrong and its source: a changed
   national Bahá’í rule, a changed civil boundary, a new edition of the
   data, or a mistake in the tool. Cite each source in the country's
   ruling. Bring it to Tom; a choice he makes goes in
   [`DECISIONS.md`](../../DECISIONS.md).
2. **The fix.** A newer official source or a fix to the tool (its
   `clock-regions.toml` or its code), under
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
