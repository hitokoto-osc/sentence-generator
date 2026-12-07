use async_trait::async_trait;
use sea_orm::{
    AccessMode, ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbBackend,
    IsolationLevel, TransactionTrait,
};
use secrecy::ExposeSecret as _;
use snafu::ResultExt as _;
use url::Url;

use super::{
    ConnectSnafu, LegacyTransformer, QuerySnafu, RecordTransformer, SentenceSource, SourceSnapshot,
    StoreError, tables::TableNames,
};
use crate::config::{Database as DatabaseConfig, DbDriver};

pub struct SeaOrmSource<T> {
    db: DatabaseConnection,
    tables: TableNames,
    transformer: T,
}

impl<T: RecordTransformer> SeaOrmSource<T> {
    pub fn new(db: DatabaseConnection, tables: TableNames, transformer: T) -> Self {
        Self {
            db,
            tables,
            transformer,
        }
    }
}

impl SeaOrmSource<LegacyTransformer> {
    pub async fn connect(config: &DatabaseConfig) -> Result<Self, StoreError> {
        if config.record_profile != "legacy" {
            return Err(StoreError::RecordProfile {
                profile: config.record_profile.clone(),
            });
        }
        let tables =
            TableNames::try_new(&config.category_table_name, &config.sentences_table_name)?;
        let scheme = match config.driver {
            DbDriver::Mysql => "mysql",
            DbDriver::Postgres => "postgres",
        };
        let invalid = || StoreError::Connect {
            source: sea_orm::DbErr::Custom("invalid connection settings".into()),
        };
        let mut url = Url::parse(&format!("{scheme}://localhost")).map_err(|_| invalid())?;
        url.set_host(Some(&config.host)).map_err(|_| invalid())?;
        url.set_port(Some(config.port)).map_err(|_| invalid())?;
        url.set_username(&config.user).map_err(|_| invalid())?;
        url.set_password(Some(config.password.expose_secret()))
            .map_err(|_| invalid())?;
        url.path_segments_mut()
            .map_err(|_| invalid())?
            .push(&config.database);
        let mut options = ConnectOptions::new(url.to_string());
        options.sqlx_logging(false);
        if config.driver == DbDriver::Mysql {
            let charset = config.charset.clone();
            // Go preserves the MySQL server's wall-clock session time.
            options.map_sqlx_mysql_opts(move |opts| opts.timezone(None).charset(&charset));
        }
        let db = Database::connect(options).await.context(ConnectSnafu)?;
        Ok(Self::new(db, tables, LegacyTransformer))
    }
}

async fn all<R: super::record::Record, C: ConnectionTrait>(
    db: &C,
    table: &str,
) -> Result<Vec<R>, StoreError> {
    let q = R::select(db.get_database_backend(), table);
    R::find_by_statement(db.get_database_backend().build(&q))
        .all(db)
        .await
        .context(QuerySnafu { table })
}

#[async_trait]
impl<T: RecordTransformer> SentenceSource for SeaOrmSource<T> {
    async fn snapshot(&self) -> Result<SourceSnapshot, StoreError> {
        let tx = match self.db.get_database_backend() {
            DbBackend::MySql | DbBackend::Postgres => {
                self.db
                    .begin_with_config(
                        Some(IsolationLevel::RepeatableRead),
                        Some(AccessMode::ReadOnly),
                    )
                    .await
            }
            _ => self.db.begin().await,
        }
        .context(QuerySnafu { table: "snapshot" })?;
        let categories = all::<T::CategoryRecord, _>(&tx, self.tables.categories())
            .await?
            .into_iter()
            .map(|r| self.transformer.category(r))
            .collect::<Result<_, _>>()?;
        let sentences = all::<T::SentenceRecord, _>(&tx, self.tables.sentences())
            .await?
            .into_iter()
            .map(|r| self.transformer.sentence(r))
            .collect::<Result<_, _>>()?;
        tx.commit()
            .await
            .context(QuerySnafu { table: "snapshot" })?;
        Ok(SourceSnapshot {
            categories,
            sentences,
        })
    }
}
