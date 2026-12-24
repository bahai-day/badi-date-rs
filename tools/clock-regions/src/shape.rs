//! The geometry: outlines indexed for distance and containment, the
//! two-tolerance simplification, territorial sea, and the checks.

use std::f64::consts::FRAC_PI_2;
use std::iter::once;

use anyhow::{Result, bail};
use geo::algorithm::buffer::{BufferStyle, LineJoin};
use geo::bool_ops::FillRule;
use geo::orient::{Direction, Orient};
use geo::{
    BooleanOps, BoundingRect, Buffer, Coord, CoordsIter, Line, LineString, MultiPolygon, OpType,
    Point, Polygon, Rect, Simplify, unary_union,
};
use rayon::prelude::*;
use rstar::{AABB, PointDistance, RTree};

use crate::config::{Bounds, Tolerance};

/// The segments of some polygons' rings, indexed: how far a point is from
/// them, and whether the polygons hold it.
pub struct Outline {
    tree: RTree<Line>,
    east: f64,
}

impl Outline {
    pub fn new(polygons: &MultiPolygon) -> Self {
        let lines: Vec<Line> = rings(polygons)
            .flat_map(|r| r.lines())
            .filter(|l| l.start != l.end)
            .collect();
        let east = lines
            .iter()
            .map(|l| l.start.x.max(l.end.x))
            .fold(f64::NEG_INFINITY, f64::max);
        Self {
            tree: RTree::bulk_load(lines),
            east,
        }
    }

    /// How far `c` is from the nearest segment. (rstar 0.14's
    /// `nearest_neighbor` can miss the nearest segment; its iterator does
    /// not.)
    pub fn distance(&self, c: Coord) -> f64 {
        self.tree
            .nearest_neighbor_iter_with_distance_2(Point(c))
            .next()
            .map_or(f64::INFINITY, |(_, d)| d.sqrt())
    }

    /// Whether `c` is within `d` of a segment.
    pub fn within(&self, c: Coord, d: f64) -> bool {
        self.tree
            .locate_within_distance(Point(c), d * d)
            .next()
            .is_some()
    }

    /// Whether the polygons hold `c`, by the even-odd rule along a ray to
    /// the east.
    pub fn contains(&self, c: Coord) -> bool {
        if c.x > self.east {
            return false;
        }
        let ray = AABB::from_corners(Point(c), Point::new(self.east, c.y));
        self.tree
            .locate_in_envelope_intersecting(ray)
            .filter(|l| {
                (l.start.y > c.y) != (l.end.y > c.y)
                    && l.start.x + (c.y - l.start.y) * (l.end.x - l.start.x) / (l.end.y - l.start.y)
                        > c.x
            })
            .count()
            % 2
            == 1
    }

    /// Whether `c` is in the polygons or within `d` of them.
    pub fn near(&self, c: Coord, d: f64) -> bool {
        self.within(c, d) || self.contains(c)
    }
}

/// Every ring of the polygons, outer first.
pub fn rings(polygons: &MultiPolygon) -> impl Iterator<Item = &LineString> {
    polygons
        .iter()
        .flat_map(|p| once(p.exterior()).chain(p.interiors()))
}

/// The polygons repaired by the even-odd rule, as shapely's `make_valid`:
/// the overlay's output is valid.
pub fn make_valid(polygons: &MultiPolygon) -> MultiPolygon {
    polygons.boolean_op_with_fill_rule(&MultiPolygon::new(vec![]), OpType::Union, FillRule::EvenOdd)
}

/// The polygons joined into one outline.
pub fn join(polygons: Vec<MultiPolygon>) -> MultiPolygon {
    if let [one] = polygons.as_slice() {
        return make_valid(one);
    }
    let oriented: Vec<MultiPolygon> = polygons
        .iter()
        .map(|p| p.orient(Direction::Default))
        .collect();
    unary_union(&oriented)
}

/// Everything any polygon covers, overlaps and crossings included.
fn union(polygons: &MultiPolygon) -> MultiPolygon {
    polygons.boolean_op_with_fill_rule(&MultiPolygon::new(vec![]), OpType::Union, FillRule::NonZero)
}

pub fn rect(b: Bounds) -> Polygon {
    Rect::new(Coord { x: b[0], y: b[1] }, Coord { x: b[2], y: b[3] }).to_polygon()
}

pub fn clip(polygons: &MultiPolygon, b: Bounds) -> MultiPolygon {
    polygons.intersection(&rect(b))
}

/// A line kept to `tolerance` by Douglas–Peucker; its ends are kept.
fn simplify_line(line: &[Coord], tolerance: f64) -> Vec<Coord> {
    LineString::from(line.to_vec())
        .simplify_idx(tolerance)
        .into_iter()
        .map(|i| line[i])
        .collect()
}

/// A ring (open: its first point not repeated) kept to `tolerance`, at
/// least a triangle, as GEOS's topology-preserving simplifier keeps rings.
pub fn simplify_closed(open: &[Coord], tolerance: f64) -> Vec<Coord> {
    let mut closed = open.to_vec();
    closed.extend(open.first());
    let mut kept = simplify_line(&closed, tolerance);
    kept.pop();
    if kept.len() >= 3 || open.len() < 3 {
        return kept;
    }
    // Too thin for the tolerance: the point farthest from the first, and
    // the one farthest from the line through those two.
    let first = open[0];
    let far = (1..open.len())
        .max_by(|&a, &b| dist2(open[a], first).total_cmp(&dist2(open[b], first)))
        .unwrap_or(0);
    let line = Line::new(first, open[far]);
    let third = (1..open.len())
        .filter(|&i| i != far)
        .max_by(|&a, &b| {
            line.distance_2(&Point(open[a]))
                .total_cmp(&line.distance_2(&Point(open[b])))
        })
        .unwrap_or(0);
    let mut idx = [0, far, third];
    idx.sort_unstable();
    idx.iter().map(|&i| open[i]).collect()
}

fn dist2(a: Coord, b: Coord) -> f64 {
    (a.x - b.x).powi(2) + (a.y - b.y).powi(2)
}

/// A ring (open) kept to `border` where `near` is set and to `sea`
/// elsewhere. Each run of near or far points is simplified with its own
/// tolerance, from where the kind changes; each run ends at the next run's
/// first point, which is kept, so the runs join.
pub fn simplify_ring(open: &[Coord], near: &[bool], t: &Tolerance) -> Vec<Coord> {
    let tolerance = |near: bool| if near { t.border } else { t.sea };
    let n = open.len();
    if n == 0 || near.iter().all(|&k| k == near[0]) {
        return simplify_closed(open, tolerance(near.first().copied().unwrap_or(false)));
    }
    let start = (0..n)
        .find(|&i| near[i] != near[(i + n - 1) % n])
        .unwrap_or(0);
    let coords: Vec<Coord> = open[start..]
        .iter()
        .chain(&open[..start])
        .copied()
        .collect();
    let near: Vec<bool> = near[start..]
        .iter()
        .chain(&near[..start])
        .copied()
        .collect();
    let mut out = Vec::new();
    let mut run = 0;
    for i in 1..=n {
        if i == n || near[i] != near[run] {
            let mut piece = coords[run..i].to_vec();
            piece.push(coords[if i < n { i } else { 0 }]);
            let simple = simplify_line(&piece, tolerance(near[run]));
            out.extend_from_slice(&simple[..simple.len() - 1]);
            run = i;
        }
    }
    out
}

fn close(mut open: Vec<Coord>) -> LineString {
    open.extend(open.first().copied());
    LineString(open)
}

fn open(ring: &LineString) -> &[Coord] {
    &ring.0[..ring.0.len().saturating_sub(1)]
}

/// The region simplified, kept close to its outline near `foreign` land.
/// A ring left with fewer than three points is dropped, and a polygon
/// whose outer ring is dropped goes with its holes.
pub fn simplify(region: &MultiPolygon, foreign: &Outline, t: &Tolerance) -> Result<MultiPolygon> {
    let polygons: Vec<Polygon> = region
        .0
        .par_iter()
        .filter_map(|p| {
            let mut rings = once(p.exterior()).chain(p.interiors()).map(|ring| {
                let points = open(ring);
                let near: Vec<bool> = points
                    .par_iter()
                    .map(|&c| foreign.near(c, t.near))
                    .collect();
                simplify_ring(points, &near, t)
            });
            let exterior = rings.next().filter(|r| r.len() >= 3)?;
            Some(Polygon::new(
                close(exterior),
                rings.filter(|r| r.len() >= 3).map(close).collect(),
            ))
        })
        .collect();
    Ok(make_valid(&MultiPolygon(polygons)))
}

/// GEOS's buffer first drops coastline detail shallower than the distance
/// over this (`OffsetCurveBuilder::SIMPLIFY_FACTOR`); so does `with_sea`.
pub const BUFFER_DETAIL: f64 = 100.0;

/// Land with `sea` of sea around it, its lakes filled. Round corners at 16
/// segments a quarter circle, as GEOS's buffer. Lakes too wide for the
/// margin to fill are the country's too, so they are left out from the
/// start; each island is buffered on its own, its outline first kept to
/// `sea / BUFFER_DETAIL` (222 m for 12 nautical miles), and then all are
/// joined.
pub fn with_sea(land: &MultiPolygon, sea: f64) -> MultiPolygon {
    let buffered: Vec<Polygon> = land
        .0
        .par_iter()
        .flat_map_iter(|p| {
            let outline = simplify_closed(open(p.exterior()), sea / BUFFER_DETAIL);
            let style = BufferStyle::new(sea).line_join(LineJoin::Round(FRAC_PI_2 / 16.0));
            Polygon::new(close(outline), vec![])
                .buffer_with_style(style)
                .0
                .into_iter()
                .map(|p| Polygon::new(p.exterior().clone(), vec![]))
        })
        .collect();
    let joined = union(&MultiPolygon(buffered));
    // An island in a filled lake lies inside the land around it; the union
    // drops it.
    union(&MultiPolygon(
        joined
            .0
            .into_iter()
            .map(|p| Polygon::new(p.exterior().clone(), vec![]))
            .collect(),
    ))
}

/// Each ring kept to `tolerance`, at least a triangle; a polygon whose
/// outer ring is left with fewer than three points is dropped. The rings
/// are then joined.
pub fn simplify_to(polygons: &MultiPolygon, tolerance: f64) -> MultiPolygon {
    let simple: Vec<Polygon> = polygons
        .0
        .par_iter()
        .filter_map(|p| {
            let exterior = simplify_closed(open(p.exterior()), tolerance);
            (exterior.len() >= 3).then(|| {
                Polygon::new(
                    close(exterior),
                    p.interiors()
                        .iter()
                        .map(|r| simplify_closed(open(r), tolerance))
                        .filter(|r| r.len() >= 3)
                        .map(close)
                        .collect(),
                )
            })
        })
        .collect();
    union(&MultiPolygon(simple))
}

/// Each polygon on one side of the 180th meridian: a point on it, as −180
/// or 180, takes the polygon's side.
pub fn on_one_side(region: &MultiPolygon) -> Result<MultiPolygon> {
    region
        .iter()
        .map(|p| {
            let coords = &p.exterior().0;
            let east = coords.iter().filter(|c| c.x > 0.0).count() * 2 > coords.len();
            let side = if east { 180.0 } else { -180.0 };
            let snap = |ring: &LineString| {
                LineString(
                    ring.0
                        .iter()
                        .map(|&c| {
                            if (c.x.abs() - 180.0).abs() < 1e-6 {
                                Coord { x: side, ..c }
                            } else {
                                c
                            }
                        })
                        .collect(),
                )
            };
            let exterior = snap(p.exterior());
            let span = exterior
                .0
                .iter()
                .map(|c| c.x)
                .fold(f64::NEG_INFINITY, f64::max)
                - exterior.0.iter().map(|c| c.x).fold(f64::INFINITY, f64::min);
            if span > 180.0 {
                bail!(
                    "a polygon across the 180th meridian at {:?}",
                    exterior.0.first()
                );
            }
            Ok(Polygon::new(
                exterior,
                p.interiors().iter().map(snap).collect(),
            ))
        })
        .collect::<Result<Vec<_>>>()
        .map(MultiPolygon)
}

/// The farthest any point of `a`'s rings for which `only` holds is from
/// `b`'s rings (discrete, as GEOS's Hausdorff distance: vertices to
/// segments).
pub fn farthest(a: &MultiPolygon, b: &Outline, only: impl Fn(Coord) -> bool + Sync) -> f64 {
    let points: Vec<Coord> = rings(a).flat_map(|r| r.0.iter().copied()).collect();
    points
        .par_iter()
        .filter(|&&c| only(c))
        .map(|&c| b.distance(c))
        .reduce(|| 0.0, f64::max)
}

/// How far the simplified outline is from the official one: near the
/// neighbours' land, and anywhere (the larger of the two directions).
pub fn check(
    official: &MultiPolygon,
    simple: &MultiPolygon,
    foreign: &Outline,
    near: f64,
) -> (f64, f64) {
    let (o, s) = (Outline::new(official), Outline::new(simple));
    let close = |c: Coord| foreign.near(c, near);
    let border = farthest(official, &s, close).max(farthest(simple, &o, close));
    let anywhere = farthest(official, &s, |_| true).max(farthest(simple, &o, |_| true));
    (border, anywhere)
}

/// Points, closing points included (as shapely counts them).
pub fn points(polygons: &MultiPolygon) -> usize {
    polygons.coords_count()
}

/// West, south, east and north of the polygons.
pub fn bounds(polygons: &MultiPolygon) -> Option<Bounds> {
    polygons
        .bounding_rect()
        .map(|r| [r.min().x, r.min().y, r.max().x, r.max().y])
}
