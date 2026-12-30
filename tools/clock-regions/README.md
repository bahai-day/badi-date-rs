# Clock regions

Builds badi-date's clock regions, `src/clock_regions/generated.rs`: the
enum `ClockRegion` with its docs, the times kept, and the shapes of the
regions where the Badí‘ day begins at a clock time, from national boundary
data. Also writes the places that test them,
`tests/data/clock-region-places.tsv`. The reasons, boundaries, method and
checks: [`docs/clock-regions.md`](../../docs/clock-regions.md).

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
[checks](../../docs/clock-regions.md#checks), and writes both files.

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

## Adding a region

In this order:

1. **The rule.** Find the national Bahá’í rule and add it, with its
   sources, to the country's entry in `[[rulings]]` in
   `clock-regions.toml`.
2. **The data source.** Find the civil boundary, by the rules in
   ["Which boundary"](../../docs/clock-regions.md#which-boundary): the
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
   ["Which boundary"](../../docs/clock-regions.md#which-boundary); never a hand
   edit of the data or the shapes.
3. **Tests first.** Add the places that show the problem to
   `src/clock_regions/tests/borders.rs`, and watch them fail.
4. **The rest.** Steps 5–8 of "Adding a region".
