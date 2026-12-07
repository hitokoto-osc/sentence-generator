use sea_orm::FromQueryResult;
use time::OffsetDateTime;

#[derive(Debug, Clone, FromQueryResult)]
pub struct CategoryRecord {
    pub id: i64,
    pub name: String,
    pub desc: Option<String>,
    pub key: String,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
impl crate::store::record::Record for CategoryRecord {
    fn select(backend: sea_orm::DbBackend, table: &str) -> sea_orm::sea_query::SelectStatement {
        crate::store::record::select_columns(
            backend,
            table,
            &["id", "name", "desc", "key", "created_at", "updated_at"],
            &["id"],
            &[],
        )
    }
}
