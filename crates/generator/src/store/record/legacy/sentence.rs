use sea_orm::FromQueryResult;

#[derive(Debug, Clone, FromQueryResult)]
pub struct SentenceRecord {
    pub id: i64,
    pub uuid: Option<String>,
    pub hitokoto: String,
    #[sea_orm(from_alias = "type")]
    pub r#type: String,
    pub from: String,
    pub from_who: Option<String>,
    pub creator: Option<String>,
    pub creator_uid: Option<i64>,
    pub reviewer: i64,
    pub commit_from: String,
    pub created_at: String,
}

impl crate::store::record::Record for SentenceRecord {
    fn select(backend: sea_orm::DbBackend, table: &str) -> sea_orm::sea_query::SelectStatement {
        crate::store::record::select_columns(
            backend,
            table,
            &[
                "id",
                "uuid",
                "hitokoto",
                "type",
                "from",
                "from_who",
                "creator",
                "creator_uid",
                "reviewer",
                "commit_from",
                "created_at",
            ],
            &["id", "creator_uid", "reviewer"],
            &["created_at"],
        )
    }
}
