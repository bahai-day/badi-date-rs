//! Downloads each source into `data/` the first time, and finds its file.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use walkdir::WalkDir;

use crate::config::Source;

/// The path of a source's file in `folder`, downloaded and unzipped if
/// missing.
pub fn fetch(source: &Source, folder: &Path) -> Result<PathBuf> {
    if let Some(path) = find(folder, &source.file)? {
        return Ok(path);
    }
    let url = match (&source.url, &source.geonorge) {
        (Some(url), _) => url.clone(),
        (None, Some(_)) => geonorge(source)?,
        (None, None) => bail!("{}: no url", source.file),
    };
    download(&url, folder, &source.file)?;
    if let Some(path) = find(folder, &source.file)? {
        return Ok(path);
    }
    let found: Vec<PathBuf> = WalkDir::new(folder)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect();
    bail!("no {} in {url}; it has {found:?}", source.file)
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
pub fn download(url: &str, folder: &Path, name: &str) -> Result<()> {
    eprintln!("downloading {url}");
    std::fs::create_dir_all(folder)?;
    let path = folder.join(format!("{name}.part"));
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
fn geonorge(source: &Source) -> Result<String> {
    let order = geonorge_order(source)?;
    let answer: serde_json::Value = ureq::post("https://nedlasting.geonorge.no/api/order")
        .send_json(&order)?
        .body_mut()
        .read_json()?;
    answer["files"][0]["downloadUrl"]
        .as_str()
        .map(str::to_string)
        .with_context(|| format!("no file in Geonorge's answer: {answer}"))
}
