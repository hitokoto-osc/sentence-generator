use std::path::Path;

use snafu::ResultExt as _;
use toml::{Table, Value};

use super::{AppConfig, ConfigError, ReadSnafu};

const KEYS: &[&str] = &[
    "core.interval",
    "core.max_failures",
    "core.workdir",
    "core.remote_repository",
    "database.driver",
    "database.host",
    "database.port",
    "database.user",
    "database.password",
    "database.database",
    "database.charset",
    "database.ssl_mode",
    "database.category_table_name",
    "database.sentences_table_name",
    "database.record_profile",
    "git.name",
    "git.email",
    "git.branch",
    "git.driver",
    "git.ssh.user",
    "git.ssh.private_key",
    "git.ssh.password",
    "git.http.user",
    "git.http.password",
];

pub fn load(cli_config_path: Option<&Path>) -> Result<AppConfig, ConfigError> {
    load_from(Path::new("."), cli_config_path, std::env::vars())
}

pub fn load_from(
    base: &Path,
    explicit: Option<&Path>,
    env: impl IntoIterator<Item = (String, String)>,
) -> Result<AppConfig, ConfigError> {
    let file = explicit.map(|p| base.join(p)).or_else(|| {
        ["config.toml", "data/config.toml"]
            .iter()
            .map(|p| base.join(p))
            .find(|p| p.is_file())
    });
    let raw = match file {
        Some(path) => std::fs::read_to_string(path).context(ReadSnafu)?,
        None => String::new(),
    };
    from_sources(&raw, env)
}

fn normalize(table: Table) -> Result<Table, ConfigError> {
    let mut result = Table::new();
    for (key, value) in table {
        let value = match value {
            Value::Table(t) => Value::Table(normalize(t)?),
            v => v,
        };
        if result.insert(key.to_ascii_lowercase(), value).is_some() {
            return Err(ConfigError::Parse);
        }
    }
    Ok(result)
}

fn insert(table: &mut Table, path: &str, value: Value) -> Result<(), ConfigError> {
    if let Some((head, tail)) = path.split_once('.') {
        let entry = table
            .entry(head.to_owned())
            .or_insert_with(|| Value::Table(Table::new()));
        let child = entry
            .as_table_mut()
            .ok_or_else(|| ConfigError::Field { field: head.into() })?;
        insert(child, tail, value)
    } else {
        table.insert(path.into(), value);
        Ok(())
    }
}

pub fn from_sources(
    raw: &str,
    env: impl IntoIterator<Item = (String, String)>,
) -> Result<AppConfig, ConfigError> {
    let mut table = normalize(raw.parse::<Table>().map_err(|_| ConfigError::Parse)?)?;
    for (key, value) in env {
        if let Some(path) = KEYS.iter().find(|path| {
            format!(
                "SENTENCE_GENERATOR_{}",
                path.replace('.', "_").to_ascii_uppercase()
            ) == key
        }) {
            insert(&mut table, path, Value::String(value))?;
        }
    }
    for (section, key) in [
        ("database", "port"),
        ("core", "interval"),
        ("core", "max_failures"),
    ] {
        if let Some(value) = table
            .get_mut(section)
            .and_then(Value::as_table_mut)
            .and_then(|t| t.get_mut(key))
            && let Value::String(s) = value
        {
            *value = Value::Integer(s.parse().map_err(|_| ConfigError::Field {
                field: format!("{section}.{key}"),
            })?);
        }
    }
    for path in [
        "core.workdir",
        "core.remote_repository",
        "database.driver",
        "database.host",
        "database.port",
        "database.user",
        "database.database",
        "database.category_table_name",
        "database.sentences_table_name",
        "git.name",
        "git.email",
        "git.branch",
        "git.driver",
    ] {
        let (section, key) = path.split_once('.').expect("required keys have a section");
        let value = table.get(section).and_then(|v| v.get(key));
        if value.is_none() || value.and_then(Value::as_str).is_some_and(|s| s.is_empty()) {
            return Err(ConfigError::Field { field: path.into() });
        }
    }
    // TOML errors can embed raw values, so expose only the failing field path.
    let config: AppConfig = Value::Table(table)
        .try_into()
        .map_err(|_: toml::de::Error| ConfigError::Field {
            field: "configuration (check required keys and value types)".into(),
        })?;
    if config.core.interval == 0 {
        return Err(ConfigError::NonPositive {
            field: "core.interval",
        });
    }
    if config.core.max_failures == 0 {
        return Err(ConfigError::NonPositive {
            field: "core.max_failures",
        });
    }
    if config.database.port == 0 {
        return Err(ConfigError::NonPositive {
            field: "database.port",
        });
    }
    Ok(config)
}
