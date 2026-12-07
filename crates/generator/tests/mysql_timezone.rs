use sea_orm::{ConnectOptions, ConnectionTrait, Database, Statement};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[tokio::test]
#[ignore = "requires a disposable MySQL test server"]
async fn mysql_timezone() {
    let url = std::env::var("HITOKOTO_TEST_MYSQL").expect("test database URL");
    assert_eq!(url::Url::parse(&url).unwrap().path(), "/hitokoto_test");
    let mut opts = ConnectOptions::new(url);
    let db = Database::connect(opts.clone()).await.unwrap();
    db.execute_unprepared("SET GLOBAL time_zone = '+08:00'")
        .await
        .unwrap();
    opts.map_sqlx_mysql_opts(|o| o.timezone(None));
    let compatible = Database::connect(opts).await.unwrap();
    compatible
        .execute_unprepared("DROP TABLE IF EXISTS spike_time")
        .await
        .unwrap();
    compatible
        .execute_unprepared("CREATE TABLE spike_time (id INT PRIMARY KEY, stamp TIMESTAMP(6))")
        .await
        .unwrap();
    compatible
        .execute_unprepared("INSERT INTO spike_time VALUES (1,'2020-05-15 10:52:50.929000')")
        .await
        .unwrap();
    let q = "SELECT stamp, @@session.time_zone AS zone FROM spike_time";
    for (db, expected, expected_zone) in [
        (db, "2020-05-15T02:52:50.929Z", "+00:00"),
        (compatible, "2020-05-15T10:52:50.929Z", "+08:00"),
    ] {
        let row = db
            .query_one_raw(Statement::from_string(db.get_database_backend(), q))
            .await
            .unwrap()
            .unwrap();
        let stamp: OffsetDateTime = row.try_get("", "stamp").unwrap();
        let zone: String = row.try_get("", "zone").unwrap();
        assert_eq!(stamp.format(&Rfc3339).unwrap(), expected);
        assert_eq!(zone, expected_zone);
    }
}
