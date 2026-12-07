/// A bundle category.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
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
    #[cfg_attr(feature = "schemars", schemars(extend("format" = "date-time")))]
    pub created_at: String,
    /// RFC3339 last update time.
    #[cfg_attr(feature = "schemars", schemars(extend("format" = "date-time")))]
    pub updated_at: String,
    /// Relative sentence file path.
    pub path: String,
}

pub type Categories = Vec<Category>;
