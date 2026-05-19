use std::path::PathBuf;

use secrecy::SecretString;
use serde::{Deserialize, Deserializer};

pub mod loader;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub core_interval: u64,
    pub core_workdir: PathBuf,
    pub core_remote_repository: String,

    pub db_driver: DbDriver,
    pub db_host: String,
    pub db_port: u16,
    pub db_user: String,
    #[serde(default, deserialize_with = "deserialize_secret")]
    pub db_password: SecretString,
    pub db_database: String,
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub db_charset: Option<String>,
    pub db_category_table: String,
    pub db_sentence_table: String,

    pub git_name: String,
    pub git_email: String,
    pub git_branch: String,
    pub git_driver: GitDriver,
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub git_ssh_user: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_secret")]
    pub git_ssh_private_key: Option<SecretString>,
    #[serde(default, deserialize_with = "deserialize_optional_secret")]
    pub git_ssh_password: Option<SecretString>,
    #[serde(default, deserialize_with = "deserialize_optional_string")]
    pub git_http_user: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_secret")]
    pub git_http_password: Option<SecretString>,
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum DbDriver {
    Mysql,
    Postgres,
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum GitDriver {
    Ssh,
    Http,
}

fn deserialize_secret<'de, D>(deserializer: D) -> std::result::Result<SecretString, D::Error>
where
    D: Deserializer<'de>,
{
    String::deserialize(deserializer).map(SecretString::from)
}

fn deserialize_optional_secret<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<SecretString>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.and_then(|value| {
        let value = value.trim().to_string();
        if value.is_empty() {
            None
        } else {
            Some(SecretString::from(value))
        }
    }))
}

fn deserialize_optional_string<'de, D>(
    deserializer: D,
) -> std::result::Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    Ok(value.and_then(|value| {
        let value = value.trim().to_string();
        if value.is_empty() { None } else { Some(value) }
    }))
}
