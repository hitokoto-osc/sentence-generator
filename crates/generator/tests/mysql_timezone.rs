use sea_orm::{ConnectOptions, ConnectionTrait, Database, Statement};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[tokio::test]
#[ignore = "requires a disposable MySQL server seeded with spike_time"]
async fn mysql_timezone() {
    let url = std::env::var("HITOKOTO_TEST_MYSQL").expect("test database URL");
    let mut opts = ConnectOptions::new(url.clone());
    let db = Database::connect(opts.clone()).await.unwrap();
    let q = "SELECT stamp, @@session.time_zone AS zone FROM spike_time";
    let row = db
        .query_one_raw(Statement::from_string(db.get_database_backend(), q))
        .await
        .unwrap()
        .unwrap();
    let stamp: OffsetDateTime = row.try_get("", "stamp").unwrap();
    let zone: String = row.try_get("", "zone").unwrap();
    println!(
        "SQLx default: {} session={zone}",
        stamp.format(&Rfc3339).unwrap()
    );
    opts.map_sqlx_mysql_opts(|o| o.timezone(None));
    let db = Database::connect(opts).await.unwrap();
    let row = db
        .query_one_raw(Statement::from_string(db.get_database_backend(), q))
        .await
        .unwrap()
        .unwrap();
    let stamp: OffsetDateTime = row.try_get("", "stamp").unwrap();
    let zone: String = row.try_get("", "zone").unwrap();
    println!(
        "SQLx compatible: {} session={zone}",
        stamp.format(&Rfc3339).unwrap()
    );
    assert_eq!(stamp.format(&Rfc3339).unwrap(), "2020-05-15T10:52:50.929Z");
}
