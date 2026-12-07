use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend};

pub async fn seed(db: &DatabaseConnection) {
    let backend = db.get_database_backend();
    let (q, id, stamp, created_at, stamp_value) = match backend {
        DbBackend::MySql => (
            "`",
            "INT UNSIGNED",
            "TIMESTAMP(6)",
            "BIGINT",
            "2020-05-15 10:52:50.929000",
        ),
        DbBackend::Postgres => (
            "\"",
            "INTEGER",
            "TIMESTAMPTZ",
            "BIGINT",
            "2020-05-15T10:52:50.929Z",
        ),
        DbBackend::Sqlite => ("\"", "INTEGER", "TEXT", "TEXT", "2020-05-15T10:52:50.929Z"),
        _ => panic!("unsupported database in test"),
    };
    // MySQL 5.6 defaults to latin1 on a stock server; the legacy tables use utf8mb4.
    let table_options = if backend == DbBackend::MySql {
        " ENGINE=InnoDB DEFAULT CHARSET=utf8mb4"
    } else {
        ""
    };
    for table in ["test_categories", "test_sentences"] {
        db.execute_unprepared(&format!("DROP TABLE IF EXISTS {table}"))
            .await
            .unwrap();
    }
    db.execute_unprepared(&format!("CREATE TABLE test_categories (id {id} PRIMARY KEY, name VARCHAR(100) NOT NULL, {q}desc{q} TEXT NULL, {q}key{q} VARCHAR(20) NOT NULL, created_at {stamp} NOT NULL, updated_at {stamp} NOT NULL){table_options}")).await.unwrap();
    db.execute_unprepared(&format!("CREATE TABLE test_sentences (id {id} PRIMARY KEY, uuid VARCHAR(100) NULL, hitokoto TEXT NOT NULL, {q}type{q} VARCHAR(20) NOT NULL, {q}from{q} VARCHAR(100) NOT NULL, from_who VARCHAR(100) NULL, creator VARCHAR(100) NULL, creator_uid {id} NULL, reviewer {id} NOT NULL, commit_from VARCHAR(100) NOT NULL, created_at {created_at} NOT NULL){table_options}")).await.unwrap();
    db.execute_unprepared(&format!("INSERT INTO test_categories VALUES (1,'Anime','description','a','{stamp_value}','{stamp_value}')")).await.unwrap();
    db.execute_unprepared("INSERT INTO test_sentences VALUES (1,'uuid-1','hello <>&😀','a','source',NULL,'creator',0,0,'web',1468605909)").await.unwrap();
}
