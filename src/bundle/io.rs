use std::io::Read;

use serde::Serialize;
use serde::de::DeserializeOwned;
use vfs::VfsPath;

use crate::bundle::category::{CategoryUnit, CategoryUnitCollection};
use crate::bundle::sentence::BundleSentenceCollection;
use crate::bundle::version::VersionData;
use crate::error::Result;

pub fn read_version_json(workdir: &VfsPath) -> Result<VersionData> {
    read_json(&workdir.join("version.json")?)
}

pub fn write_version_json(workdir: &VfsPath, version: &VersionData) -> Result<()> {
    write_pretty_json(&workdir.join("version.json")?, version)
}

pub fn read_category_list(workdir: &VfsPath, version: &VersionData) -> Result<CategoryUnitCollection> {
    read_json(&resolve_bundle_path(workdir, &version.categories.path)?)
}

pub fn read_category_sentences(
    workdir: &VfsPath,
    category: &CategoryUnit,
) -> Result<BundleSentenceCollection> {
    read_json(&resolve_bundle_path(workdir, &category.path)?)
}

pub fn write_pretty_json<T>(path: &VfsPath, value: &T) -> Result<()>
where
    T: Serialize,
{
    crate::util::fs::write_pretty_json(path, value)
}

fn read_json<T>(path: &VfsPath) -> Result<T>
where
    T: DeserializeOwned,
{
    let mut file = path.open_file()?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Ok(serde_json::from_slice(&buf)?)
}

fn resolve_bundle_path(workdir: &VfsPath, path: &str) -> Result<VfsPath> {
    let trimmed = path.trim_start_matches("./");
    Ok(workdir.join(trimmed)?)
}
