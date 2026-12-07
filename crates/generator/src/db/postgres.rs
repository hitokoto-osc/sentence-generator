use async_trait::async_trait;
use secrecy::ExposeSecret;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

use crate::{
    config::AppConfig,
    db::{
        DataSource,
        identifier::quote_postgres,
        models::{Category, Sentence},
    },
    error::Result,
};

#[derive(Debug, Clone)]
pub struct PostgresSource {
    pool: PgPool,
    category_table: String,
    sentence_table: String,
}

impl PostgresSource {
    pub async fn connect(config: &AppConfig) -> Result<Self> {
        let options = PgConnectOptions::new()
            .host(&config.db_host)
            .port(config.db_port)
            .username(&config.db_user)
            .password(config.db_password.expose_secret())
            .database(&config.db_database);

        let pool = PgPoolOptions::new().connect_with(options).await?;

        Ok(Self {
            pool,
            category_table: quote_postgres(&config.db_category_table)?,
            sentence_table: quote_postgres(&config.db_sentence_table)?,
        })
    }
}

#[async_trait]
impl DataSource for PostgresSource {
    async fn fetch_categories(&self) -> Result<Vec<Category>> {
        let sql = format!("SELECT * FROM {} ORDER BY id", self.category_table);
        Ok(sqlx::query_as::<_, Category>(&sql)
            .fetch_all(&self.pool)
            .await?)
    }

    async fn fetch_sentences(&self) -> Result<Vec<Sentence>> {
        let sql = format!("SELECT * FROM {} ORDER BY id", self.sentence_table);
        Ok(sqlx::query_as::<_, Sentence>(&sql)
            .fetch_all(&self.pool)
            .await?)
    }
}
