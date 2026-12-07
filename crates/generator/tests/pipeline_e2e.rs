#[path = "support/bundle.rs"]
mod bundle_fixtures;
#[path = "support/repos.rs"]
mod repos;
#[path = "support/store.rs"]
mod store_fixtures;
use bundle_fixtures::{category, sentence};
use hitokoto_sentence_generator::{
    bundle::{state::BundleState, version},
    config::loader,
    ctx::AppContext,
    git::GitCli,
    store::{LegacyTransformer, SeaOrmSource, tables::TableNames},
    task::pipeline,
};
use repos::{Repos, git};
use sea_orm::{ConnectionTrait, Database};
use vfs::{PhysicalFS, VfsPath};

async fn setup() -> (Repos, AppContext, sea_orm::DatabaseConnection) {
    let r = Repos::new();
    let categories = vec![category(1, "a", "Anime")];
    let mut v = version::initial();
    version::update_categories_record(&mut v, &categories, 100);
    let state = BundleState {
        version: v,
        categories,
        sentences: [("a".into(), vec![sentence(1, "a", "hello <>&😀")])].into(),
    };
    state
        .write(&VfsPath::new(PhysicalFS::new(&r.seed)))
        .unwrap();
    r.publish_initial();
    let client = GitCli::try_new().await.unwrap();
    client
        .clone_repo(&r.url, &r.work, "master", &r.auth)
        .await
        .unwrap();
    let config =
        loader::from_sources(include_str!("../../../data/config.example.toml"), []).unwrap();
    let mut config = config;
    config.core.workdir = r.work.clone();
    config.core.remote_repository = r.url.clone();
    config.git.name = r.sig.name.clone();
    config.git.email = r.sig.email.clone();
    config.git.branch = "master".into();
    config.git.driver = hitokoto_sentence_generator::config::GitDriver::Ssh;
    config.git.ssh = Default::default();
    let db = Database::connect("sqlite::memory:").await.unwrap();
    store_fixtures::seed(&db).await;
    let bundle_fs = VfsPath::new(PhysicalFS::new(&r.work));
    let ctx = AppContext {
        config,
        git: client,
        bundle_fs,
        db: Box::new(SeaOrmSource::new(
            db.clone(),
            TableNames::try_new("test_categories", "test_sentences").unwrap(),
            LegacyTransformer,
        )),
    };
    (r, ctx, db)
}

#[tokio::test]
async fn unchanged_then_sentence_change_then_category_change() {
    let (r, ctx, db) = setup().await;
    let initial = git(&r.origin, &["rev-parse", "HEAD"]);
    assert!(!pipeline::run_once(&ctx, false, 200).await.unwrap());
    assert_eq!(git(&r.origin, &["rev-parse", "HEAD"]), initial);
    assert_eq!(git(&r.work, &["status", "--porcelain"]), "");
    db.execute_unprepared("UPDATE test_sentences SET hitokoto='new <>&😀' WHERE id=1")
        .await
        .unwrap();
    assert!(pipeline::run_once(&ctx, false, 200).await.unwrap());
    assert_eq!(
        git(&r.origin, &["log", "-1", "--format=%s"]),
        "build: v1.0.1"
    );
    let first = BundleState::load(&ctx.bundle_fs).unwrap();
    assert_eq!(first.version.updated_at, 200);
    assert_eq!(first.version.categories.timestamp, 100);
    assert_eq!(first.version.sentences[0].timestamp, 200);
    assert_eq!(
        std::fs::read_to_string(r.work.join("sentences/a.json")).unwrap(),
        include_str!("fixtures/pipeline-sentence.json")
    );

    db.execute_unprepared("UPDATE test_categories SET name='Animated' WHERE id=1")
        .await
        .unwrap();
    db.execute_unprepared("UPDATE test_sentences SET hitokoto='latest' WHERE id=1")
        .await
        .unwrap();
    assert!(pipeline::run_once(&ctx, false, 300).await.unwrap());
    assert_eq!(
        git(&r.origin, &["log", "-1", "--format=%s"]),
        "build: v1.0.2"
    );
    assert_eq!(
        std::fs::read_to_string(r.work.join("version.json")).unwrap(),
        include_str!("fixtures/pipeline-version.json")
    );
    assert_eq!(
        std::fs::read_to_string(r.work.join("categories.json")).unwrap(),
        include_str!("fixtures/pipeline-category.json")
    );
    let mut projected = BundleState::load(&ctx.bundle_fs).unwrap().version;
    projected.protocol_version = "1.0.0".into();
    projected.categories.sha256 = None;
    projected.categories.size = None;
    for record in &mut projected.sentences {
        record.sha256 = None;
        record.size = None;
    }
    assert_eq!(
        hitokoto_bundle_schema::json::to_vec(&projected).unwrap(),
        include_bytes!("fixtures/pipeline-version-v1.json")
    );
    let second = BundleState::load(&ctx.bundle_fs).unwrap();
    assert_eq!(second.sentences["a"][0].hitokoto, "latest");
    assert!(!pipeline::run_once(&ctx, false, 400).await.unwrap());
}

#[tokio::test]
async fn shadow_writes_without_commit_or_push() {
    let (r, ctx, db) = setup().await;
    let initial = git(&r.origin, &["rev-parse", "HEAD"]);
    db.execute_unprepared("UPDATE test_sentences SET hitokoto='shadow'")
        .await
        .unwrap();
    assert!(pipeline::run_once(&ctx, true, 200).await.unwrap());
    assert_eq!(git(&r.origin, &["rev-parse", "HEAD"]), initial);
    assert_eq!(git(&r.work, &["rev-parse", "HEAD"]), initial);
    assert!(git(&r.work, &["status", "--porcelain"]).contains("sentences/a.json"));
}

#[tokio::test]
async fn orphan_type_and_removed_category_preserve_old_file() {
    let (r, ctx, db) = setup().await;
    db.execute_unprepared("INSERT INTO test_sentences VALUES (2,'uuid-2','orphan','z','source',NULL,'creator',0,0,'web',1468605909)").await.unwrap();
    assert!(pipeline::run_once(&ctx, false, 200).await.unwrap());
    let orphan = r.work.join("sentences/z.json");
    assert!(orphan.exists());
    assert!(!pipeline::run_once(&ctx, false, 250).await.unwrap());
    let previous = std::fs::read(r.work.join("sentences/a.json")).unwrap();
    db.execute_unprepared("DELETE FROM test_categories WHERE id=1")
        .await
        .unwrap();
    db.execute_unprepared("DELETE FROM test_sentences WHERE id=1")
        .await
        .unwrap();
    assert!(pipeline::run_once(&ctx, false, 300).await.unwrap());
    assert_eq!(
        std::fs::read(r.work.join("sentences/a.json")).unwrap(),
        previous
    );
    assert!(orphan.exists());
    assert!(!pipeline::run_once(&ctx, false, 400).await.unwrap());
}

#[tokio::test]
async fn failed_transform_does_not_publish_or_write_partial_bundle() {
    let (r, ctx, db) = setup().await;
    let initial = git(&r.origin, &["rev-parse", "HEAD"]);
    db.execute_unprepared("UPDATE test_sentences SET uuid=NULL WHERE id=1")
        .await
        .unwrap();
    assert!(matches!(
        pipeline::run_once(&ctx, false, 200).await,
        Err(hitokoto_sentence_generator::HitokotoError::Store {
            source: hitokoto_sentence_generator::store::StoreError::Transform { .. }
        })
    ));
    assert_eq!(git(&r.origin, &["rev-parse", "HEAD"]), initial);
    assert_eq!(git(&r.work, &["status", "--porcelain"]), "");
}

// Exercise the actual binary, including configuration, initial clone, DB
// connection and bundle writes. External tests run only against the dedicated
// local fixture database, sequentially after the store probes.
async fn external_generator(driver: &str, variable: &str) {
    let url = url::Url::parse(&std::env::var(variable).expect("disposable test DB URL"))
        .expect("valid fixture URL");
    assert_eq!(url.path(), "/hitokoto_test");
    assert!(matches!(url.host_str(), Some("127.0.0.1" | "localhost")));
    let mut options = sea_orm::ConnectOptions::new(url.as_str());
    if driver == "mysql" {
        options.map_sqlx_mysql_opts(|o| o.timezone(None).charset("utf8mb4"));
    }
    let db = Database::connect(options).await.unwrap();
    store_fixtures::seed(&db).await;
    db.execute_unprepared("UPDATE test_categories SET name='Animated', created_at=created_at, updated_at=updated_at WHERE id=1")
        .await
        .unwrap();
    db.execute_unprepared("UPDATE test_sentences SET hitokoto='new <>&😀' WHERE id=1")
        .await
        .unwrap();
    let id = if driver == "mysql" {
        // Exercise the largest unsigned protocol ID, beyond signed INT range.
        db.execute_unprepared(
            "UPDATE test_sentences SET id=4294967295, uuid='uuid-4294967295' WHERE id=1",
        )
        .await
        .unwrap();
        u32::MAX
    } else {
        1
    };

    let r = Repos::new();
    let categories = vec![category(1, "a", "Anime")];
    let mut v = version::initial();
    version::update_categories_record(&mut v, &categories, 100);
    BundleState {
        version: v,
        categories,
        sentences: [("a".into(), vec![sentence(1, "a", "hello <>&😀")])].into(),
    }
    .write(&VfsPath::new(PhysicalFS::new(&r.seed)))
    .unwrap();
    r.publish_initial();
    let initial = git(&r.origin, &["rev-parse", "HEAD"]);
    let cwd = r._dir.path().join("cli");
    std::fs::create_dir(&cwd).unwrap();
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_generator"));
    command
        .current_dir(&cwd)
        .args(["start", "--once", "--no-push"]);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("SENTENCE_GENERATOR_") {
            command.env_remove(key);
        }
    }
    command
        .env("SENTENCE_GENERATOR_DATABASE_DRIVER", driver)
        .env("SENTENCE_GENERATOR_DATABASE_HOST", url.host_str().unwrap())
        .env(
            "SENTENCE_GENERATOR_DATABASE_PORT",
            url.port().unwrap().to_string(),
        )
        .env("SENTENCE_GENERATOR_DATABASE_USER", url.username())
        .env(
            "SENTENCE_GENERATOR_DATABASE_PASSWORD",
            url.password().unwrap_or_default(),
        )
        .env("SENTENCE_GENERATOR_DATABASE_DATABASE", "hitokoto_test")
        .env("SENTENCE_GENERATOR_DATABASE_CHARSET", "utf8mb4")
        .env(
            "SENTENCE_GENERATOR_DATABASE_CATEGORY_TABLE_NAME",
            "test_categories",
        )
        .env(
            "SENTENCE_GENERATOR_DATABASE_SENTENCES_TABLE_NAME",
            "test_sentences",
        )
        .env("SENTENCE_GENERATOR_CORE_WORKDIR", &r.work)
        .env("SENTENCE_GENERATOR_CORE_REMOTE_REPOSITORY", &r.url)
        .env("SENTENCE_GENERATOR_GIT_NAME", &r.sig.name)
        .env("SENTENCE_GENERATOR_GIT_EMAIL", &r.sig.email)
        .env("SENTENCE_GENERATOR_GIT_BRANCH", "master")
        .env("SENTENCE_GENERATOR_GIT_DRIVER", "ssh");
    let output = command.output().await.unwrap();
    assert!(
        output.status.success(),
        "generator failed: {} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(cwd.join("data/init.lock").is_file());
    assert_eq!(git(&r.origin, &["rev-parse", "HEAD"]), initial);
    assert_eq!(git(&r.work, &["rev-parse", "HEAD"]), initial);
    assert!(git(&r.work, &["tag", "--list"]).is_empty());
    assert!(git(&r.origin, &["tag", "--list"]).is_empty());
    assert_eq!(
        std::fs::read_to_string(r.work.join("categories.json")).unwrap(),
        include_str!("fixtures/pipeline-category.json")
    );
    let expected = include_str!("fixtures/pipeline-sentence.json")
        .replace("\"id\": 1", &format!("\"id\": {id}"))
        .replace("uuid-1", &format!("uuid-{id}"));
    assert_eq!(
        std::fs::read_to_string(r.work.join("sentences/a.json")).unwrap(),
        expected
    );
    let state = BundleState::load(&VfsPath::new(PhysicalFS::new(&r.work))).unwrap();
    assert_eq!(state.version.bundle_version, "1.0.1");
    assert_eq!(state.version.protocol_version, "1.0.1");
    assert!(state.version.categories.sha256.is_some());
    assert!(state.version.sentences[0].sha256.is_some());
    assert!(state.version.updated_at > 100);
    assert_eq!(state.version.categories.timestamp, state.version.updated_at);
    assert_eq!(
        state.version.sentences[0].timestamp,
        state.version.updated_at
    );
    assert_eq!(state.sentences["a"][0].id, id);
}

#[tokio::test]
#[ignore = "requires a disposable MySQL test server"]
async fn mysql_generator() {
    external_generator("mysql", "HITOKOTO_TEST_MYSQL").await;
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL test server"]
async fn postgres_generator() {
    external_generator("postgres", "HITOKOTO_TEST_POSTGRES").await;
}
