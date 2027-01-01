//! The tool's parts on small, made-up shapes whose answers are known by
//! hand, by formula, or from pyproj (PROJ, a separate implementation).

use std::{assert_matches, path::Path};

use clock_regions::config::{
    Bounds, Clock, Config, Fallback, Minutes, Places, Region, Rule, Ruling, Select, Source,
    SunTimes, SunWord, Tolerance,
};
use clock_regions::places::{self, Official};
use clock_regions::project::Crs;
use clock_regions::read::read;
use clock_regions::shape::{self, Outline};
use clock_regions::{docs, fetch, generate, region};
use geo::{Area, Coord, Distance, Euclidean, LineString, MultiPolygon, Polygon, polygon};

const T: Tolerance = Tolerance {
    near: 3_000.0,
    border: 20.0,
    sea: 500.0,
};

fn c(x: f64, y: f64) -> Coord {
    Coord { x, y }
}

fn square(w: f64, s: f64, e: f64, n: f64) -> MultiPolygon {
    MultiPolygon(vec![shape::rect([w, s, e, n])])
}

fn clock(minutes: u16, standard_time: bool, sun_in_fast: bool) -> Rule {
    Rule::Clock(Clock {
        clock: Minutes(minutes),
        standard_time,
        sun_in_fast,
    })
}

const SUN: Rule = Rule::Sun(SunWord::Sun);

// A tiny project's file, written out by hand: its region a variant named
// without spaces, the fallback's latitude and times (18:30 as hours and
// minutes), and its triangle in 1/100,000° (70.123456° is 7,012,345.6,
// rounded to 7,012,346), each polygon on one line with its bounds (west,
// south, east, north). `compare`'s reader gives the region and its points
// back. A polygon with holes is an error.
#[test]
fn generates_and_reads_back() {
    let folder = project(
        "generate",
        &[],
        "[[regions]]\nname = \"Ruri Tania\"\nsource = \"countries\"\nprojection = \"utm\"\n",
    );
    let path = folder.join("clock-regions.toml");
    let toml = std::fs::read_to_string(&path).unwrap().replacen(
        "times = { sunset = \"sun\"",
        "times = { sunset = { clock = \"18:30\", standard_time = true, sun_in_fast = true }",
        1,
    );
    std::fs::write(&path, toml).unwrap();
    let config = Config::read(&path).unwrap();
    let triangle = MultiPolygon(vec![
        polygon![(x: -141.0, y: 69.5), (x: -140.5, y: 69.5), (x: -140.5, y: 70.123456)],
    ]);
    let text = generate::generate(&config, &[("Ruri Tania", &triangle)]).unwrap();
    for line in [
        "    RuriTania,",
        "pub(crate) const FALLBACK_LATITUDE: f64 = 60.0;",
        "    sunset: Rule::Clock { time: clock(18, 30), standard_time: true, sun_in_fast: true },",
        "    sunrise: Rule::Sun,",
        "        region: ClockRegion::RuriTania,",
        "        bounds: [-14100000, 6950000, -14050000, 7012346],",
        "            Polygon { bounds: [-14100000, 6950000, -14050000, 7012346], points: &[[-14100000, 6950000], [-14050000, 6950000], [-14050000, 7012346]] },",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}\n\n{text}");
    }
    let regions = generate::read(&text).unwrap();
    assert_eq!(regions.len(), 1);
    assert_eq!(regions[0].0, "RuriTania");
    assert_eq!(
        regions[0].1.0[0].exterior().0,
        [
            c(-141.0, 69.5),
            c(-140.5, 69.5),
            c(-140.5, 70.12346),
            c(-141.0, 69.5)
        ]
    );

    let holed = MultiPolygon(vec![Polygon::new(
        shape::rect([0.0, 0.0, 1.0, 1.0]).exterior().clone(),
        vec![shape::rect([0.2, 0.2, 0.4, 0.4]).exterior().clone()],
    )]);
    assert_matches!(
        generate::generate(&config, &[("Ruri Tania", &holed)]),
        Err(_)
    );
}

// The enum's variants, and `ALL`, which lists each one once, are in
// alphabetical order; the regions' data stays in the file's order, Zeta
// before Alpha.
#[test]
fn variants_alphabetical_data_in_file_order() {
    let folder = project(
        "order",
        &[],
        "[[regions]]\nname = \"Zeta\"\nsource = \"countries\"\nprojection = \"utm\"\n\
         [[regions]]\nname = \"Alpha\"\nsource = \"countries\"\nprojection = \"utm\"\n",
    );
    let config = Config::read(&folder.join("clock-regions.toml")).unwrap();
    let square = MultiPolygon(vec![shape::rect([0.0, 0.0, 1.0, 1.0])]);
    let text = generate::generate(&config, &[("Zeta", &square), ("Alpha", &square)]).unwrap();
    let position = |line: &str| text.lines().position(|l| l == line).unwrap();
    assert!(position("    Alpha,") < position("    Zeta,"));
    let listed: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("        Self::"))
        .collect();
    assert_eq!(listed, ["        Self::Alpha,", "        Self::Zeta,"]);
    assert!(
        position("        region: ClockRegion::Zeta,")
            < position("        region: ClockRegion::Alpha,")
    );
}

// A Geonorge order is for all of Norway, in the source's format and
// projection, as its download API takes it
// (https://nedlasting.geonorge.no/api/order).
#[test]
fn orders_from_geonorge() {
    let source: Source = toml::from_str(
        "geonorge = \"e106adf4\"\nformat = \"GML\"\nfile = \"a.gml\"\ncrs = \"EPSG:25833\"",
    )
    .unwrap();
    assert_eq!(
        fetch::geonorge_order(&source).unwrap(),
        serde_json::json!({
            "email": "",
            "orderLines": [{
                "metadataUuid": "e106adf4",
                "areas": [{"code": "0000", "type": "landsdekkende", "name": "Hele landet"}],
                "projections": [{"code": "25833"}],
                "formats": [{"name": "GML"}],
            }],
        })
    );
}

// A download that is a zip file is unzipped; any other file is kept as the
// source's file.
#[test]
fn stores_downloads() {
    let folder = std::env::temp_dir().join("clock-regions-store");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    let plain = folder.join("plain.part");
    std::fs::write(&plain, "{\"type\": \"FeatureCollection\"}").unwrap();
    fetch::store(&plain, &folder, "lines.geojson").unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("lines.geojson")).unwrap(),
        "{\"type\": \"FeatureCollection\"}"
    );
    assert!(!plain.exists());

    let zipped = folder.join("zipped.part");
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&zipped).unwrap());
        zip.start_file("inside/a.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, b"a").unwrap();
        zip.finish().unwrap();
    }
    fetch::store(&zipped, &folder, "a.txt").unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("inside/a.txt")).unwrap(),
        "a"
    );
    assert!(!zipped.exists());
}

// Every missing file is requested once, at least 3 seconds after the one
// before; a file already there (`countries`) is not. A server in the test
// notes when each request comes.
#[test]
fn downloads_one_at_a_time() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", server.local_addr().unwrap());
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let noted = requests.clone();
    // Each answer is a zip file; `two.geojson` is in a folder inside it.
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in ["one.geojson", "inside/two.geojson"] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut zip, b"{}").unwrap();
    }
    let body = zip.finish().unwrap().into_inner();
    std::thread::spawn(move || {
        for stream in server.incoming() {
            let mut stream = stream.unwrap();
            noted.lock().unwrap().push(std::time::Instant::now());
            std::io::Read::read(&mut stream, &mut [0; 4096]).unwrap();
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            std::io::Write::write_all(&mut stream, &[head.as_bytes(), &body].concat()).unwrap();
        }
    });

    let square = [0.0, 0.0, 1.0, 1.0];
    let folder = project(
        "downloads",
        &[("one", square), ("two", square)],
        "[[regions]]\nname = \"Ruritania\"\nsource = \"one\"\nprojection = \"utm\"\n",
    );
    let data = folder.join("data");
    for source in ["one", "two"] {
        std::fs::remove_dir_all(data.join(source)).unwrap();
    }
    let path = folder.join("clock-regions.toml");
    let toml = std::fs::read_to_string(&path)
        .unwrap()
        .replace("url = \"none\"", &format!("url = \"{address}\""))
        .replace("\"two.geojson\"", "\"inside/two.geojson\"");
    std::fs::write(&path, toml).unwrap();

    fetch::fetch_all(&Config::read(&path).unwrap(), &data).unwrap();
    for file in ["one/one.geojson", "two/inside/two.geojson"] {
        assert_eq!(std::fs::read_to_string(data.join(file)).unwrap(), "{}");
    }
    let requests = requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[1] - requests[0] >= std::time::Duration::from_secs(3),
        "{:?} apart",
        requests[1] - requests[0]
    );
}

// Clock times are read as hours and minutes, and only those of a day.
#[test]
fn reads_clock_times() {
    let read = |text: &str| toml::from_str::<SunTimes>(text);
    let times = read(
        "sunset = { clock = \"18:00\", standard_time = true, sun_in_fast = true }\n\
         sunrise = { clock = \"06:30\" }",
    )
    .unwrap();
    assert_eq!(times.sunset, clock(1080, true, true));
    assert_eq!(times.sunrise, clock(390, false, false));
    let sun = read("sunset = \"sun\"\nsunrise = \"sun\"").unwrap();
    assert_eq!((sun.sunset, sun.sunrise), (SUN, SUN));
    for bad in ["24:00", "6:30", "06:60", "noon"] {
        let text = format!("sunset = {{ clock = \"{bad}\" }}\nsunrise = \"sun\"");
        assert_matches!(read(&text), Err(_), "{bad}");
    }
}

// Reference values from pyproj 3.7 (`Transformer.from_crs(a, b,
// always_xy=True)`), with the PROJ strings in clock-regions.toml.
#[test]
fn projects_as_proj() {
    let config =
        Config::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/clock-regions.toml"))
            .unwrap();
    let crs = |name: &str| clock_regions::region::crs(&config, name).unwrap();
    let cases = [
        (
            "EPSG:4326",
            "EPSG:3067",
            (24.94, 60.17),
            (385700.4213849057, 6672126.743010733),
        ),
        (
            "EPSG:4326",
            "EPSG:25832",
            (10.75, 59.91),
            (597868.3810645777, 6642681.510038425),
        ),
        (
            "EPSG:4269",
            "EPSG:3338",
            (-149.9, 61.22),
            (219352.49885675806, 1255514.6321231758),
        ),
        (
            "EPSG:3338",
            "EPSG:4326",
            (220000.0, 1240000.0),
            (-149.90578307206025, 61.08119299574092),
        ),
        (
            "EPSG:4617",
            "EPSG:3978",
            (-135.06, 60.72),
            (-1986052.7439448615, 1929183.8861841534),
        ),
        (
            "EPSG:3978",
            "EPSG:4326",
            (-1500000.0, 2300000.0),
            (-131.08376093116183, 66.08939499013937),
        ),
        (
            "EPSG:4326",
            "EPSG:27700",
            (-1.145, 60.155),
            (447567.4176293337, 1141475.59376514),
        ),
        (
            "EPSG:27700",
            "EPSG:4326",
            (447000.0, 1141000.0),
            (-1.1553287622573059, 60.1507957387249),
        ),
    ];
    for (from, to, (x, y), (ex, ey)) in cases {
        let got = crs(from).point(&crs(to), c(x, y)).unwrap();
        // 1 cm in metres, or about 1 cm in degrees.
        let within = if to == "EPSG:4326" { 1e-7 } else { 0.01 };
        assert!(
            (got.x - ex).abs() < within && (got.y - ey).abs() < within,
            "{from} → {to}: {got:?}, not ({ex}, {ey})"
        );
    }
}

#[test]
fn outline_distance_and_containment() {
    let outline = Outline::new(&square(0.0, 0.0, 10_000.0, 10_000.0));
    assert!(outline.contains(c(5_000.0, 5_000.0)));
    assert!(!outline.contains(c(15_000.0, 5_000.0)));
    assert!(!outline.contains(c(-1.0, 5_000.0)));
    assert_eq!(outline.distance(c(13_000.0, 5_000.0)), 3_000.0);
    assert_eq!(outline.distance(c(5_000.0, 5_000.0)), 5_000.0);
    // Near: within the distance of the edge, or inside however far in.
    assert!(outline.near(c(12_999.0, 5_000.0), 3_000.0));
    assert!(!outline.near(c(13_001.0, 5_000.0), 3_000.0));
    assert!(outline.near(c(5_000.0, 5_000.0), 3_000.0));
}

// A ring that wanders at random for 30,000 steps of up to 500 m, and the
// distance from 5,000 points to it, against every segment one by one.
// (rstar 0.14's `nearest_neighbor` misses on about 1 in 300 of these.)
#[test]
fn outline_distance_is_the_nearest() {
    let mut seed = 1_u64;
    let mut random = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    };
    let mut at = c(0.0, 0.0);
    let ring: Vec<Coord> = (0..30_000)
        .map(|_| {
            at = c(
                at.x + 1_000.0 * (random() - 0.5),
                at.y + 1_000.0 * (random() - 0.5),
            );
            at
        })
        .collect();
    let region = MultiPolygon(vec![Polygon::new(LineString(ring), vec![])]);
    let lines: Vec<geo::Line> = shape::rings(&region).flat_map(|r| r.lines()).collect();
    let outline = Outline::new(&region);
    let [w, s, e, n] = shape::bounds(&region).unwrap();
    for _ in 0..5_000 {
        let p = c(w + (e - w) * random(), s + (n - s) * random());
        let brute = lines
            .iter()
            .map(|l| geo::Euclidean.distance(l, &geo::Point(p)))
            .fold(f64::INFINITY, f64::min);
        assert!(
            (outline.distance(p) - brute).abs() < 1e-6,
            "{p:?}: {} not {brute}",
            outline.distance(p)
        );
    }
}

// A square ring whose south edge zigzags 100 m every kilometre: the
// western half within 3 km of a neighbour, the rest at sea. 100 m is more
// than the 20 m kept near land and less than the 500 m at sea, so the
// zigzag stays in the west and goes in the east.
#[test]
fn simplifies_near_land_and_at_sea_apart() {
    let mut ring: Vec<Coord> = (0..=10)
        .map(|i| c(i as f64 * 1_000.0, if i % 2 == 1 { 100.0 } else { 0.0 }))
        .collect();
    ring.extend([c(10_000.0, 10_000.0), c(0.0, 10_000.0)]);
    let near: Vec<bool> = ring
        .iter()
        .map(|p| p.y < 1_000.0 && p.x < 5_000.0)
        .collect();
    let simple = shape::simplify_ring(&ring, &near, &T);
    let mut expected: Vec<Coord> = (0..=5).map(|i| ring[i]).collect();
    expected.extend([c(10_000.0, 0.0), c(10_000.0, 10_000.0), c(0.0, 10_000.0)]);
    simple
        .iter()
        .for_each(|p| assert!(expected.contains(p), "{p:?} kept"));
    expected
        .iter()
        .for_each(|p| assert!(simple.contains(p), "{p:?} dropped"));
    assert_eq!(simple.len(), expected.len());

    // The whole thing at sea: only the corners stay.
    let simple = shape::simplify_ring(&ring, &vec![false; ring.len()], &T);
    assert_eq!(simple.len(), 4);
}

// A sliver thinner than the tolerance stays a triangle, as GEOS keeps
// rings; a square smaller than it too.
#[test]
fn keeps_thin_rings_as_triangles() {
    let sliver = [
        c(0.0, 0.0),
        c(500.0, 50.0),
        c(1_000.0, 0.0),
        c(500.0, -50.0),
    ];
    let simple = shape::simplify_closed(&sliver, 500.0);
    assert_eq!(simple.len(), 3);
    assert!(simple.contains(&c(0.0, 0.0)) && simple.contains(&c(1_000.0, 0.0)));
}

// The region's ring is simplified by its neighbour's land: a vertex deep
// inside the neighbour counts as near, so its zigzag is kept too.
#[test]
fn simplify_keeps_detail_inside_a_neighbour() {
    let mut ring: Vec<Coord> = (0..=20)
        .map(|i| c(i as f64 * 1_000.0, if i % 2 == 1 { 100.0 } else { 0.0 }))
        .collect();
    ring.extend([c(20_000.0, 20_000.0), c(0.0, 20_000.0), c(0.0, 0.0)]);
    let region = MultiPolygon(vec![Polygon::new(LineString(ring), vec![])]);
    // A neighbour covering the whole south edge, its own edge 10 km away.
    let foreign = Outline::new(&square(-10_000.0, -10_000.0, 30_000.0, 10_000.0));
    let simple = shape::simplify(&region, &foreign, &T).unwrap();
    assert_eq!(shape::points(&simple), 24);
}

// A 10 km square with a 6 km lake, given 1 km of sea: the lake is filled,
// and the area is the square's, its sides' strips and a circle of 1 km,
// 100 + 4 × 10 + π km², less the corners' 64-gon short of the circle.
#[test]
fn adds_sea_and_fills_lakes() {
    let land = MultiPolygon(vec![Polygon::new(
        shape::rect([0.0, 0.0, 10_000.0, 10_000.0])
            .exterior()
            .clone(),
        vec![
            shape::rect([2_000.0, 2_000.0, 8_000.0, 8_000.0])
                .exterior()
                .clone(),
        ],
    )]);
    let sea = shape::with_sea(&land, 1_000.0);
    assert_eq!(sea.0.len(), 1);
    assert!(sea.0[0].interiors().is_empty());
    let circle_64 = 32.0 * (std::f64::consts::TAU / 64.0).sin();
    let expected = 100.0 + 40.0 + circle_64;
    let area = sea.unsigned_area() / 1e6;
    assert!((area - expected).abs() < 0.01, "{area} km², not {expected}");
    // Kept to 0.5 m, the round corners stay.
    let area = shape::simplify_to(&sea, 0.5).unsigned_area() / 1e6;
    assert!((area - expected).abs() < 0.01, "{area} km², not {expected}");
}

/// A made-up project for `region::build`: degree squares as GeoJSON
/// sources in a data folder, and `regions` (TOML) with a ruling each.
fn project(name: &str, sources: &[(&str, Bounds)], regions: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("clock-regions-{name}"));
    let _ = std::fs::remove_dir_all(&folder);
    let mut toml = String::from(
        "[fallback]\nlatitude = 60\ntimes = { sunset = \"sun\", sunrise = \"sun\" }\n\
         [tolerance]\nnear = 3_000\nborder = 1\nsea = 1\n\
         [crs]\nutm = \"+proj=utm +zone=31 +ellps=WGS84 +units=m +no_defs\"\n\
         [neighbours]\nsource = \"countries\"\nfield = \"ADM0_A3\"\n\
         [places]\ncountries = []\nmin_latitude = 50\nwithin = 1\nband = [59.9, 60.1]\n\
         too_close = 1\nbeyond_fallback_latitude = \"Clock\"\nwithin_fallback_latitude = \"Sunset\"\n\
         [sources.countries]\nurl = \"none\"\nfile = \"countries.geojson\"\ncrs = \"EPSG:4326\"\n",
    );
    let countries = folder.join("data/countries");
    std::fs::create_dir_all(&countries).unwrap();
    std::fs::write(
        countries.join("countries.geojson"),
        "{\"type\": \"FeatureCollection\", \"features\": []}",
    )
    .unwrap();
    for (source, [w, s, e, n]) in sources {
        let dir = folder.join("data").join(source);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{source}.geojson")),
            format!(
                "{{\"type\": \"FeatureCollection\", \"features\": [{{\"type\": \"Feature\", \"properties\": {{}}, \
                 \"geometry\": {{\"type\": \"Polygon\", \"coordinates\": \
                 [[[{w}, {s}], [{e}, {s}], [{e}, {n}], [{w}, {n}], [{w}, {s}]]]}}}}]}}"
            ),
        )
        .unwrap();
        toml.push_str(&format!(
            "[sources.{source}]\nurl = \"none\"\nfile = \"{source}.geojson\"\ncrs = \"EPSG:4326\"\n"
        ));
    }
    toml.push_str(regions);
    for line in regions.lines().filter(|l| l.starts_with("name = ")) {
        let region = &line["name = ".len()..];
        toml.push_str(&format!(
            "[[rulings]]\ncountry = {region}\nrule = \"\"\nthe_crate = \"\"\nregion = {region}\n\
             area = \"\"\ntimes = {{ sunset = \"sun\", sunrise = \"sun\" }}\nsources = []\n"
        ));
    }
    let path = folder.join("clock-regions.toml");
    std::fs::write(&path, &toml).unwrap();
    folder
}

/// Builds every region of a made-up project, in order.
fn build_project(folder: &Path) -> Vec<(String, region::Built)> {
    let config = Config::read(&folder.join("clock-regions.toml")).unwrap();
    let mut built: Vec<(String, region::Built)> = Vec::new();
    for r in &config.regions {
        let before: Vec<(&str, &region::Built)> =
            built.iter().map(|(n, b)| (n.as_str(), b)).collect();
        let b = region::build(&config, r, &folder.join("data"), &before).unwrap();
        built.push((r.name.clone(), b));
    }
    built
}

fn near_bounds(got: Option<Bounds>, expected: Bounds) {
    let got = got.unwrap();
    assert!(
        // About 10 cm.
        got.iter().zip(expected).all(|(g, e)| (g - e).abs() < 1e-6),
        "{got:?}, not {expected:?}"
    );
}

// Every region goes through the same steps: `without` takes land out of a
// region simplified against its neighbours (`near`), as out of any other;
// a region with neither `sea` nor a tolerance is its land as read. All
// rectangles in degrees, so each answer is a rectangle's corners.
#[test]
fn every_region_takes_out_without() {
    let folder = project(
        "without",
        // The cut overhangs the land: shared edges, projected, part by
        // slivers.
        &[
            ("land", [3.0, 0.0, 3.1, 0.1]),
            ("cut", [2.9, -0.1, 3.05, 0.2]),
            ("inner", [3.0, 0.02, 3.09, 0.08]),
        ],
        "[[regions]]\nname = \"A\"\nsource = \"land\"\nprojection = \"utm\"\nnear = []\n\
         without = [{ source = \"cut\" }]\n\
         [[regions]]\nname = \"B\"\nsource = \"inner\"\nprojection = \"utm\"\n\
         without = [{ region = \"A\", clip = [3.07, -1, 4, 1] }]\n",
    );
    let built = build_project(&folder);
    // A: the east half; its official outline is the whole square, as read.
    near_bounds(shape::bounds(&built[0].1.degrees), [3.05, 0.0, 3.1, 0.1]);
    let official = built[0].1.official.as_ref().unwrap();
    let utm = Crs::new("+proj=utm +zone=31 +ellps=WGS84 +units=m +no_defs").unwrap();
    near_bounds(
        shape::bounds(&utm.polygons(&region::wgs84(), official).unwrap()),
        [3.0, 0.0, 3.1, 0.1],
    );
    // B: its land less A's part east of 3.07°, which overhangs it.
    near_bounds(shape::bounds(&built[1].1.degrees), [3.0, 0.02, 3.07, 0.08]);
    assert_matches!(built[1].1.official, None);
}

// `sea` and `near` together: the official outline is the land with its
// sea, the square's area, its sides' strips and the corners' 64-gon.
#[test]
fn sea_then_near() {
    let folder = project(
        "sea-near",
        &[("land", [3.0, 0.0, 3.1, 0.1])],
        "[[regions]]\nname = \"A\"\nsource = \"land\"\nprojection = \"utm\"\nsea = 1_000\nnear = []\n",
    );
    let built = build_project(&folder);
    let utm = Crs::new("+proj=utm +zone=31 +ellps=WGS84 +units=m +no_defs").unwrap();
    let land = region::wgs84()
        .polygons(&utm, &square(3.0, 0.0, 3.1, 0.1))
        .unwrap();
    let perimeter: f64 = land.0[0]
        .exterior()
        .lines()
        .map(|l| Euclidean.distance(l.start, l.end))
        .sum();
    let circle_64 = 32.0 * (std::f64::consts::TAU / 64.0).sin() * 1e6;
    let expected = land.unsigned_area() + perimeter * 1_000.0 + circle_64;
    let official = built[0].1.official.as_ref().unwrap().unsigned_area();
    assert!(
        (official - expected).abs() < 1e-4 * expected,
        "{official} m², not {expected}"
    );
}

// `Config::check` asks only what the steps need: `sea` a tolerance
// (`near` or `sea_tolerance`), one tolerance only, and each `without` a
// source or a region built before.
#[test]
fn checks_what_the_steps_need() {
    let reads = |regions: &str| {
        let folder = project("check", &[("land", [3.0, 0.0, 3.1, 0.1])], regions);
        Config::read(&folder.join("clock-regions.toml")).is_ok()
    };
    let region = "[[regions]]\nname = \"A\"\nsource = \"land\"\nprojection = \"utm\"\n";
    assert!(reads(region), "no step but reading");
    assert!(reads(&format!("{region}sea = 1\nsea_tolerance = 1\n")));
    assert!(reads(&format!("{region}sea = 1\nnear = []\n")));
    assert!(reads(&format!("{region}sea_tolerance = 1\n")));
    assert!(!reads(&format!("{region}sea = 1\n")), "sea, no tolerance");
    assert!(
        !reads(&format!("{region}near = []\nsea_tolerance = 1\n")),
        "two tolerances"
    );
    assert!(
        !reads(&format!("{region}without = [{{ clip = [0, 0, 1, 1] }}]\n")),
        "a without with nothing"
    );
    assert!(
        !reads(&format!(
            "{region}without = [{{ region = \"B\" }}]\n[[regions]]\nname = \"B\"\nsource = \"land\"\nprojection = \"utm\"\n"
        )),
        "a region built after"
    );
}

#[test]
fn polygons_stay_on_one_side_of_180() {
    let east = MultiPolygon(vec![
        polygon![(x: 179.0, y: 51.0), (x: 179.5, y: 51.0), (x: -180.0, y: 52.0), (x: 179.0, y: 52.0)],
    ]);
    let fixed = shape::on_one_side(&east).unwrap();
    assert_eq!(fixed.0[0].exterior().0[2], c(180.0, 52.0));
    let across = MultiPolygon(vec![
        polygon![(x: 179.0, y: 51.0), (x: -179.0, y: 51.0), (x: -179.0, y: 52.0)],
    ]);
    assert_matches!(shape::on_one_side(&across), Err(_));
}

#[test]
fn reads_gml_by_name() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/units.gml");
    let select = Select {
        layer: Some("AdministrativeUnit".into()),
        field: Some("text".into()),
        is: Some("Shetland Islands".into()),
        reaches_north_of: None,
    };
    let found = read(&path, &select, "EPSG:27700").unwrap();
    assert_eq!(found.len(), 1);
    let shetland = &found[0];
    assert_eq!(shetland.0.len(), 2);
    assert_eq!(shetland.0[0].exterior().0[1], c(200.0, 100.0));
    assert_eq!(shetland.0[0].interiors()[0].0[2], c(130.0, 130.0));
    assert_eq!(shetland.0[1].exterior().0[0], c(300.0, 300.0));
    assert_matches!(
        read(&path, &select, "EPSG:4326"),
        Err(_),
        "a CRS the file does not name"
    );
    let nowhere = Select {
        is: Some("Nowhere".into()),
        ..select
    };
    assert_matches!(
        read(&path, &nowhere, "EPSG:27700"),
        Err(_),
        "nothing selected"
    );
}

// A ring in pieces, one stored backwards, is one ring: the 10 m square,
// less its 2 m hole, is 96 m².
#[test]
fn reads_gml_rings_in_pieces() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rings.gml");
    let select = Select {
        layer: Some("Territorialområde".into()),
        ..Default::default()
    };
    let found = read(&path, &select, "EPSG:25833").unwrap();
    assert_eq!(found.len(), 1);
    let square = &found[0].0[0];
    assert_eq!(
        square.exterior().0,
        [
            c(0.0, 0.0),
            c(10.0, 0.0),
            c(10.0, 10.0),
            c(0.0, 10.0),
            c(0.0, 0.0)
        ]
    );
    assert_eq!(square.interiors().len(), 1);
    assert_eq!(square.unsigned_area(), 96.0);
}

// Boundary lines are the areas they close: a 10 m square in two pieces,
// one stored backwards, and a 2 m island already closed, 100 m² and 4 m².
#[test]
fn reads_geojson_lines_as_areas() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lines.geojson");
    let found = read(&path, &Select::default(), "EPSG:4326").unwrap();
    let mut areas: Vec<f64> = found
        .iter()
        .flat_map(|m| m.iter().map(|p| p.unsigned_area()))
        .collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas, [4.0, 100.0]);
}

// Places around a made-up Finland, 20–30° E and 60–70° N, measured where
// a degree is 100 km each way (an equirectangular projection on a sphere of
// radius 100 km × 180/π), so each place's distance is known by hand.
#[test]
fn places_and_their_rules() {
    let config: Config = toml::from_str(&format!(
        "{}\n{}",
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/clock-regions.toml")
        )
        .unwrap()
        .split("[[regions]]")
        .next()
        .unwrap(),
        r#"
[[regions]]
name = "Finland"
source = "fi"
projection = "EPSG:3067"
near = ["SWE"]
places = { by = "outline", countries = ["FI"], rule = "Finland" }

[[regions]]
name = "Canada"
source = "ca"
projection = "EPSG:3978"
sea = 1
sea_tolerance = 1
places = { by = "country", countries = ["CA"], from_latitude = 60, rule = "Canada" }

[places]
countries = ["FI"]
min_latitude = 50
within = 5_000
band = [59.9, 60.1]
too_close = 30
beyond_fallback_latitude = "Clock"
within_fallback_latitude = "Sunset"

[[rulings]]
country = "Finland"
rule = "18:00"
the_crate = "the rule"
region = "Finland"
area = "Finland"
times = { sunset = { clock = "18:00" }, sunrise = { clock = "06:00" } }
sources = []

[[rulings]]
country = "Canada"
rule = "18:00"
the_crate = "the rule"
region = "Canada"
area = "Canada"
times = { sunset = { clock = "18:00" }, sunrise = { clock = "06:30" } }
sources = []
"#
    ))
    .unwrap();
    let p: &Places = &config.places;
    let found = places::parse(
        &std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/geonames.txt"),
        )
        .unwrap(),
        p,
        None,
    );
    let names: Vec<&str> = found.iter().map(|f| f.name.as_str()).collect();
    assert!(
        !names.contains(&"A Lake") && !names.contains(&"Too South") && !names.contains(&"No Zone"),
        "{names:?}"
    );

    let metre = 100_000.0 * 180.0 / std::f64::consts::PI;
    let crs = Crs::new(&format!("+proj=eqc +R={metre}")).unwrap();
    let finland: &Region = &config.regions[0];
    let officials = [Official {
        region: finland,
        outline: Outline::new(&square(2_000_000.0, 6_000_000.0, 3_000_000.0, 7_000_000.0)),
        crs,
    }];
    let regions: Vec<&Region> = config.regions.iter().collect();
    let lines = places::lines(&found, p, config.fallback.latitude, &regions, &officials).unwrap();
    let rules: Vec<(&str, &str)> = lines
        .iter()
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            (cols[0], cols[5])
        })
        .collect();
    assert_eq!(
        rules,
        [
            ("Inside East", "Finland"), // 3 km inside
            ("Just Outside", "Clock"),  // 2 km outside, beyond 60°
            ("North Band", "Canada"),   // Canada's, north of 60°
            ("South Band", "Sunset"),   // south of 60°
            ("Sixty", "Sunset"),        // at 60°, not beyond it
        ],
        "left out: far from a border, 10 m from it, and in Finland but Swedish"
    );
    assert_eq!(
        lines[0],
        "Inside East\tFI\t65.0\t29.97\tEurope/Helsinki\tFinland"
    );
}

fn rulings(text: &str) -> Vec<Ruling> {
    #[derive(serde::Deserialize)]
    struct File {
        rulings: Vec<Ruling>,
    }
    toml::from_str::<File>(text).unwrap().rulings
}

const TWO_RULINGS: &str = r#"
[[rulings]]
country = "Ruritania"
rule = "18:00: the National Spiritual Assembly, 2020"
the_crate = "the rule"
region = "Ruritania"
area = "Ruritania"
note = "Its land only."
times.sunset = { clock = "18:00", standard_time = true, sun_in_fast = true }
times.sunrise = { clock = "06:30", sun_in_fast = true }
sources = [
    { kind = "rule", text = "The National Spiritual Assembly, 1 May 2020: \"at 18:00\"", url = "https://example.org/rule", retrieved = "2 May 2026" },
    { kind = "boundary", text = "Ruritania Act 1900, section 1", url = "https://example.org/act" },
    { kind = "data", text = "Ruritanian Survey, Outlines", url = "https://example.org/data", retrieved = "3 May 2026", credit = "© Ruritanian Survey." },
]

[[rulings]]
country = "Borduria"
rule = "none found"
the_crate = "the fallback"
sources = [
    { kind = "rule", text = "The Bordurian community's calendar: sunset", url = "https://example.org/calendar" },
]
"#;

// One region's docs: its area and times, any note, then each source as a
// line with its kind, text, link and download date; a data source ends
// with its credit.
#[test]
fn writes_a_region_s_docs() {
    let rulings = rulings(TWO_RULINGS);
    assert_eq!(
        docs::region(&rulings[0]),
        "Ruritania: the day begins at 18:00 standard time (19:00 during \
         daylight saving), sunrise 06:30; the real sunset and \
         sunrise during ‘Alá’. Its land only.\n\
         \n\
         - Rule: The National Spiritual Assembly, 1 May 2020: \"at 18:00\", \
         <https://example.org/rule>, downloaded 2 May 2026.\n\
         - Boundary: Ruritania Act 1900, section 1, <https://example.org/act>.\n\
         - Data: Ruritanian Survey, Outlines, <https://example.org/data>, \
         downloaded 3 May 2026. © Ruritanian Survey.\n"
    );
    assert_eq!(
        docs::times(&SunTimes {
            sunset: SUN,
            sunrise: SUN,
        }),
        "the day begins at sunset, the real sunrise"
    );
    assert_eq!(docs::variant("United Kingdom"), "UnitedKingdom");
}

// Every country in one table, its region linked; the fallback's times; then
// the sources of the countries without a region (those with one have them
// on their variant).
#[test]
fn writes_the_table_of_countries() {
    let fallback = Fallback {
        latitude: 60.0,
        times: SunTimes {
            sunset: clock(1080, false, false),
            sunrise: clock(360, false, false),
        },
    };
    assert_eq!(
        docs::countries(&rulings(TWO_RULINGS), &fallback),
        "| Country | Rule found | The crate |\n\
         |---|---|---|\n\
         | Ruritania | 18:00: the National Spiritual Assembly, 2020 | the rule ([`ClockRegion::Ruritania`]) |\n\
         | Borduria | none found | the fallback |\n\
         \n\
         The fallback, outside every region beyond 60° north or south: the \
         day begins at 18:00, sunrise 06:00.\n\
         \n\
         Sources for the countries without a region:\n\
         \n\
         - Borduria: The Bordurian community's calendar: sunset, \
         <https://example.org/calendar>.\n"
    );
}

// What the tool writes from clock-regions.toml is what the crate has: the
// enum and its docs, and a region for each variant, in the same order.
#[test]
fn generated_file_is_current() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = Config::read(&here.join("../../docs/clock-regions.toml")).unwrap();
    let text = std::fs::read_to_string(here.join("../../src/clock_regions/generated.rs")).unwrap();
    let enum_part = generate::enum_part(&config).unwrap();
    assert!(
        text.starts_with(&enum_part),
        "run `cargo run` in tools/clock-regions"
    );
    let variants: Vec<String> = config
        .regions
        .iter()
        .map(|r| docs::variant(&r.name))
        .collect();
    let read: Vec<String> = generate::read(&text)
        .unwrap()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(read, variants);
}

#[test]
fn regions_file_is_complete() {
    let config =
        Config::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/clock-regions.toml"))
            .unwrap();
    let names: Vec<&str> = config.regions.iter().map(|r| r.name.as_str()).collect();
    // The regions the crate's tests list (src/clock_regions/tests.rs).
    assert_eq!(
        names,
        [
            "Alaska",
            "Finland",
            "Norway",
            "Canada",
            "United Kingdom",
            "Iceland"
        ]
    );
    // Each has one ruling, with its sources.
    for name in &names {
        let found: Vec<_> = config
            .rulings
            .iter()
            .filter(|r| r.region.as_deref() == Some(name))
            .collect();
        assert_eq!(found.len(), 1, "{name}");
        assert!(!found[0].sources.is_empty(), "{name}");
    }

    let path = std::env::temp_dir().join("clock-regions-no-ruling.toml");
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/clock-regions.toml"),
    )
    .unwrap();
    std::fs::write(
        &path,
        text.replace("region = \"Finland\"", "region = \"Nowhere\""),
    )
    .unwrap();
    assert_matches!(
        Config::read(&path),
        Err(_),
        "a ruling for no region, and a region with no ruling"
    );
    // A region's ruling needs its times and area.
    let finland = text.find("region = \"Finland\"").unwrap();
    for field in ["times.sunrise", "area"] {
        let at = finland + text[finland..].find(&format!("\n{field} = ")).unwrap();
        let end = at + 1 + text[at + 1..].find('\n').unwrap();
        let path = std::env::temp_dir().join("clock-regions-no-field.toml");
        std::fs::write(&path, format!("{}{}", &text[..at], &text[end..])).unwrap();
        assert_matches!(Config::read(&path), Err(_), "Finland without {field}");
    }

    let bad = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/clock-regions.toml"),
    )
    .unwrap()
    .replace("{ region = \"Alaska\",", "{ region = \"Nowhere\",");
    let path = std::env::temp_dir().join("clock-regions-bad.toml");
    std::fs::write(&path, bad).unwrap();
    assert_matches!(
        Config::read(&path),
        Err(_),
        "a region it needs that is not built before it"
    );
}
