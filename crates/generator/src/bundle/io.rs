use std::io::{Read as _, Write as _};

use hitokoto_bundle_schema::{
    json,
    v1::{Categories, Category, RecordPath, Sentences, VersionData},
};
use serde::{Serialize, de::DeserializeOwned};
use vfs::VfsPath;

use super::{BundleError, Result};

pub fn resolve_bundle_path(workdir: &VfsPath, path: &str) -> Result<VfsPath> {
    let relative =
        RecordPath::try_from(path).map_err(|_| BundleError::Path { path: path.into() })?;
    Ok(workdir.join(relative.as_relative())?)
}
pub fn read_version_json(workdir: &VfsPath) -> Result<VersionData> {
    let version: VersionData = read_json(&workdir.join("version.json")?)?;
    if !semver::Version::parse(&version.protocol_version)
        .is_ok_and(|v| v.major == 1 && v.minor == 0 && v.pre.is_empty())
    {
        return Err(BundleError::Protocol {
            version: version.protocol_version,
        });
    }
    Ok(version)
}
pub fn write_version_json(workdir: &VfsPath, version: &VersionData) -> Result<()> {
    write_pretty_json(&workdir.join("version.json")?, version)
}
pub fn read_category_list(workdir: &VfsPath, version: &VersionData) -> Result<Categories> {
    read_json(&resolve_bundle_path(workdir, &version.categories.path)?)
}
pub fn read_category_sentences(workdir: &VfsPath, category: &Category) -> Result<Sentences> {
    read_json(&resolve_bundle_path(workdir, &category.path)?)
}
pub fn read_json<T: DeserializeOwned>(path: &VfsPath) -> Result<T> {
    let mut buf = Vec::new();
    path.open_file()?.read_to_end(&mut buf)?;
    Ok(serde_json::from_slice(&buf)?)
}
pub fn write_pretty_json<T: Serialize + ?Sized>(path: &VfsPath, value: &T) -> Result<()> {
    let parent = path.parent();
    if !parent.is_root() {
        parent.create_dir_all()?;
    }
    path.create_file()?.write_all(&json::to_vec(value)?)?;
    Ok(())
}
