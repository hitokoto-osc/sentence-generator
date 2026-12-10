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
use crate::config::{Database as DatabaseConfig, DbDriver, DbSslMode};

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

fn ssl_query_param(driver: DbDriver, mode: DbSslMode) -> (&'static str, &'static str) {
    match driver {
        DbDriver::Mysql => (
            "ssl-mode",
            match mode {
                DbSslMode::Disabled => "disabled",
                DbSslMode::Preferred => "preferred",
                DbSslMode::Required => "required",
                DbSslMode::VerifyCa => "verify_ca",
                DbSslMode::VerifyIdentity => "verify_identity",
            },
        ),
        DbDriver::Postgres => (
            "sslmode",
            match mode {
                DbSslMode::Disabled => "disable",
                DbSslMode::Preferred => "prefer",
                DbSslMode::Required => "require",
                DbSslMode::VerifyCa => "verify-ca",
                DbSslMode::VerifyIdentity => "verify-full",
            },
        ),
    }
}

fn connection_url(config: &DatabaseConfig) -> Result<Url, StoreError> {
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
    let (ssl_key, ssl_value) = ssl_query_param(config.driver, config.ssl_mode);
    url.query_pairs_mut().append_pair(ssl_key, ssl_value);
    Ok(url)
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
        let url = connection_url(config)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn db_config(driver: DbDriver, ssl_mode: DbSslMode) -> DatabaseConfig {
        DatabaseConfig {
            driver,
            host: "127.0.0.1".into(),
            port: match driver {
                DbDriver::Mysql => 3306,
                DbDriver::Postgres => 5432,
            },
            user: "root".into(),
            password: "secret".into(),
            database: "hitokoto".into(),
            charset: "utf8mb4".into(),
            ssl_mode,
            category_table_name: "hitokoto_categories".into(),
            sentences_table_name: "hitokoto_sentence".into(),
            record_profile: "legacy".into(),
        }
    }

    #[test]
    fn mysql_connection_url_sets_ssl_mode_query_param() {
        for (mode, expected) in [
            (DbSslMode::Disabled, "ssl-mode=disabled"),
            (DbSslMode::Preferred, "ssl-mode=preferred"),
            (DbSslMode::Required, "ssl-mode=required"),
            (DbSslMode::VerifyCa, "ssl-mode=verify_ca"),
            (DbSslMode::VerifyIdentity, "ssl-mode=verify_identity"),
        ] {
            let url = connection_url(&db_config(DbDriver::Mysql, mode)).unwrap();
            assert_eq!(url.scheme(), "mysql");
            assert_eq!(url.path(), "/hitokoto");
            assert_eq!(url.query(), Some(expected));
        }
    }

    #[test]
    fn postgres_connection_url_sets_sslmode_query_param() {
        for (mode, expected) in [
            (DbSslMode::Disabled, "sslmode=disable"),
            (DbSslMode::Preferred, "sslmode=prefer"),
            (DbSslMode::Required, "sslmode=require"),
            (DbSslMode::VerifyCa, "sslmode=verify-ca"),
            (DbSslMode::VerifyIdentity, "sslmode=verify-full"),
        ] {
            let url = connection_url(&db_config(DbDriver::Postgres, mode)).unwrap();
            assert_eq!(url.scheme(), "postgres");
            assert_eq!(url.path(), "/hitokoto");
            assert_eq!(url.query(), Some(expected));
        }
    }
}
