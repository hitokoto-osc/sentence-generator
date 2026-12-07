/// A bundle category.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    specta::Type,
    schemars::JsonSchema,
)]
pub struct Category {
    /// Category identifier.
    pub id: u32,
    /// Display name.
    pub name: String,
    /// Category description.
    pub desc: String,
    /// Category key.
    pub key: String,
    /// RFC3339 creation time.
    #[schemars(extend("format" = "date-time"))]
    pub created_at: String,
    /// RFC3339 last update time.
    #[schemars(extend("format" = "date-time"))]
    pub updated_at: String,
    /// Relative sentence file path.
    pub path: String,
}

pub type Categories = Vec<Category>;
