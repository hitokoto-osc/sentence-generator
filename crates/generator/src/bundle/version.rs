use hitokoto_bundle_schema::v1::{CategoriesRecord, Category, SentenceRecord, VersionData};
use semver::{BuildMetadata, Prerelease, Version};

use super::{BundleError, Result};

pub fn initial() -> VersionData {
    VersionData {
        protocol_version: "1.0.0".into(),
        bundle_version: "1.0.0".into(),
        updated_at: 0,
        categories: CategoriesRecord {
            path: "./categories.json".into(),
            timestamp: 0,
            sha256: None,
            size: None,
        },
        sentences: Vec::new(),
    }
}
pub fn step_patch(version: &mut VersionData) -> Result<()> {
    let mut next = Version::parse(&version.bundle_version)?;
    next.patch = next
        .patch
        .checked_add(1)
        .ok_or(BundleError::VersionOverflow)?;
    next.pre = Prerelease::EMPTY;
    next.build = BuildMetadata::EMPTY;
    version.bundle_version = next.to_string();
    Ok(())
}
pub fn update_categories_record(version: &mut VersionData, categories: &[Category], now: i64) {
    version.sentences = categories
        .iter()
        .map(|category| {
            version
                .sentences
                .iter()
                .find(|r| {
                    r.key == category.key && r.name == category.name && r.path == category.path
                })
                .cloned()
                .unwrap_or_else(|| SentenceRecord {
                    name: category.name.clone(),
                    key: category.key.clone(),
                    path: category.path.clone(),
                    timestamp: now,
                    sha256: None,
                    size: None,
                })
        })
        .collect();
    version.categories.timestamp = now;
    version.updated_at = now;
}
pub fn update_sentence_record(version: &mut VersionData, key: &str, now: i64) {
    if let Some(record) = version.sentences.iter_mut().find(|r| r.key == key) {
        record.timestamp = now;
    }
    version.updated_at = now;
}
