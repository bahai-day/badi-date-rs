//! Downloads each source into `data/` the first time, and finds its file.

use std::fs::File;
use std::io::{BufReader, BufWriter, Seek};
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
        (None, Some(dataset)) => geonorge(dataset)?,
        (None, None) => bail!("{}: no url", source.file),
    };
    unzip(&url, folder)?;
    find(folder, &source.file)?.with_context(|| format!("no {} in {url}", source.file))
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

/// Downloads a zip file and unzips it into `folder`.
pub fn unzip(url: &str, folder: &Path) -> Result<()> {
    eprintln!("downloading {url}");
    std::fs::create_dir_all(folder)?;
    let path = folder.join("download.zip.part");
    {
        let mut response = ureq::get(url)
            .call()
            .with_context(|| format!("downloading {url}"))?;
        let mut file = BufWriter::new(File::create(&path)?);
        std::io::copy(&mut response.body_mut().as_reader(), &mut file)
            .with_context(|| format!("downloading {url}"))?;
    }
    let mut file = BufReader::new(File::open(&path)?);
    file.rewind()?;
    zip::ZipArchive::new(file)
        .and_then(|mut archive| archive.extract(folder))
        .with_context(|| format!("unzipping {url}"))?;
    std::fs::remove_file(&path)?;
    Ok(())
}

/// Orders a Geonorge dataset (all of Norway, in EPSG:4258, as GeoJSON)
/// and gives the address of its file.
fn geonorge(dataset: &str) -> Result<String> {
    let order = serde_json::json!({
        "email": "",
        "orderLines": [{
            "metadataUuid": dataset,
            "areas": [{"code": "0000", "type": "landsdekkende", "name": "Hele landet"}],
            "projections": [{"code": "4258"}],
            "formats": [{"name": "GeoJSON "}],
        }],
    });
    let answer: serde_json::Value = ureq::post("https://nedlasting.geonorge.no/api/order")
        .send_json(&order)?
        .body_mut()
        .read_json()?;
    answer["files"][0]["downloadUrl"]
        .as_str()
        .map(str::to_string)
        .with_context(|| format!("no file in Geonorge's answer: {answer}"))
}
