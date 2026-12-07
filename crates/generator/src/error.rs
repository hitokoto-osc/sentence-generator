use snafu::Snafu;

use crate::{bundle::BundleError, config::ConfigError, git::GitError, store::StoreError};

#[derive(Debug, Snafu)]
pub enum HitokotoError {
    #[snafu(context(false), display("{source}"))]
    Config { source: ConfigError },
    #[snafu(context(false), display("{source}"))]
    Store { source: StoreError },
    #[snafu(context(false), display("{source}"))]
    Git { source: GitError },
    #[snafu(context(false), display("{source}"))]
    Bundle { source: BundleError },
    #[snafu(context(false), display("I/O error: {source}"))]
    Io { source: std::io::Error },
}

impl HitokotoError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Config { .. } => 2,
            Self::Store { .. } => 3,
            Self::Git { .. } => 4,
            Self::Bundle { .. } | Self::Io { .. } => 5,
        }
    }
}
pub type Result<T, E = HitokotoError> = std::result::Result<T, E>;
