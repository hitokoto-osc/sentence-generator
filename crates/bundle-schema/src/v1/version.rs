/// Index of the categories file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CategoriesRecord {
    /// Relative file path.
    pub path: String,
    /// Last changed, Unix milliseconds.
    pub timestamp: i64,
    /// SHA-256 of the original file bytes, standard base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Original file size in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Index of one category sentence file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SentenceRecord {
    /// Display name.
    pub name: String,
    /// Category key.
    pub key: String,
    /// Relative file path.
    pub path: String,
    /// Last changed, Unix milliseconds.
    pub timestamp: i64,
    /// SHA-256 of the original file bytes, standard base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Original file size in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

/// Bundle protocol and release metadata.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VersionData {
    /// Protocol version.
    pub protocol_version: String,
    /// Release version.
    pub bundle_version: String,
    /// Last release, Unix milliseconds.
    pub updated_at: i64,
    /// Category file index.
    pub categories: CategoriesRecord,
    /// Sentence file indexes.
    pub sentences: Vec<SentenceRecord>,
}
