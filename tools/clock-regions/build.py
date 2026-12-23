# /// script
# requires-python = ">=3.11"
# dependencies = ["shapely==2.1.*", "pyproj==3.7.*", "pyogrio==0.11.*", "numpy==2.*"]
# ///
"""Builds badi-date's clock regions (src/clock_regions.bin) from
national boundary data, and the places that test them
(tests/data/clock-region-places.tsv). Sources, licenses and the method:
README.md.

    uv run build.py
"""

import glob, io, json, os, sys, urllib.request, zipfile

import numpy as np
import pyogrio.raw
import shapely
from pyproj import Transformer
from shapely.geometry import LinearRing, LineString, MultiPolygon, Polygon, box

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.join(HERE, "data")
OUTPUT = os.path.join(HERE, "../../src/clock_regions.bin")
PLACES = os.path.join(HERE, "../../tests/data/clock-region-places.tsv")

# Tolerances, in metres: within NEAR of a neighbour's land the outline is
# kept to BORDER; elsewhere it is at sea, kilometres from land, and kept to SEA.
NEAR, BORDER, SEA = 3_000, 20, 500
# Canada's outline is its land (1:1,000,000, so within about 500 m), with
# its territorial sea, 12 nautical miles of 1,852 m (Oceans Act, section 4),
# kept to CANADA_SEA_TOLERANCE.
CANADA_SEA, CANADA_SEA_TOLERANCE = 12 * 1_852, 2_000

SOURCES = {
    "fi": ("https://kartat.kapsi.fi/files/kuntajako/kuntajako_10k/etrs89/gpkg/TietoaKuntajaosta_2026_10k.zip",
           "SuomenHallinnollisetKuntajakopohjaisetAluejaot_2026_10k.gpkg"),
    "us": ("https://www2.census.gov/geo/tiger/TIGER2024/STATE/tl_2024_us_state.zip", "tl_2024_us_state.shp"),
    "ca": ("https://ftp.maps.canada.ca/pub/nrcan_rncan/vector/canvec/shp/Admin/canvec_1M_CA_Admin_shp.zip",
           "canvec_1M_CA_Admin/geo_political_region_2.shp"),
    "ne": ("https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip",
           "ne_10m_admin_0_countries.shp"),
    # Ordnance Survey's download API sends the file from a redirect.
    "uk": ("https://api.os.uk/downloads/v1/products/BoundaryLine/downloads?area=GB&format=GML&subformat=3&redirect",
           "INSPIRE_AdministrativeUnit.gml"),
}
NORWAY = "041f1e6e-bdbc-4091-b48f-8a5990f3cc5b"  # Kartverket, Administrative enheter kommuner


def fetch(key):
    """The path of a source file, downloaded and unzipped if missing."""
    folder = os.path.join(DATA, key)
    if key == "no":
        path = os.path.join(folder, "Basisdata_0000_Norge_4258_Kommuner_GeoJSON.geojson")
        if not os.path.exists(path):
            order = {"email": "", "orderLines": [{"metadataUuid": NORWAY,
                     "areas": [{"code": "0000", "type": "landsdekkende", "name": "Hele landet"}],
                     "projections": [{"code": "4258"}], "formats": [{"name": "GeoJSON "}]}]}
            request = urllib.request.Request("https://nedlasting.geonorge.no/api/order",
                                             json.dumps(order).encode(), {"Content-Type": "application/json"})
            url = json.load(urllib.request.urlopen(request))["files"][0]["downloadUrl"]
            unzip(url, folder)
        return path
    url, name = SOURCES[key]
    # `name` may be a pattern, found anywhere in the unzipped folder.
    pattern = os.path.join(folder, "**", name)
    if not glob.glob(pattern, recursive=True):
        unzip(url, folder)
    paths = glob.glob(pattern, recursive=True)
    if len(paths) != 1:
        raise SystemExit(f"{key}: {len(paths)} files match {name}: {paths}")
    return paths[0]


def unzip(url, folder):
    print("downloading", url, file=sys.stderr)
    os.makedirs(folder, exist_ok=True)
    zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(url).read())).extractall(folder)


def read(path, layer=None, where=None):
    """The geometries in a file, with their fields, as (geometry, fields)."""
    meta, _, wkb, fields = pyogrio.raw.read(path, layer=layer, where=where)
    names = list(meta["fields"])
    rows = [dict(zip(names, values)) for values in zip(*fields)] if fields else [{}] * len(wkb)
    return [(shapely.from_wkb(w), row) for w, row in zip(wkb, rows)], meta["crs"]


def project(geometry, source, target):
    transformer = Transformer.from_crs(source, target, always_xy=True)
    return shapely.transform(geometry, lambda xy: np.column_stack(transformer.transform(xy[:, 0], xy[:, 1])))


def simplify_ring(coords, near):
    """A ring simplified to BORDER where `near` is set and SEA elsewhere."""
    coords = np.asarray(coords)[:-1]
    if near.all() or not near.any():
        tolerance = BORDER if near.all() else SEA
        return list(shapely.simplify(LinearRing(coords), tolerance).coords)[:-1]
    # Start where the kind changes, then simplify each run with its own
    # tolerance; the ends of each run are kept, so the runs join.
    start = int(np.argmax(near != np.roll(near, 1)))
    coords, near = np.roll(coords, -start, axis=0), np.roll(near, -start)
    out, run = [], 0
    for i in range(1, len(coords) + 1):
        if i == len(coords) or near[i] != near[run]:
            end = min(i, len(coords) - 1) if i < len(coords) else 0
            piece = np.vstack([coords[run:i], coords[end:end + 1]])
            simple = shapely.simplify(LineString(piece), BORDER if near[run] else SEA)
            out.extend(list(simple.coords)[:-1])
            run = i
    return out


def simplify(region, foreign):
    """The region simplified, keeping close to its outline near `foreign`."""
    polygons = []
    for polygon in getattr(region, "geoms", [region]):
        rings = []
        for ring in [polygon.exterior, *polygon.interiors]:
            near = shapely.dwithin(shapely.points(np.asarray(ring.coords)[:-1]), foreign, NEAR)
            near = np.append(near, near[0])
            rings.append(simplify_ring(ring.coords, near))
        rings = [r for r in rings if len(r) >= 3]
        if rings:
            polygons.append(Polygon(rings[0], rings[1:]))
    return shapely.make_valid(MultiPolygon(polygons))


def check(name, official, simple, foreign):
    """How far the simplified outline is from the official one, near the
    neighbours' land and at sea."""
    near = shapely.buffer(foreign, NEAR)
    border = shapely.hausdorff_distance(shapely.intersection(official.boundary, near),
                                        shapely.intersection(simple.boundary, near)) if official.boundary.intersects(near) else 0
    print(f"{name}: {shapely.get_num_coordinates(simple)} points; within {border:.0f} m along land borders, "
          f"{shapely.hausdorff_distance(official.boundary, simple.boundary):.0f} m anywhere", file=sys.stderr)


def countries(*codes):
    geometries, crs = read(fetch("ne"))
    return shapely.union_all([g for g, row in geometries if row["ADM0_A3"] in codes]), crs


def finland():
    geometries, crs = read(fetch("fi"), layer="Valtakunta")
    official = shapely.make_valid(geometries[0][0])
    foreign, ne_crs = countries("SWE", "NOR", "RUS", "EST")
    foreign = project(foreign, ne_crs, crs)
    simple = simplify(official, foreign)
    check("Finland", official, simple, foreign)
    return project(simple, crs, 4326), (official, crs)


def norway():
    """Norway south of 60.1° N: further north, 18:00 is the same as the
    fallback beyond 60°."""
    with open(fetch("no"), encoding="utf-8-sig") as f:
        features = json.load(f)["features"]
    municipalities = [shapely.geometry.shape(f["geometry"]) for f in features
                      if f["properties"].get("objtype") == "Kommune"]
    official = shapely.intersection(shapely.union_all(municipalities), box(0, 50, 40, 60.1))
    metric = "EPSG:25832"
    official = shapely.make_valid(project(official, 4258, metric))
    foreign, ne_crs = countries("SWE", "DNK")
    foreign = project(foreign, ne_crs, metric)
    simple = simplify(official, foreign)
    check("Norway", official, simple, foreign)
    return project(simple, metric, 4326), (official, metric)


def alaska():
    geometries, crs = read(fetch("us"))
    official = shapely.make_valid([g for g, row in geometries if row["STUSPS"] == "AK"][0])
    metric = "EPSG:3338"
    official = project(official, crs, metric)
    foreign, ne_crs = countries("CAN", "RUS")
    foreign = project(foreign, ne_crs, metric)
    simple = simplify(official, foreign)
    check("Alaska", official, simple, foreign)
    return simple, metric, official


def with_sea(land, sea, tolerance):
    """An outline of land only, with `sea` metres of sea around it, its
    lakes filled, kept to `tolerance`. In a metric projection."""
    land = shapely.buffer(land, sea)
    # Lakes too wide for the margin to fill are the country's too.
    land = shapely.union_all([Polygon(p.exterior) for p in getattr(land, "geoms", [land])])
    return shapely.simplify(land, tolerance)


# Boundary-Line's administrative units (in its GML download, INSPIRE's
# AdministrativeUnit), the field with each one's name, and Shetland's name.
UK_LAYER, UK_NAME_FIELD, SHETLAND = "AdministrativeUnit", "text", "Shetland Islands"
# The United Kingdom's territorial sea: 12 nautical miles of 1,852 m
# (Territorial Sea Act 1987, section 1).
UK_TERRITORIAL_SEA = 12 * 1_852


def shetland():
    """Shetland north of 59.9° N, where the United Kingdom keeps the real
    sun beyond 60°: its land from Boundary-Line (to mean low water springs),
    with the territorial sea, measured from that land and kept to SEA.
    Further south sunset is the same without a region."""
    path = fetch("uk")
    layers = [name for name, _ in pyogrio.list_layers(path)]
    if UK_LAYER not in layers:
        raise SystemExit(f"uk: no layer {UK_LAYER} in {path}: {layers}")
    geometries, crs = read(path, layer=UK_LAYER)
    land = [g for g, row in geometries if row.get(UK_NAME_FIELD) == SHETLAND]
    if not land:
        raise SystemExit(f"uk: no {SHETLAND} in {UK_LAYER}; fields: {list(geometries[0][1])}")
    metric = "EPSG:27700"
    region = with_sea(project(shapely.union_all(land), crs, metric), UK_TERRITORIAL_SEA, SEA)
    region = shapely.make_valid(project(region, metric, 4326))
    region = shapely.intersection(region, box(-10, 59.9, 5, 62))
    print(f"United Kingdom: {shapely.get_num_coordinates(region)} points", file=sys.stderr)
    return region


def canada(alaska):
    """Canada at and north of 60° N: its land and territorial sea, without Alaska (its
    outline as built here, so the two meet exactly) or Greenland."""
    geometries, crs = read(fetch("ca"))
    land = shapely.union_all([g for g, row in geometries if row["ctry_en"] == "Canada" and g.bounds[3] > 59.5])
    greenland = shapely.union_all([g for g, row in geometries if row["ctry_en"] == "Denmark"])
    metric = "EPSG:3978"
    land = with_sea(project(land, crs, metric), CANADA_SEA, CANADA_SEA_TOLERANCE)
    land = shapely.difference(land, project(greenland, crs, metric))
    # Only Alaska east of 150° W is near Canada.
    alaska_east = shapely.intersection(alaska, box(-150, 50, -120, 75))
    land = shapely.difference(land, project(alaska_east, 4326, metric))
    land = shapely.make_valid(project(land, metric, 4326))
    # "At and north of 60 degrees latitude": to 1/100,000° (about 1 m) south
    # of it, so 60° itself is inside. West of the 141st meridian, where the
    # Yukon–Alaska land border runs, the sea is the United States' by both
    # countries' positions on the Beaufort Sea; east of it they disagree,
    # and the region follows Canada's line, the meridian (DECISIONS.md,
    # "Regions follow the civil boundary"). Canada's land north of 60° lies
    # wholly east of it.
    region = shapely.intersection(land, box(-141, 60 - 1e-5, 0, 90))
    print(f"Canada: {shapely.get_num_coordinates(region)} points", file=sys.stderr)
    return region


def rings(region):
    """[polygon, …], each [[longitude, latitude], …] to 5 decimals (about
    1 m), outer ring only."""
    out = []
    for polygon in getattr(region, "geoms", [region]):
        if polygon.geom_type != "Polygon" or polygon.is_empty:
            continue
        if polygon.interiors:
            raise SystemExit(f"a polygon with holes at {polygon.representative_point()}")
        out.append([[round(x, 5), round(y, 5)] for x, y in polygon.exterior.coords[:-1]])
    return out


def on_one_side(region):
    """Each polygon on one side of the 180th meridian: a point on it that
    came back from the projection as −180 or 180 takes the polygon's side."""
    polygons = []
    for polygon in getattr(region, "geoms", [region]):
        if polygon.interiors:
            raise SystemExit(f"a polygon with holes at {polygon.representative_point()}")
        coords = np.asarray(polygon.exterior.coords)
        east = np.sum(coords[:, 0] > 0) > len(coords) / 2
        edge = np.abs(np.abs(coords[:, 0]) - 180) < 1e-6
        coords[edge, 0] = 180.0 if east else -180.0
        if np.ptp(coords[:, 0]) > 180:
            raise SystemExit(f"a polygon across the 180th meridian at {coords[0]}")
        polygons.append(Polygon(coords))
    return MultiPolygon(polygons)


def varint(n):
    """`n` zigzag-encoded, 7 bits a byte, low bits first."""
    n = n << 1 if n >= 0 else ((-n) << 1) - 1
    out = bytearray()
    while n >= 0x80:
        out.append(n & 0x7F | 0x80)
        n >>= 7
    out.append(n)
    return out


def pack(regions):
    """The packed file the crate reads (`clock_regions.rs`): for each region,
    its name's length and name (UTF-8), its number of polygons, and each
    polygon as its number of points and each point as the step from the one
    before (from 0, 0) in longitude and latitude, in 1/100,000 of a degree."""
    out = bytearray()
    for name, region in regions.items():
        polygons = rings(region)
        out += bytes([len(name.encode())]) + name.encode() + varint(len(polygons))
        for polygon in polygons:
            out += varint(len(polygon))
            x0 = y0 = 0
            for lon, lat in polygon:
                x, y = round(lon * 1e5), round(lat * 1e5)
                out += varint(x - x0) + varint(y - y0)
                x0, y0 = x, y
    return bytes(out)


GEONAMES = ["FI", "AX", "SE", "NO", "RU", "EE", "US", "CA", "GB"]


def places(officials):
    """GeoNames' populated places within 5 km of an official border, or
    within 0.1° of 60° N, each with its rule from the official, unsimplified
    borders. Left out: places within 30 m of a border (closer than the
    shapes are kept to), and places whose country disagrees with the
    official borders (errors in the gazetteer)."""
    rows = []
    for code in GEONAMES:
        folder = os.path.join(DATA, "geonames")
        path = os.path.join(folder, f"{code}.txt")
        if not os.path.exists(path):
            unzip(f"https://download.geonames.org/export/dump/{code}.zip", folder)
        with open(path, encoding="utf-8") as f:
            for line in f:
                c = line.rstrip("\n").split("\t")
                lat, lon = float(c[4]), float(c[5])
                if c[6] != "P" or lat < 50 or not c[17] or (code == "US" and c[10] != "AK"):
                    continue
                rows.append((c[1], c[8], lat, lon, c[17]))
    lat = np.array([r[2] for r in rows])
    lon = np.array([r[3] for r in rows])
    inside, distance = {}, np.full(len(rows), np.inf)
    for name, (official, crs) in officials.items():
        x, y = Transformer.from_crs(4326, crs, always_xy=True).transform(lon, lat)
        points = shapely.points(x, y)
        shapely.prepare(official)
        inside[name] = shapely.contains(official, points)
        distance = np.minimum(distance, shapely.distance(official.boundary, points))
    out = []
    for i, (name, country, la, lo, tz) in enumerate(rows):
        if not (distance[i] < 5_000 or 59.9 <= la <= 60.1) or distance[i] < 30:
            continue
        expected = {"USA": {"US"}, "Finland": {"FI", "AX"}, "Norway": {"NO"}}
        if any(inside[r][i] != (country in expected[r] and (r != "Norway" or la < 60.1)) for r in expected):
            continue
        if country == "CA" and la >= 60:
            rule = "Canada"
        elif country == "GB":
            rule = "Sunset"
        elif inside["Finland"][i]:
            rule = "Finland"
        elif inside["Norway"][i] or la > 60:
            rule = "Clock"
        else:
            rule = "Sunset"
        out.append(f"{name}\t{country}\t{la}\t{lo}\t{tz}\t{rule}")
    return out


def main():
    uk = shetland()
    # Alaska has no national rule found, so no region; its outline only
    # keeps Canada's off Alaskan land.
    alaska_metric, metric, alaska_official = alaska()
    usa = on_one_side(project(alaska_metric, metric, 4326))
    finland_simple, finland_official = finland()
    norway_simple, norway_official = norway()
    regions = {
        "Finland": finland_simple,
        "Norway": norway_simple,
        "Canada": canada(usa),
        "United Kingdom": uk,
    }
    with open(OUTPUT, "wb") as out:
        out.write(pack(regions))
    print("wrote", OUTPUT, os.path.getsize(OUTPUT) // 1000, "KB", file=sys.stderr)
    lines = places({"USA": (alaska_official, metric), "Finland": finland_official, "Norway": norway_official})
    with open(PLACES, "w") as out:
        out.write("# Populated places near the clock regions' borders, from GeoNames (CC BY 4.0,\n"
                  "# https://www.geonames.org), each with its rule from the official borders; built by\n"
                  "# tools/clock-regions (README.md there).\n")
        out.write("name\tcountry\tlatitude\tlongitude\ttime_zone\trule\n")
        out.write("\n".join(lines) + "\n")
    print("wrote", PLACES, len(lines), "places", file=sys.stderr)


main()
