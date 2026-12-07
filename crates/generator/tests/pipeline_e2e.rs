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
