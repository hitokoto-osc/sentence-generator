use hitokoto_sentence_generator::config::{ConfigError, DbDriver, DbSslMode, GitDriver, loader};
use secrecy::ExposeSecret as _;
use std::{fs, path::Path};

const CONFIG: &str = r#"
[Core]
Interval=90
Workdir="./data/sentences"
Remote_Repository="git@example.com:org/repo.git"
[DATABASE]
Driver="mysql"
Host="127.0.0.1"
Port="3306"
User="root"
Password=""
Database="hitokoto"
Category_Table_Name="hitokoto_categories"
Sentences_Table_Name="hitokoto_sentence"
[git]
Name="Hitokoto Bot"
email="bot@example.com"
branch="master"
driver="ssh"
[git.ssh]
private_key=""
"#;

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (format!("SENTENCE_GENERATOR_{k}"), v.to_string()))
        .collect()
}

#[test]
fn nested_case_insensitive_and_string_port() {
    let c = loader::from_sources(CONFIG, []).unwrap();
    assert_eq!(c.core.interval, 90);
    assert_eq!(c.database.port, 3306);
    assert_eq!(c.database.driver, DbDriver::Mysql);
    assert_eq!(c.database.sentences_table_name, "hitokoto_sentence");
    assert_eq!(c.git.driver, GitDriver::Ssh);
    assert_eq!(c.git.name, "Hitokoto Bot");
    assert_eq!(c.core.max_failures, 5);
    assert_eq!(c.database.ssl_mode, DbSslMode::Preferred);
    assert_eq!(c.database.record_profile, "legacy");
}

#[test]
fn only_env() {
    let c = loader::from_sources(
        "",
        env(&[
            ("CORE_WORKDIR", "./data/sentences"),
            ("CORE_REMOTE_REPOSITORY", "file:///repo"),
            ("DATABASE_HOST", "localhost"),
            ("DATABASE_PORT", "5432"),
            ("DATABASE_DRIVER", "postgres"),
            ("DATABASE_USER", "test"),
            ("DATABASE_DATABASE", "test"),
            ("DATABASE_CATEGORY_TABLE_NAME", "cats"),
            ("DATABASE_SENTENCES_TABLE_NAME", "sentences"),
            ("GIT_NAME", "bot"),
            ("GIT_EMAIL", "bot@example.com"),
            ("GIT_BRANCH", "master"),
            ("GIT_DRIVER", "http"),
            ("GIT_HTTP_USER", "test"),
            ("GIT_HTTP_PASSWORD", "synthetic"),
        ]),
    )
    .unwrap();
    assert_eq!(c.core.interval, 1800);
    assert_eq!(c.database.driver, DbDriver::Postgres);
    assert_eq!(c.database.ssl_mode, DbSslMode::Preferred);
    assert_eq!(c.git.http.password.expose_secret(), "synthetic");
}

#[test]
fn env_overrides_toml() {
    let c = loader::from_sources(
        CONFIG,
        env(&[
            ("DATABASE_PORT", "5432"),
            ("DATABASE_DRIVER", "postgres"),
            ("GIT_SSH_PRIVATE_KEY", "synthetic\nline"),
            ("CORE_INTERVAL", "30"),
        ]),
    )
    .unwrap();
    assert_eq!(c.database.port, 5432);
    assert_eq!(c.database.driver, DbDriver::Postgres);
    assert_eq!(c.core.interval, 30);
    assert_eq!(c.git.ssh.private_key.expose_secret(), "synthetic\nline");
}

#[test]
fn path_priority_and_integer_port() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("data")).unwrap();
    fs::write(
        dir.path().join("data/config.toml"),
        CONFIG.replace("Interval=90", "Interval=60"),
    )
    .unwrap();
    assert_eq!(
        loader::load_from(dir.path(), None, [])
            .unwrap()
            .core
            .interval,
        60
    );
    fs::write(
        dir.path().join("config.toml"),
        CONFIG.replace("Port=\"3306\"", "Port=3307"),
    )
    .unwrap();
    assert_eq!(
        loader::load_from(dir.path(), None, [])
            .unwrap()
            .database
            .port,
        3307
    );
    fs::write(
        dir.path().join("explicit.toml"),
        CONFIG.replace("Interval=90", "Interval=42"),
    )
    .unwrap();
    assert_eq!(
        loader::load_from(dir.path(), Some(Path::new("explicit.toml")), [])
            .unwrap()
            .core
            .interval,
        42
    );
}

#[test]
fn missing_and_invalid_required_fields() {
    assert!(matches!(
        loader::from_sources("", []),
        Err(ConfigError::Field { .. })
    ));
    assert!(
        matches!(loader::from_sources(CONFIG,env(&[("DATABASE_PORT","not a number")])),Err(ConfigError::Field { field }) if field == "database.port")
    );
    assert!(matches!(
        loader::from_sources(CONFIG, env(&[("CORE_MAX_FAILURES", "0")])),
        Err(ConfigError::NonPositive {
            field: "core.max_failures"
        })
    ));
}

#[test]
fn ssl_mode_from_toml_and_env() {
    for (raw_value, expected) in [
        ("disabled", DbSslMode::Disabled),
        ("preferred", DbSslMode::Preferred),
        ("required", DbSslMode::Required),
        ("verify_ca", DbSslMode::VerifyCa),
        ("verify_identity", DbSslMode::VerifyIdentity),
    ] {
        let toml = CONFIG.replace(
            "Database=\"hitokoto\"",
            &format!("Database=\"hitokoto\"\nSSL_Mode=\"{raw_value}\""),
        );
        let c = loader::from_sources(&toml, []).unwrap();
        assert_eq!(c.database.ssl_mode, expected);
    }

    let c = loader::from_sources(CONFIG, env(&[("DATABASE_SSL_MODE", "disabled")])).unwrap();
    assert_eq!(c.database.ssl_mode, DbSslMode::Disabled);
}

#[test]
fn invalid_ssl_mode_returns_config_error() {
    let bad_toml = CONFIG.replace(
        "Database=\"hitokoto\"",
        "Database=\"hitokoto\"\nssl_mode=\"invalid\"",
    );
    assert!(matches!(
        loader::from_sources(&bad_toml, []),
        Err(ConfigError::Field { .. })
    ));
    assert!(matches!(
        loader::from_sources(CONFIG, env(&[("DATABASE_SSL_MODE", "invalid")])),
        Err(ConfigError::Field { .. })
    ));
}
