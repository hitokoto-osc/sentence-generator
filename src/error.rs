#[derive(thiserror::Error, Debug)]
pub enum HitokotoError {
    #[error("config error: {0}")]
    Config(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("git error: {0}")]
    Git(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("vfs error: {0}")]
    Vfs(#[from] vfs::VfsError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("semver error: {0}")]
    Semver(#[from] semver::Error),
    #[error("toml error: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("identifier rejected: {0}")]
    BadIdentifier(String),
    #[error("{0}")]
    Other(String),
}

pub type Result<T, E = HitokotoError> = std::result::Result<T, E>;
