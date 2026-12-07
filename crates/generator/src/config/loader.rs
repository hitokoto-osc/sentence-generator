use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::{
    config::AppConfig,
    error::{HitokotoError, Result},
};

const ENV_PREFIX: &str = "SENTENCE_GENERATOR_";

const LEGACY_KEY_MAP: &[(&str, &str)] = &[
    ("database.driver", "db_driver"),
    ("database.host", "db_host"),
    ("database.port", "db_port"),
    ("database.user", "db_user"),
    ("database.password", "db_password"),
    ("database.database", "db_database"),
    ("database.charset", "db_charset"),
    ("database.category_table_name", "db_category_table"),
    ("database.sentences_table_name", "db_sentence_table"),
    ("core.interval", "core_interval"),
    ("core.workdir", "core_workdir"),
    ("core.remote_repository", "core_remote_repository"),
    ("git.name", "git_name"),
    ("git.email", "git_email"),
    ("git.branch", "git_branch"),
    ("git.driver", "git_driver"),
    ("git.ssh.user", "git_ssh_user"),
    ("git.ssh.private_key", "git_ssh_private_key"),
    ("git.ssh.password", "git_ssh_password"),
    ("git.http.user", "git_http_user"),
    ("git.http.password", "git_http_password"),
];

pub fn load(cli_config_path: Option<&Path>) -> Result<AppConfig> {
    let mut values: HashMap<String, String> = HashMap::new();

    if let Some(path) = select_toml_path(cli_config_path) {
        load_toml_values(&path, &mut values)?;
    }

    load_dotenv_values(&mut values)?;

    for (key, value) in std::env::vars() {
        if key.starts_with(ENV_PREFIX) {
            values.insert(key, value);
        }
    }

    envy::prefixed(ENV_PREFIX)
        .from_iter::<_, AppConfig>(values)
        .map_err(|error| HitokotoError::Config(error.to_string()))
}

fn select_toml_path(cli_config_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = cli_config_path {
        return Some(path.to_path_buf());
    }

    ["config.toml", "data/config.toml"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

fn load_dotenv_values(values: &mut HashMap<String, String>) -> Result<()> {
    match dotenvy::from_path_iter(".env") {
        Ok(iter) => {
            for item in iter {
                let (key, value) =
                    item.map_err(|error| HitokotoError::Config(error.to_string()))?;
                values.insert(key, value);
            }
            Ok(())
        }
        Err(dotenvy::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(HitokotoError::Config(error.to_string())),
    }
}

fn load_toml_values(path: &Path, values: &mut HashMap<String, String>) -> Result<()> {
    let raw = std::fs::read_to_string(path)?;
    let parsed: toml::Value = raw.parse()?;
    let table = parsed
        .as_table()
        .ok_or_else(|| HitokotoError::Config("config TOML root must be a table".to_string()))?;

    for (key, value) in table {
        if let Some(scalar) = scalar_to_string(value) {
            insert_config_value(values, key, scalar);
        }
    }

    let mut nested = Vec::new();
    collect_nested_scalars(None, &parsed, &mut nested);
    for (path, scalar) in nested {
        if let Some(flat_key) = legacy_key(&path) {
            insert_config_value(values, flat_key, scalar);
        }
    }

    Ok(())
}

fn collect_nested_scalars(
    prefix: Option<&str>,
    value: &toml::Value,
    output: &mut Vec<(String, String)>,
) {
    let Some(table) = value.as_table() else {
        return;
    };

    for (key, value) in table {
        let path = match prefix {
            Some(prefix) => format!("{prefix}.{key}"),
            None => key.to_string(),
        };

        if let Some(scalar) = scalar_to_string(value) {
            if prefix.is_some() {
                output.push((path, scalar));
            }
        } else {
            collect_nested_scalars(Some(&path), value, output);
        }
    }
}

fn legacy_key(path: &str) -> Option<&'static str> {
    let normalized = path.to_ascii_lowercase();
    LEGACY_KEY_MAP
        .iter()
        .find_map(|(legacy, flat)| (*legacy == normalized).then_some(*flat))
}

fn insert_config_value(values: &mut HashMap<String, String>, flat_key: &str, value: String) {
    let env_key = format!("{ENV_PREFIX}{}", flat_key.to_ascii_uppercase());
    values.entry(env_key).or_insert(value);
}

fn scalar_to_string(value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::String(value) => Some(value.clone()),
        toml::Value::Integer(value) => Some(value.to_string()),
        toml::Value::Float(value) => Some(value.to_string()),
        toml::Value::Boolean(value) => Some(value.to_string()),
        toml::Value::Datetime(value) => Some(value.to_string()),
        toml::Value::Array(_) | toml::Value::Table(_) => None,
    }
}
