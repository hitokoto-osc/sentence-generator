pub mod gix_backend;
pub mod ssh_env;

use std::path::Path;

use secrecy::SecretString;

use crate::config::{AppConfig, GitDriver};
use crate::error::{HitokotoError, Result};

#[derive(Debug, Clone)]
pub enum GitAuth {
    Ssh {
        user: String,
        private_key_pem: Option<SecretString>,
        passphrase: Option<SecretString>,
    },
    HttpBasic {
        username: String,
        password: SecretString,
    },
}

impl GitAuth {
    pub fn from_config(config: &AppConfig) -> Result<Self> {
        match &config.git_driver {
            GitDriver::Ssh => Ok(Self::Ssh {
                user: config
                    .git_ssh_user
                    .clone()
                    .unwrap_or_else(|| "git".to_string()),
                private_key_pem: config.git_ssh_private_key.clone(),
                passphrase: config.git_ssh_password.clone(),
            }),
            GitDriver::Http => Ok(Self::HttpBasic {
                username: config.git_http_user.clone().ok_or_else(|| {
                    HitokotoError::Config("git_http_user is required for http git auth".into())
                })?,
                password: config.git_http_password.clone().ok_or_else(|| {
                    HitokotoError::Config(
                        "git_http_password is required for http git auth".into(),
                    )
                })?,
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitSignature {
    pub name: String,
    pub email: String,
}

impl GitSignature {
    pub fn from_config(config: &AppConfig) -> Self {
        Self {
            name: config.git_name.clone(),
            email: config.git_email.clone(),
        }
    }
}

pub trait GitClient: Send + Sync {
    fn clone_repo(&self, url: &str, dest: &Path, auth: &GitAuth) -> Result<()>;
    fn sync_hard_reset(&self, workdir: &Path, branch: &str, auth: &GitAuth) -> Result<()>;
    fn add_all_commit(
        &self,
        workdir: &Path,
        message: &str,
        sig: &GitSignature,
    ) -> Result<gix::ObjectId>;
    fn annotated_tag(
        &self,
        workdir: &Path,
        tag: &str,
        message: &str,
        sig: &GitSignature,
    ) -> Result<gix::ObjectId>;
    fn push_commits_and_tags(&self, workdir: &Path, auth: &GitAuth) -> Result<()>;
}

pub fn build() -> Box<dyn GitClient> {
    Box::new(gix_backend::GixGitClient)
}
