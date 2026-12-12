use sea_orm::{ConnectionTrait, Database, Statement};

#[tokio::test]
#[ignore = "requires a disposable TLS-enabled MySQL server and a pinned test protocol"]
async fn mysql_session_uses_expected_tls_version() {
    let mut url = url::Url::parse(&std::env::var("HITOKOTO_TEST_MYSQL").unwrap()).unwrap();
    assert_eq!(url.path(), "/hitokoto_test");
    url.set_query(Some("ssl-mode=required"));
    let db = Database::connect(url.as_str()).await.unwrap();
    let row = db
        .query_one_raw(Statement::from_string(
            db.get_database_backend(),
            "SHOW SESSION STATUS LIKE 'Ssl_version'",
        ))
        .await
        .unwrap()
        .unwrap();
    let version: String = row.try_get("", "Value").unwrap();
    let expected = std::env::var("HITOKOTO_TEST_TLS_VERSION").unwrap();
    assert!(!version.is_empty());
    assert_eq!(version, expected);
    println!("MySQL session negotiated {version}");
}
