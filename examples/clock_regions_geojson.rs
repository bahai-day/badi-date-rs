//! Every clock region as GeoJSON, a geographic data format based on JavaScript
//! Object Notation (JSON), to draw on a map: Web WorldWind, Leaflet,
//! OpenLayers or any other that reads GeoJSON.
//!
//! ```sh
//! cargo run --example clock_regions_geojson > clock-regions.geojson
//! ```
//!
//! Each region is one feature: a MultiPolygon of its polygons, with its
//! name and its bounds as the feature's bbox. GeoJSON writes each point
//! longitude first, and a bbox as west, south, east, north.

use badi_date::{ClockRegion, Coordinates};
use serde_json::json;

/// A point as GeoJSON writes it: `[longitude, latitude]`.
fn geojson(point: Coordinates) -> [f64; 2] {
    [point.longitude(), point.latitude()]
}

fn main() {
    let features: Vec<_> = ClockRegion::ALL
        .iter()
        .map(|region| {
            let polygons: Vec<_> = region
                .polygons()
                .into_iter()
                .map(|ring| vec![ring.into_iter().map(geojson).collect::<Vec<_>>()])
                .collect();
            let [south_west, north_east] = region.bounds();
            json!({
                "type": "Feature",
                "bbox": [
                    south_west.longitude(),
                    south_west.latitude(),
                    north_east.longitude(),
                    north_east.latitude(),
                ],
                "properties": { "name": format!("{region:?}") },
                "geometry": { "type": "MultiPolygon", "coordinates": polygons },
            })
        })
        .collect();
    let collection = json!({ "type": "FeatureCollection", "features": features });
    println!("{collection}");
}
