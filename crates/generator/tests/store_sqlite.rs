#[path = "support/store.rs"]
mod fixtures;
use fixtures::seed;
use hitokoto_sentence_generator::{
    config::{Database as DbConfig, DbDriver, DbSslMode},
    store::{
        LegacyTransformer, RecordTransformer, SeaOrmSource, SentenceSource, StoreError,
        TransformError,
        record::legacy::{category::CategoryRecord, sentence::SentenceRecord},
        tables::TableNames,
    },
};
use sea_orm::{ConnectOptions, ConnectionTrait, Database, DatabaseConnection};
use time::OffsetDateTime;

async fn check(db: DatabaseConnection, source: SeaOrmSource<LegacyTransformer>) {
    let snapshot = source.snapshot().await.unwrap();
    assert_eq!(
        snapshot.categories[0].created_at,
        "2020-05-15T10:52:50.929Z"
    );
    assert_eq!(snapshot.categories[0].path, "./sentences/a.json");
    assert_eq!(snapshot.sentences[0].length, 10);
    assert_eq!(snapshot.sentences[0].from_who, None);
    assert_eq!(snapshot.sentences[0].created_at, "1468605909");
    db.execute_unprepared("UPDATE test_sentences SET uuid=NULL WHERE id=1")
        .await
        .unwrap();
    assert!(matches!(
        source.snapshot().await,
        Err(StoreError::Transform {
            source: TransformError {
                id: 1,
                field: "uuid",
                ..
            }
        })
    ));
}

#[tokio::test]
async fn sqlite_snapshot() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    seed(&db).await;
    let source = SeaOrmSource::new(
        db.clone(),
        TableNames::try_new("test_categories", "test_sentences").unwrap(),
        LegacyTransformer,
    );
    check(db, source).await;
}

async fn external(driver: DbDriver, var: &str) {
    let url = std::env::var(var).expect("disposable test DB URL");
    assert_eq!(url::Url::parse(&url).unwrap().path(), "/hitokoto_test");
    let mut options = ConnectOptions::new(url.clone());
    if driver == DbDriver::Mysql {
        options.map_sqlx_mysql_opts(|o| o.timezone(None));
    }
    let db = Database::connect(options).await.unwrap();
    seed(&db).await;
    let url = url::Url::parse(&url).unwrap();
    let config = DbConfig {
        driver,
        host: url.host_str().unwrap().into(),
        port: url.port().unwrap(),
        user: url.username().into(),
        password: url.password().unwrap_or_default().into(),
        database: url.path().trim_start_matches('/').into(),
        charset: "utf8mb4".into(),
        ssl_mode: DbSslMode::default(),
        category_table_name: "test_categories".into(),
        sentences_table_name: "test_sentences".into(),
        record_profile: "legacy".into(),
    };
    let source = SeaOrmSource::connect(&config).await.unwrap();
    check(db, source).await;
}

#[tokio::test]
#[ignore = "requires a disposable MySQL test server"]
async fn mysql_snapshot() {
    external(DbDriver::Mysql, "HITOKOTO_TEST_MYSQL").await;
}

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL test server"]
async fn postgres_snapshot() {
    external(DbDriver::Postgres, "HITOKOTO_TEST_POSTGRES").await;
}

fn record() -> SentenceRecord {
    SentenceRecord {
        id: 1,
        uuid: Some("uuid".into()),
        hitokoto: "字😀".into(),
        r#type: "a".into(),
        from: "source".into(),
        from_who: None,
        creator: Some("creator".into()),
        creator_uid: Some(0),
        reviewer: 0,
        commit_from: "web".into(),
        created_at: "0".into(),
    }
}
#[test]
fn conversion_rules() {
    let t = LegacyTransformer;
    let valid = t.sentence(record()).unwrap();
    assert_eq!(valid.length, 2);
    assert!(valid.from_who.is_none());
    for (field, modify) in [
        (
            "uuid",
            (|r: &mut SentenceRecord| r.uuid = None) as fn(&mut SentenceRecord),
        ),
        ("creator", |r| r.creator = None),
        ("creator_uid", |r| r.creator_uid = None),
        ("id", |r| r.id = -1),
        ("reviewer", |r| r.reviewer = -1),
        ("created_at", |r| r.created_at = "not seconds".into()),
        ("type", |r| r.r#type = "../bad".into()),
    ] {
        let mut r = record();
        modify(&mut r);
        let err = t.sentence(r).unwrap_err();
        assert_eq!(err.field, field);
    }
    let category = CategoryRecord {
        id: 1,
        name: "Anime".into(),
        desc: None,
        key: "a".into(),
        created_at: OffsetDateTime::UNIX_EPOCH,
        updated_at: OffsetDateTime::UNIX_EPOCH,
    };
    assert_eq!(t.category(category).unwrap_err().field, "desc");
    assert!(matches!(
        TableNames::try_new("bad table", "valid"),
        Err(StoreError::Identifier { .. })
    ));
}
