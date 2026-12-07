use sea_orm::{
    ConnectionTrait, Database, FromQueryResult,
    sea_query::{Alias, Asterisk, Query},
};

#[derive(Debug, FromQueryResult)]
struct Record {
    id: i32,
}

#[tokio::test]
async fn runtime_table_names() {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    for (name, expected) in [("custom_a", 1), ("custom_b", 2)] {
        db.execute_unprepared(&format!(
            "CREATE TABLE {name} (id integer); INSERT INTO {name} VALUES ({expected})"
        ))
        .await
        .unwrap();
        let statement = Query::select()
            .column(Asterisk)
            .from(Alias::new(name))
            .to_owned();
        let records = Record::find_by_statement(db.get_database_backend().build(&statement))
            .all(&db)
            .await
            .unwrap();
        assert_eq!(records[0].id, expected);
    }
}
