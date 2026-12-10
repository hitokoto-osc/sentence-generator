use std::path::PathBuf;

use secrecy::SecretString;
use serde::Deserialize;
use snafu::Snafu;

pub mod loader;

#[derive(Debug, Snafu)]
pub enum ConfigError {
    #[snafu(display("cannot read configuration: {source}"))]
    Read { source: std::io::Error },
    #[snafu(display("invalid configuration TOML"))]
    Parse,
    #[snafu(display("missing or invalid configuration field: {field}"))]
    Field { field: String },
    #[snafu(display("configuration field {field} must be positive"))]
    NonPositive { field: &'static str },
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub core: Core,
    pub database: Database,
    pub git: Git,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Core {
    #[serde(default = "interval")]
    pub interval: u64,
    #[serde(default = "max_failures")]
    pub max_failures: u32,
    pub workdir: PathBuf,
    pub remote_repository: String,
}
fn interval() -> u64 {
    1800
}
fn max_failures() -> u32 {
    5
}

#[derive(Debug, Clone, Deserialize)]
pub struct Database {
    pub driver: DbDriver,
    pub host: String,
    pub port: u16,
    pub user: String,
    #[serde(default)]
    pub password: SecretString,
    pub database: String,
    #[serde(default = "charset")]
    pub charset: String,
    #[serde(default)]
    pub ssl_mode: DbSslMode,
    pub category_table_name: String,
    pub sentences_table_name: String,
    #[serde(default = "record_profile")]
    pub record_profile: String,
}
fn charset() -> String {
    "utf8mb4".into()
}
fn record_profile() -> String {
    "legacy".into()
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DbDriver {
    Mysql,
    Postgres,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DbSslMode {
    Disabled,
    #[default]
    Preferred,
    Required,
    VerifyCa,
    VerifyIdentity,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Git {
    pub name: String,
    pub email: String,
    pub branch: String,
    pub driver: GitDriver,
    #[serde(default)]
    pub ssh: Ssh,
    #[serde(default)]
    pub http: Http,
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum GitDriver {
    Ssh,
    Http,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Ssh {
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub private_key: SecretString,
    #[serde(default)]
    pub password: SecretString,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Http {
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: SecretString,
}
