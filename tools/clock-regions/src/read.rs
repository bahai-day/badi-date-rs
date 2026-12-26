//! Reads the selected features of a source file as polygons: GeoPackage,
//! shapefile, GeoJSON or GML, by the file's extension.

use std::path::Path;

use anyhow::{Context, Result, bail};
use geo::{BoundingRect, Coord, Geometry, LineString, MultiPolygon, Polygon};
use geo_traits::to_geo::ToGeoGeometry;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::config::Select;

/// The polygons of the features `select` names. Where the file names its
/// CRS, it must be `crs`.
pub fn read(path: &Path, select: &Select, crs: &str) -> Result<Vec<MultiPolygon>> {
    let wanted = |value: Option<&str>| match (&select.is, value) {
        (None, _) => true,
        (Some(is), Some(value)) => is == value,
        (Some(_), None) => false,
    };
    let features = features(path, select, crs, &wanted)?
        .into_iter()
        .filter(|polygons| match select.reaches_north_of {
            Some(north) => polygons.bounding_rect().is_some_and(|r| r.max().y > north),
            None => true,
        })
        .collect::<Vec<_>>();
    if features.is_empty() {
        bail!("{}: no features match {select:?}", path.display());
    }
    Ok(features)
}

/// The polygons of the features whose `select.field` (if any) is `wanted`,
/// in `select.layer` (if any).
pub fn features(
    path: &Path,
    select: &Select,
    crs: &str,
    wanted: &(dyn Fn(Option<&str>) -> bool + Sync),
) -> Result<Vec<MultiPolygon>> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
    {
        "gpkg" => gpkg(path, select, crs),
        "shp" => shp(path, select, crs, wanted),
        "geojson" => geojson(path, select, wanted),
        "gml" => gml(path, select, crs, wanted),
        _ => bail!("{}: unknown format", path.display()),
    }
}

fn polygons(geometry: Geometry) -> Result<MultiPolygon> {
    match geometry {
        Geometry::Polygon(p) => Ok(MultiPolygon::new(vec![p])),
        Geometry::MultiPolygon(m) => Ok(m),
        Geometry::GeometryCollection(c) => Ok(MultiPolygon::new(
            c.into_iter()
                .map(polygons)
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect(),
        )),
        other => bail!("not polygons: {other:?}"),
    }
}

/// A GeoPackage layer; `field` and `is` are not used.
fn gpkg(path: &Path, select: &Select, crs: &str) -> Result<Vec<MultiPolygon>> {
    let layer = select
        .layer
        .as_deref()
        .context("a GeoPackage needs a layer")?;
    let db =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let (column, srs): (String, i64) = db
        .query_row(
            "SELECT column_name, srs_id FROM gpkg_geometry_columns WHERE table_name = ?1",
            [layer],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .with_context(|| format!("{}: no layer {layer}", path.display()))?;
    if crs != format!("EPSG:{srs}") {
        bail!(
            "{}: layer {layer} is in EPSG:{srs}, not {crs}",
            path.display()
        );
    }
    let mut statement = db.prepare(&format!("SELECT \"{column}\" FROM \"{layer}\""))?;
    let blobs = statement.query_map([], |row| row.get::<_, Vec<u8>>(0))?;
    blobs
        .map(|blob| {
            let blob = blob?;
            // GeoPackage binary: "GP", version, flags, srs_id, envelope, WKB.
            if blob.get(..2) != Some(b"GP") {
                bail!("{}: not a GeoPackage geometry", path.display());
            }
            let envelope = match (blob[3] >> 1) & 0b111 {
                0 => 0,
                1 => 32,
                2 | 3 => 48,
                4 => 64,
                e => bail!("{}: envelope type {e}", path.display()),
            };
            let wkb =
                wkb::reader::read_wkb(&blob[8 + envelope..]).map_err(|e| anyhow::anyhow!("{e}"))?;
            polygons(wkb.to_geometry())
        })
        .collect()
}

/// A shapefile; its `.prj` must name the datum of `crs`.
fn shp(
    path: &Path,
    select: &Select,
    crs: &str,
    wanted: impl Fn(Option<&str>) -> bool,
) -> Result<Vec<MultiPolygon>> {
    let prj = std::fs::read_to_string(path.with_extension("prj")).unwrap_or_default();
    let datum = match crs {
        "EPSG:4326" => "D_WGS_1984",
        "EPSG:4269" => "D_North_American_1983\"",
        "EPSG:4617" => "D_North_American_1983_CSRS",
        _ => bail!("{}: no datum known for {crs}", path.display()),
    };
    if !prj.contains(datum) {
        bail!("{}: its .prj is not {crs}: {prj}", path.display());
    }
    let mut reader = shapefile::Reader::from_path(path)?;
    let mut out = Vec::new();
    for item in reader.iter_shapes_and_records() {
        let (shape, record) = item?;
        let value = select.field.as_ref().map(|field| match record.get(field) {
            Some(shapefile::dbase::FieldValue::Character(Some(s))) => Some(s.trim().to_string()),
            _ => None,
        });
        if let Some(value) = value
            && !wanted(value.as_deref())
        {
            continue;
        }
        out.push(polygons(Geometry::try_from(shape)?)?);
    }
    Ok(out)
}

/// A GeoJSON feature collection (with or without a byte-order mark). Its
/// boundary lines, if any, are one feature: the areas they close
/// ([`close_rings`]), by the even-odd rule.
fn geojson(
    path: &Path,
    select: &Select,
    wanted: impl Fn(Option<&str>) -> bool,
) -> Result<Vec<MultiPolygon>> {
    let text = std::fs::read_to_string(path)?;
    let collection: geojson::FeatureCollection = text.trim_start_matches('\u{feff}').parse()?;
    let mut out = Vec::new();
    let mut lines = Vec::new();
    for feature in collection.features {
        if let Some(field) = &select.field
            && !wanted(feature.property(field).and_then(|v| v.as_str()))
        {
            continue;
        }
        let geometry = feature.geometry.context("a feature with no geometry")?;
        match Geometry::try_from(&geometry.value)? {
            Geometry::LineString(line) => lines.push(line.0),
            Geometry::MultiLineString(many) => lines.extend(many.0.into_iter().map(|l| l.0)),
            other => out.push(polygons(other)?),
        }
    }
    if !lines.is_empty() {
        let areas = close_rings(lines)?
            .into_iter()
            .map(|ring| Polygon::new(ring, vec![]))
            .collect();
        out.push(crate::shape::make_valid(&MultiPolygon(areas)));
    }
    Ok(out)
}

/// A GML file of features named `layer`, with polygons in `posList`s and
/// fields as the text of their leaf elements, by local name. Each feature's
/// coordinates are parsed only if it is selected.
fn gml(
    path: &Path,
    select: &Select,
    crs: &str,
    wanted: impl Fn(Option<&str>) -> bool,
) -> Result<Vec<MultiPolygon>> {
    let layer = select
        .layer
        .as_deref()
        .context("a GML file needs a layer")?;
    let code = crs
        .strip_prefix("EPSG:")
        .context("a GML CRS must be EPSG")?;
    let mut reader = Reader::from_file(path)?;
    let mut buf = Vec::new();
    let mut out = Vec::new();
    // The feature being read: its field, and its patches, each a list of
    // rings (exterior first), each ring its pieces as raw posList text.
    let mut in_feature = false;
    let mut in_ring = false;
    let mut value: Option<String> = None;
    let mut patches: Vec<Vec<Vec<String>>> = Vec::new();
    let mut element = String::new();
    let mut text = String::new();
    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                if name == layer {
                    in_feature = true;
                    value = None;
                    patches.clear();
                } else if in_feature && (name == "PolygonPatch" || name == "Polygon") {
                    patches.push(Vec::new());
                } else if in_feature && (name == "exterior" || name == "interior") {
                    patches
                        .last_mut()
                        .context("a ring outside a polygon")?
                        .push(Vec::new());
                    in_ring = true;
                }
                if let Some(srs) = e.try_get_attribute("srsName")?
                    && !srs.value.ends_with(&format!(":{code}"))
                {
                    bail!("{}: {} is not {crs}", path.display(), srs.value);
                }
                element = name;
                text.clear();
            }
            Event::Text(t) => text.push_str(&t),
            Event::GeneralRef(r) => text.push_str(match r.as_ref() {
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                "apos" => "'",
                _ => "",
            }),
            Event::End(e) => {
                let name = e.local_name();
                if name.as_ref() == "exterior" || name.as_ref() == "interior" {
                    in_ring = false;
                }
                if in_feature && name.as_ref() == element {
                    if element == "posList" {
                        let rings = patches.last_mut().context("a posList outside a polygon")?;
                        let piece = std::mem::take(&mut text);
                        match rings.last_mut() {
                            Some(ring) if in_ring => ring.push(piece),
                            _ => rings.push(vec![piece]),
                        }
                    } else if select.field.as_deref() == Some(element.as_str()) && value.is_none() {
                        value = Some(text.trim().to_string());
                    }
                }
                element.clear();
                if name.as_ref() == layer {
                    in_feature = false;
                    if select.field.is_none() || wanted(value.as_deref()) {
                        out.push(MultiPolygon::new(
                            patches
                                .iter()
                                .map(|rings| pos_polygon(rings))
                                .collect::<Result<_>>()?,
                        ));
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

/// The points of one posList text.
fn pos_list(text: &str) -> Result<Vec<Coord>> {
    let numbers = text
        .split_ascii_whitespace()
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    if !numbers.len().is_multiple_of(2) {
        bail!("a posList with an odd count");
    }
    Ok(numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[x, y]| Coord { x, y })
        .collect())
}

/// Boundary pieces joined end to end into closed rings, in any order and
/// either direction, as GML and line data may store the lines a boundary
/// is made of. A piece that leaves a ring open is an error.
pub fn close_rings(mut pieces: Vec<Vec<Coord>>) -> Result<Vec<LineString>> {
    pieces.reverse();
    let mut rings = Vec::new();
    while let Some(mut ring) = pieces.pop() {
        while let (Some(&first), Some(&end)) = (ring.first(), ring.last())
            && (first != end || ring.len() < 2)
        {
            let at = pieces
                .iter()
                .rposition(|p| p.first() == Some(&end) || p.last() == Some(&end))
                .with_context(|| format!("a boundary that does not close at {end:?}"))?;
            let mut next = pieces.remove(at);
            if next.first() != Some(&end) {
                next.reverse();
            }
            ring.extend(next.into_iter().skip(1));
        }
        rings.push(LineString(ring));
    }
    Ok(rings)
}

/// One ring from its pieces ([`close_rings`]).
fn ring(pieces: &[String]) -> Result<LineString> {
    let pieces = pieces
        .iter()
        .map(|text| pos_list(text))
        .collect::<Result<Vec<_>>>()?;
    let mut rings = close_rings(pieces)?;
    match (rings.pop(), rings.is_empty()) {
        (Some(ring), true) => Ok(ring),
        _ => bail!("a GML ring that is not one closed ring"),
    }
}

/// A polygon from its rings' pieces, exterior first.
fn pos_polygon(rings: &[Vec<String>]) -> Result<Polygon> {
    let mut rings = rings.iter().map(|pieces| ring(pieces));
    let exterior = rings.next().context("a polygon with no rings")??;
    Ok(Polygon::new(exterior, rings.collect::<Result<_>>()?))
}
