# Tips: clock-regions tool

- **rstar 0.14 `nearest_neighbor` misses on line segments:** on a
  bulk-loaded tree of `geo::Line`s it returns a farther segment for about 1
  query in 300 (a 30,000-step random walk; Finland's border). Its
  `nearest_neighbor_iter_with_distance_2` is right. Test:
  `outline_distance_is_the_nearest` in `tests/tool.rs`.
- **proj4rs 0.3:** geographic coordinates go in and come out in radians.
  It shifts datums only when both ends name one (`+datum=` or
  `+towgs84=`); with `+ellps=` alone, OSGB36 lands about 120 m off.
- **geo 0.34 `buffer`:** its cost grows with the points within the buffer
  distance; a detailed coastline at 22 km runs for minutes. GEOS first
  drops detail shallower than distance / 100 (`SIMPLIFY_FACTOR` in
  `src/operation/buffer/OffsetCurveBuilder.cpp`, libgeos on GitHub).
  `BufferStyle` is not `Sync`; build one per thread.
- **geo 0.34 validity:** `is_valid` (relate) takes minutes on a country
  outline. An even-odd union with nothing
  (`boolean_op_with_fill_rule(.., OpType::Union, FillRule::EvenOdd)`)
  repairs by the same rule as shapely's `make_valid` in a fraction of a
  second; the overlay's output is valid.
- **quick-xml 0.43:** names and text are `&str`, not bytes;
  `Event::GeneralRef` carries entities such as `&amp;` apart from the text.
- **Geonorge datasets:** the formats and projections a dataset can be
  ordered in: `https://nedlasting.geonorge.no/api/codelists/format/UUID`
  and `.../projection/UUID`; its description: `kartkatalog.geonorge.no/api/search?text=...`
  (`Abstract`). Norges maritime grenser has no GeoJSON; its GML builds
  each ring from boundary pieces (`curveMember`), some stored backwards.
- **Which border with Finland a Norwegian file has:** go by the line, not the
  file's date (N50 dates the old line 2026). The border of 2002 passes
  69.6580° N, 25.9009° E, in the Tana river; the border of 2025 is 476 m from
  that point. In Norges maritime grenser, `datafangstdato` on the `Riksgrense`
  lines is the survey's date.
- **pyproj's reference values:** `uv run --with pyproj python -I` with
  `Transformer.from_crs(a, b, always_xy=True)`; `CRS(code).to_proj4()`
  gives the PROJ string.
