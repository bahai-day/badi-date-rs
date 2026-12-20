# Clock regions

Builds badi-date's clock regions, `src/badi_date/clock_regions.bin`: the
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
600 MB with the GeoNames files, and takes about a minute after that.

## Sources

| Region | Source | Scale | License |
|---|---|---|---|
| Finland | National Land Survey of Finland (Maanmittauslaitos), municipal division 2026 (Kuntajako), layer `Valtakunta`, via the kartat.kapsi.fi mirror: https://kartat.kapsi.fi/files/kuntajako/kuntajako_10k/etrs89/gpkg/TietoaKuntajaosta_2026_10k.zip | 1:10,000 | CC BY 4.0 |
| Norway | Kartverket, Administrative enheter kommuner (municipalities), Geonorge dataset `041f1e6e-bdbc-4091-b48f-8a5990f3cc5b`, ordered through https://nedlasting.geonorge.no/api/order | official base data | CC BY 4.0 |
| (Alaska, to keep Canada's region off it) | US Census Bureau, TIGER/Line 2024, States: https://www2.census.gov/geo/tiger/TIGER2024/STATE/tl_2024_us_state.zip | full resolution | public domain |
| Canada | Natural Resources Canada, CanVec 1:1M, Administrative: https://ftp.maps.canada.ca/pub/nrcan_rncan/vector/canvec/shp/Admin/canvec_1M_CA_Admin_shp.zip | 1:1,000,000 | Open Government Licence – Canada |
| (which edges are near a neighbour's land) | Natural Earth, Admin 0 – Countries: https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip | 1:10,000,000 | public domain |
| (test places) | GeoNames, populated places by country: https://download.geonames.org/export/dump/ | gazetteer | CC BY 4.0 |

Credits the licenses ask for:

- Contains data from the National Land Survey of Finland (Maanmittauslaitos),
  Kuntajako 1:10 000, 2026 edition, downloaded 19 December 2026, CC BY 4.0.
- © Kartverket, Administrative enheter kommuner, CC BY 4.0.
- Contains information licensed under the Open Government Licence – Canada
  (Natural Resources Canada, CanVec).
- Test places: GeoNames (https://www.geonames.org), CC BY 4.0.

Natural Earth only chooses each edge's tolerance; none of its lines is in
the shapes.

## Method

1. **Outlines.** Finland's and Norway's municipalities reach out to the
   territorial-sea line; Alaska's state outline, to its state waters
   (3 nautical miles), kept to 20 m along its land borders. Canada's outline is
   its land, at 1:1,000,000 (within about 500 m), with 5 km of sea added
   around it and its lakes filled.
2. **Only national rules, only where they change a time.** A region is
   kept only where a national rule sets a clock time (sources in
   `docs/design.md`); Sweden and Alaska have none found and follow the
   fallback. Beyond 60° the fallback is 18:00 on the clock and sunrise
   06:00, the same as Norway's and Iceland's rule. So Norway is kept only
   south of 60.1° N, and Iceland (from 63° N) needs no shape. Canada is
   kept at and north of 60° N (its Assembly's words; the cut is 1 m south
   of 60°), without Greenland's land and without Alaska's outline as
   simplified here.
3. **Simplified, two ways.** Within 3 km of a neighbour's land, each edge is
   kept to 20 m of the official line; elsewhere it is at sea, kilometres
   from land, and kept to 500 m (Canada's to 2 km, inside its 5 km of sea).
   So no land or island is cut off, and land borders are exact to 20 m.
4. **Packed.** Points to 1/100,000 of a degree (about 1 m), each as the step
   from the one before, as zigzag varints (`pack` in `build.py`;
   `unpack` in `src/badi_date/clock_regions.rs`).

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

## Why not badiDate's polygons

badiDate's polygons (`src/clockLocations.ts`, commit 89baa49) are drawn
coarsely: its Finland has 235 points, up to 12.5 km from the official
border, leaving out 1,685 km² of Finland and its waters and taking in
1,135 km² outside. Of GeoNames' 330,078 populated places north of 50° N,
45 got a different start of day from them than from their country's or
county's rule: among them Tornio, Finland (20,932 people), on Sweden's 18:00,
and Högsäter, Sweden, at 59.9° N, on Norway's. The shapes built here differ
from the official borders for none of them, apart from gazetteer errors.
