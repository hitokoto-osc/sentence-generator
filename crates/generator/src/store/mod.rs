use async_trait::async_trait;
use hitokoto_bundle_schema::v1::{Categories, Category, Sentence, Sentences};
use snafu::Snafu;

pub mod record;
pub mod sea;
pub mod tables;
pub mod transform;
pub use sea::SeaOrmSource;
pub use transform::legacy::LegacyTransformer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSnapshot {
    pub categories: Categories,
    pub sentences: Sentences,
}

#[async_trait]
pub trait SentenceSource: Send + Sync {
    async fn snapshot(&self) -> Result<SourceSnapshot, StoreError>;
}

pub trait RecordTransformer: Send + Sync {
    type CategoryRecord: record::Record;
    type SentenceRecord: record::Record;
    fn category(&self, record: Self::CategoryRecord) -> Result<Category, TransformError>;
    fn sentence(&self, record: Self::SentenceRecord) -> Result<Sentence, TransformError>;
}

#[derive(Debug, Snafu)]
#[snafu(display("cannot transform {table} record id={id}: {field}"))]
pub struct TransformError {
    pub table: &'static str,
    pub id: i64,
    pub field: &'static str,
}

#[derive(Debug, Snafu)]
pub enum StoreError {
    #[snafu(display("invalid table identifier: {identifier}"))]
    Identifier { identifier: String },
    #[snafu(display("unsupported record profile: {profile}"))]
    RecordProfile { profile: String },
    // Do not print driver errors: their messages can include connection credentials.
    #[snafu(display("database connection failed"))]
    Connect { source: sea_orm::DbErr },
    #[snafu(display("database query failed for {table}: {source}"))]
    Query {
        table: String,
        source: sea_orm::DbErr,
    },
    #[snafu(context(false), display("{source}"))]
    Transform { source: TransformError },
}
