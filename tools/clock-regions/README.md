# Clock regions

Builds badi-date's clock regions, `src/clock_regions/generated.rs`: the
enum `ClockRegion` with its docs, the times kept, and the shapes of the
regions where the Badí‘ day begins at a clock time, from national boundary
data. Also writes the places that test them,
`tests/data/clock-region-places.tsv`. The user guide for the clock rules and
fallback is [`docs/clock-regions.md`](../../docs/clock-regions.md); the
boundary rules, method and checks are in this README.

A Rust program of its own (not part of the crate, not published), since
the crate's data is built from it.

## Run

In this folder:

```sh
cargo run
```

It downloads each source into `data/` (git-ignored) the first time, about
1.3 GB with the GeoNames files, and builds in about 2 seconds after that,
on all cores. It prints each region's points and
[checks](#checks), and writes both files.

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
  crate's docs so it ships with the crate: everything particular to a
  region, as data: the tolerances, the projections, each source (download
  link, file, CRS), each region (source, features, `clip` box in degrees,
  neighbours or territorial sea, land taken out, and its test places'
  rule), the test places' rules, every country's Bahá’í rule with its
  sources (`[[rulings]]`), and the times each region keeps and the
  fallback's (`[fallback]`), which the tool writes into the crate's
  generated file. Its comments explain each field. A region's exception
  goes here, with its reason.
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
  - `fetch.rs`: downloads the missing files before the build, one at a
    time, 3 seconds apart, and unzips them.
  - `generate.rs`: the generated file, and the line reader `compare`
    uses; `places.rs`: the test places.
  - `docs.rs`: the crate's docs on the regions, from the rulings: one per
    region, on its variant, and the table of every country, on
    `ClockRegion`.
- `tests/tool.rs` and `tests/fixtures/`: the tests. Their answers come from
  hand, from formulas, from pyproj (a separate implementation), or from a
  slower method (every segment one by one).
- `TIPS.md`: how the libraries behave.

## Which boundary

Bahá’ís obey the civil government, so each region rests on law, not on the
crate's opinion. Where no Bahá’í source gives a time, the crate keeps
badiDate's and cites it. Each region's choices and their reasons are beside it
in `docs/clock-regions.toml`.

Every region, added or updated, follows these rules, in this order:

1. **The civil boundary.** A region's outline is the territory as the civil
   government that defines it by law sets it: a nation, or a part of one
   (a state, province or council area), from that government's official
   data. A Bahá’í national community's own area does not change it: Alaska
   has its own National Spiritual Assembly, but its territory is the one the
   United States defines. Disputed territory is not handled.
2. **The National Spiritual Assembly's rule.** Within that territory, the
   clock times and any latitude line are the National Spiritual Assembly's.
3. **Simplified, for space only.** The official outline is changed only to
   keep the crate small, and only where it affects no one: kept to 20 m
   along land borders, and more loosely at sea, kilometres from land
   ([Method](#method)). Any other difference from the civil boundary is a
   mistake to fix.

## Method

The fields and steps are set in `docs/clock-regions.toml`, whose `[[regions]]`
comment lists the steps and field meanings. In order, for each region (a step
is skipped if its field is not set):

1. **Outlines** (`source`). Read the region's features in its projection and
   join them into one outline. Each source's outline (municipalities,
   territorial area, coastline) and reach to sea are noted beside its entry in
   `clock-regions.toml` and cited as boundary/data sources on the
   `ClockRegion` variant.
2. **Territorial sea** (`sea`), around an outline of land only: added in
   nautical miles as the country's law sets, with lakes filled. The coastline
   used to draw it is simplified to 1/100 of the sea's breadth (222 m for
   12 nautical miles), GEOS's `OffsetCurveBuilder::SIMPLIFY_FACTOR` (`src/shape.rs`).
3. **Simplified** (`near` or `sea_tolerance`). With `near`, edges within that
   distance of a neighbour's land are kept to `border` metres of the official
   line, and edges at sea (away from land) to `sea` metres (`[tolerance]`).
   Otherwise `sea_tolerance` applies all round. The unsimplified outline is
   the official outline used for test-place rules.
4. **Land taken out** (`without`). Features or already-built regions removed
   from the outline, such as Greenland from Canada and one neighbour's land
   where another region's border is newer (`ClockRegion::Norway`).
5. **Only where a time differs from the fallback** (`clip`). Cut to the part
   of the outline where the region's times differ from `[fallback]` in
   `clock-regions.toml`.
6. **Generated.** Written as Rust into `src/clock_regions/generated.rs`: the
   enum `ClockRegion`, a variant per region with its docs, the fallback, and
   each region's times and polygons, points to 1/100,000 of a degree (about
   1 m) as 32-bit integers, with each polygon's and region's bounds. Also
   writes the test places to `tests/data/clock-region-places.tsv`.

The official boundary and ruling sources for each region are in
`[sources]` and `[[rulings]]` in `clock-regions.toml`. Besides those, the tool
uses:

| Use | Source | Scale |
|---|---|---|
| Which edges are near a neighbour's land | Natural Earth, Admin 0 – Countries: <https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip> | 1:10,000,000 |
| Test places | GeoNames, populated places by country: <https://download.geonames.org/export/dump/>; GeoNames (<https://www.geonames.org>), CC BY 4.0 [^geonames] | gazetteer |

Natural Earth only chooses each edge's tolerance; none of its lines is in
the shapes.

[^geonames]: GeoNames, populated places by country,
    <https://download.geonames.org/export/dump/>, retrieved 20 December 2026.

## Checks

- The tool prints, for each region, its point count and how far its outline is
  from the official one, along land borders and anywhere.
- The test places are GeoNames' populated places within 5 km of an official
  border, or within 0.1° of 60° N (set in `[places]` in `clock-regions.toml`),
  each with its rule from the official, unsimplified borders. Places within
  30 m of a border (closer than the shapes are kept to) are left out, and so
  are places whose country in GeoNames disagrees with the official borders:
  errors in the gazetteer, such as rounded coordinates.
- `src/clock_regions/tests/borders.rs` checks each place's region, and its
  start of day and sunrise on three evenings.

## Adding a region

In this order:

1. **The rule.** Find the national Bahá’í rule and add it, with its
   sources, to the country's entry in `[[rulings]]` in
   `clock-regions.toml`.
2. **The data source.** Find the civil boundary, by the rules in
   ["Which boundary"](#which-boundary): the
   government and law that define it, and its official data. From the
   data's own documentation, find how far out to sea its outline reaches.
   Cite each in the ruling (`boundary` and `data` sources). Bring the
   source to Tom; a choice he makes goes beside the region in
   `clock-regions.toml`.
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
   variant; update `docs/clock-regions.md` where its text changes.
8. **Finish.** Run the tests, mark the item done in the roadmap, and
   commit.

## Updating a region

The regions are taken as right until someone shows one is wrong. Then, in
this order, as strictly as adding one:

1. **The problem.** Write down what is wrong and its source: a changed
   national Bahá’í rule, a changed civil boundary, a new edition of the
   data, or a mistake in the tool. Cite each source in the country's
   ruling. Bring it to Tom; a choice he makes goes beside the region in
   `clock-regions.toml`.
2. **The fix.** A newer official source or a fix to the tool (its
   `clock-regions.toml` or its code), under
   ["Which boundary"](#which-boundary); never a hand
   edit of the data or the shapes.
3. **Tests first.** Add the places that show the problem to
   `src/clock_regions/tests/borders.rs`, and watch them fail.
4. **The rest.** Steps 5–8 of "Adding a region".
