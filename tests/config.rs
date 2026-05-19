use std::path::Path;
use std::sync::{Mutex, OnceLock};

use hitokoto_sentence_generator::config::loader::load;
use hitokoto_sentence_generator::config::{DbDriver, GitDriver};

fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
}

#[test]
fn loads_env_only_config() {
    let _guard = env_lock();
    reset_env();
    set_required_env();

    let config = load(None).unwrap();

    assert_eq!(config.core_interval, 30);
    assert_eq!(config.db_driver, DbDriver::Mysql);
    assert_eq!(config.git_driver, GitDriver::Ssh);
    assert_eq!(config.db_category_table, "hitokoto_categories");
    assert_eq!(config.db_sentence_table, "hitokoto_sentence");

    reset_env();
}

#[test]
fn loads_flat_toml_config() {
    let _guard = env_lock();
    reset_env();

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, flat_toml()).unwrap();

    let config = load(Some(Path::new(&path))).unwrap();

    assert_eq!(config.core_interval, 90);
    assert_eq!(config.db_driver, DbDriver::Postgres);
    assert_eq!(config.db_port, 5432);

    reset_env();
}

#[test]
fn loads_nested_compat_toml_config() {
    let _guard = env_lock();
    reset_env();

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        r#"
[core]
interval = 120
workdir = "./data/sentences"
remote_repository = "git@example.com:org/repo.git"

[database]
driver = "mysql"
host = "127.0.0.1"
port = 3306
user = "root"
password = ""
database = "hitokoto"
category_table_name = "hitokoto_categories"
sentences_table_name = "hitokoto_sentence"

[git]
name = "Hitokoto Bot"
email = "bot@example.com"
branch = "master"
driver = "ssh"

[git.ssh]
user = "git"
"#,
    )
    .unwrap();

    let config = load(Some(Path::new(&path))).unwrap();

    assert_eq!(config.core_interval, 120);
    assert_eq!(config.db_driver, DbDriver::Mysql);
    assert_eq!(config.git_driver, GitDriver::Ssh);
    assert_eq!(config.db_category_table, "hitokoto_categories");

    reset_env();
}

#[test]
fn cli_config_path_overrides_default_config() {
    let _guard = env_lock();
    reset_env();

    let dir = tempfile::tempdir().unwrap();
    let explicit = dir.path().join("explicit.toml");
    std::fs::write(&explicit, flat_toml()).unwrap();

    let config = load(Some(Path::new(&explicit))).unwrap();

    assert_eq!(config.core_interval, 90);

    reset_env();
}

fn set_required_env() {
    set("SENTENCE_GENERATOR_CORE_INTERVAL", "30");
    set("SENTENCE_GENERATOR_CORE_WORKDIR", "./data/sentences");
    set(
        "SENTENCE_GENERATOR_CORE_REMOTE_REPOSITORY",
        "git@example.com:org/repo.git",
    );
    set("SENTENCE_GENERATOR_DB_DRIVER", "mysql");
    set("SENTENCE_GENERATOR_DB_HOST", "127.0.0.1");
    set("SENTENCE_GENERATOR_DB_PORT", "3306");
    set("SENTENCE_GENERATOR_DB_USER", "root");
    set("SENTENCE_GENERATOR_DB_PASSWORD", "");
    set("SENTENCE_GENERATOR_DB_DATABASE", "hitokoto");
    set("SENTENCE_GENERATOR_DB_CATEGORY_TABLE", "hitokoto_categories");
    set("SENTENCE_GENERATOR_DB_SENTENCE_TABLE", "hitokoto_sentence");
    set("SENTENCE_GENERATOR_GIT_NAME", "Hitokoto Bot");
    set("SENTENCE_GENERATOR_GIT_EMAIL", "bot@example.com");
    set("SENTENCE_GENERATOR_GIT_BRANCH", "master");
    set("SENTENCE_GENERATOR_GIT_DRIVER", "ssh");
    set("SENTENCE_GENERATOR_GIT_SSH_USER", "git");
}

fn reset_env() {
    for key in [
        "SENTENCE_GENERATOR_CORE_INTERVAL",
        "SENTENCE_GENERATOR_CORE_WORKDIR",
        "SENTENCE_GENERATOR_CORE_REMOTE_REPOSITORY",
        "SENTENCE_GENERATOR_DB_DRIVER",
        "SENTENCE_GENERATOR_DB_HOST",
        "SENTENCE_GENERATOR_DB_PORT",
        "SENTENCE_GENERATOR_DB_USER",
        "SENTENCE_GENERATOR_DB_PASSWORD",
        "SENTENCE_GENERATOR_DB_DATABASE",
        "SENTENCE_GENERATOR_DB_CATEGORY_TABLE",
        "SENTENCE_GENERATOR_DB_SENTENCE_TABLE",
        "SENTENCE_GENERATOR_GIT_NAME",
        "SENTENCE_GENERATOR_GIT_EMAIL",
        "SENTENCE_GENERATOR_GIT_BRANCH",
        "SENTENCE_GENERATOR_GIT_DRIVER",
        "SENTENCE_GENERATOR_GIT_SSH_USER",
        "SENTENCE_GENERATOR_GIT_SSH_PRIVATE_KEY",
        "SENTENCE_GENERATOR_GIT_SSH_PASSWORD",
        "SENTENCE_GENERATOR_GIT_HTTP_USER",
        "SENTENCE_GENERATOR_GIT_HTTP_PASSWORD",
        "SENTENCE_GENERATOR_DB_CHARSET",
    ] {
        unsafe {
            std::env::remove_var(key);
        }
    }
}

fn set(key: &str, value: &str) {
    unsafe {
        std::env::set_var(key, value);
    }
}

fn flat_toml() -> &'static str {
    r#"
core_interval = 90
core_workdir = "./data/sentences"
core_remote_repository = "git@example.com:org/repo.git"
db_driver = "postgres"
db_host = "127.0.0.1"
db_port = 5432
db_user = "postgres"
db_password = ""
db_database = "hitokoto"
db_category_table = "hitokoto_categories"
db_sentence_table = "hitokoto_sentence"
git_name = "Hitokoto Bot"
git_email = "bot@example.com"
git_branch = "master"
git_driver = "ssh"
git_ssh_user = "git"
"#
}
