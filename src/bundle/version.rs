use semver::Version;
use serde::{Deserialize, Serialize};

use crate::bundle::category::CategoryUnitCollection;
use crate::error::{HitokotoError, Result};
use crate::util::time::timestamp_millis;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriesRecord {
    pub path: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceRecord {
    pub name: String,
    pub key: String,
    pub path: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionData {
    pub protocol_version: String,
    pub bundle_version: String,
    pub updated_at: i64,
    pub categories: CategoriesRecord,
    pub sentences: Vec<SentenceRecord>,
}

impl VersionData {
    pub fn default_initial() -> Self {
        Self {
            protocol_version: "1.0.0".to_string(),
            bundle_version: "1.0.0".to_string(),
            updated_at: 0,
            categories: CategoriesRecord {
                path: "./categories.json".to_string(),
                timestamp: 0,
            },
            sentences: Vec::new(),
        }
    }

    pub fn step_patch(&mut self) -> Result<()> {
        let mut version = Version::parse(&self.bundle_version)
            .map_err(|err| HitokotoError::Other(format!("parse bundle version: {err}")))?;
        version.patch += 1;
        version.pre = semver::Prerelease::EMPTY;
        version.build = semver::BuildMetadata::EMPTY;
        self.bundle_version = version.to_string();
        Ok(())
    }

    pub fn update_categories_record(&mut self, categories: &CategoryUnitCollection) {
        let timestamp = timestamp_millis();
        let mut next = Vec::with_capacity(categories.len());

        for category in categories {
            match self.sentences.iter().find(|unit| {
                unit.key == category.category.key
                    && unit.name == category.category.name
                    && unit.path == category.path
            }) {
                Some(existing) => next.push(existing.clone()),
                None => next.push(SentenceRecord {
                    name: category.category.name.clone(),
                    key: category.category.key.clone(),
                    path: category.path.clone(),
                    timestamp,
                }),
            }
        }

        self.sentences = next;
        self.categories.timestamp = timestamp;
        self.updated_at = timestamp;
    }

    pub fn update_sentence_record(&mut self, key: &str) -> Result<()> {
        let timestamp = timestamp_millis();
        let unit = self
            .sentences
            .iter_mut()
            .find(|unit| unit.key == key)
            .ok_or_else(|| {
                HitokotoError::Other(format!("the key {key} does not exist in version data"))
            })?;
        unit.timestamp = timestamp;
        self.updated_at = timestamp;
        Ok(())
    }
}
