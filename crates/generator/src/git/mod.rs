mod auth;
mod cli;

use crate::config::Git;
pub use auth::GitAuth;
pub use cli::GitCli;
use snafu::Snafu;

#[derive(Debug, Snafu)]
pub enum GitError {
    #[snafu(display("cannot run git {op}: {source}"))]
    Spawn {
        op: &'static str,
        source: std::io::Error,
    },
    #[snafu(display("git {op} failed ({status:?}): {stderr}"))]
    Command {
        op: &'static str,
        status: Option<i32>,
        stderr: String,
    },
    #[snafu(display("git 2.31 or newer is required"))]
    Version,
    #[snafu(display("git URL must not contain embedded credentials"))]
    CredentialsInUrl,
    #[snafu(display("invalid SSH private key or passphrase"))]
    PrivateKey,
    #[snafu(display("cannot prepare temporary SSH identity: {source}"))]
    IdentityFile { source: std::io::Error },
    #[snafu(display("git branch or release tag is invalid"))]
    InvalidRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitSignature {
    pub name: String,
    pub email: String,
}

impl From<&Git> for GitSignature {
    fn from(config: &Git) -> Self {
        Self {
            name: config.name.clone(),
            email: config.email.clone(),
        }
    }
}
