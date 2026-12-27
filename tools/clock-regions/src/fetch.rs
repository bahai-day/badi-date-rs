//! Downloads each source into `data/` the first time, and finds its file.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use walkdir::WalkDir;

use crate::config::{Config, Source};
use crate::places;

/// The wait between two requests, so no server gets many at once.
const BETWEEN_REQUESTS: Duration = Duration::from_secs(3);

/// Makes every request wait [`BETWEEN_REQUESTS`] after the one before.
#[derive(Default)]
struct Pace {
    started: bool,
}

impl Pace {
    fn wait(&mut self) {
        if self.started {
            std::thread::sleep(BETWEEN_REQUESTS);
        }
        self.started = true;
    }
}

/// Downloads every file missing from `data`, one at a time: each source's,
/// and GeoNames' for each country. Run it before the regions are built,
/// which only reads the files.
pub fn fetch_all(config: &Config, data: &Path) -> Result<()> {
    let mut pace = Pace::default();
    for (name, source) in &config.sources {
        let folder = data.join(name);
        if find(&folder, &source.file)?.is_some() {
            continue;
        }
        let url = match (&source.url, &source.geonorge) {
            (Some(url), _) => url.clone(),
            (None, Some(_)) => geonorge(source, &mut pace)?,
            (None, None) => bail!("{}: no url", source.file),
        };
        download(&url, &folder, &source.file, &mut pace)?;
        path(&folder, &source.file)?;
    }
    let folder = data.join(places::FOLDER);
    for code in &config.places.countries {
        let file = places::file(code);
        if find(&folder, &file)?.is_none() {
            download(&places::url(code), &folder, &file, &mut pace)?;
            path(&folder, &file)?;
        }
    }
    Ok(())
}

/// The path of the file `name` in `folder`, where [`fetch_all`] put it.
pub fn path(folder: &Path, name: &str) -> Result<PathBuf> {
    if let Some(path) = find(folder, name)? {
        return Ok(path);
    }
    let found: Vec<PathBuf> = WalkDir::new(folder)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect();
    bail!("no {name} in {}; it has {found:?}", folder.display())
}

/// The one file in `folder` whose path ends with `name`.
pub fn find(folder: &Path, name: &str) -> Result<Option<PathBuf>> {
    if !folder.exists() {
        return Ok(None);
    }
    let paths: Vec<PathBuf> = WalkDir::new(folder)
        .follow_links(true)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file() && entry.path().ends_with(name))
        .map(|entry| entry.into_path())
        .collect();
    match paths.len() {
        0 => Ok(None),
        1 => Ok(paths.into_iter().next()),
        n => bail!("{n} files match {name} in {}: {paths:?}", folder.display()),
    }
}

/// Downloads `url` into `folder` ([`store`]): unzipped, or as the file
/// `name`.
fn download(url: &str, folder: &Path, name: &str, pace: &mut Pace) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let path = folder.join("download.part");
    pace.wait();
    eprintln!("downloading {url}");
    {
        let mut response = ureq::get(url)
            .call()
            .with_context(|| format!("downloading {url}"))?;
        let mut file = BufWriter::new(File::create(&path)?);
        std::io::copy(&mut response.body_mut().as_reader(), &mut file)
            .with_context(|| format!("downloading {url}"))?;
    }
    store(&path, folder, name).with_context(|| format!("storing {url}"))
}

/// Puts the downloaded file `path` into `folder`: a zip file unzipped,
/// any other file as `name`.
pub fn store(path: &Path, folder: &Path, name: &str) -> Result<()> {
    let mut start = Vec::new();
    File::open(path)?.take(4).read_to_end(&mut start)?;
    if start == b"PK\x03\x04" {
        let mut file = BufReader::new(File::open(path)?);
        file.rewind()?;
        zip::ZipArchive::new(file)?.extract(folder)?;
        std::fs::remove_file(path)?;
    } else {
        std::fs::rename(path, folder.join(name))?;
    }
    Ok(())
}

/// The order for a Geonorge dataset: all of Norway, in the source's format
/// and projection.
pub fn geonorge_order(source: &Source) -> Result<serde_json::Value> {
    let dataset = source
        .geonorge
        .as_deref()
        .context("not a Geonorge source")?;
    let format = source
        .format
        .as_deref()
        .context("a Geonorge source needs a format")?;
    let projection = source
        .crs
        .strip_prefix("EPSG:")
        .context("a Geonorge projection must be EPSG")?;
    Ok(serde_json::json!({
        "email": "",
        "orderLines": [{
            "metadataUuid": dataset,
            "areas": [{"code": "0000", "type": "landsdekkende", "name": "Hele landet"}],
            "projections": [{"code": projection}],
            "formats": [{"name": format}],
        }],
    }))
}

/// Orders a Geonorge dataset and gives the address of its file.
fn geonorge(source: &Source, pace: &mut Pace) -> Result<String> {
    let order = geonorge_order(source)?;
    pace.wait();
    let answer: serde_json::Value = ureq::post("https://nedlasting.geonorge.no/api/order")
        .send_json(&order)?
        .body_mut()
        .read_json()?;
    answer["files"][0]["downloadUrl"]
        .as_str()
        .map(str::to_string)
        .with_context(|| format!("no file in Geonorge's answer: {answer}"))
}
