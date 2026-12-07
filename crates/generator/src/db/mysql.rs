use async_trait::async_trait;
use secrecy::ExposeSecret;
use sqlx::{
    MySqlPool,
    mysql::{MySqlConnectOptions, MySqlPoolOptions},
};

use crate::{
    config::AppConfig,
    db::{
        DataSource,
        identifier::quote_mysql,
        models::{Category, Sentence},
    },
    error::Result,
};

#[derive(Debug, Clone)]
pub struct MySqlSource {
    pool: MySqlPool,
    category_table: String,
    sentence_table: String,
}

impl MySqlSource {
    pub async fn connect(config: &AppConfig) -> Result<Self> {
        let mut options = MySqlConnectOptions::new()
            .host(&config.db_host)
            .port(config.db_port)
            .username(&config.db_user)
            .password(config.db_password.expose_secret())
            .database(&config.db_database);

        if let Some(charset) = &config.db_charset {
            options = options.charset(charset);
        }

        let pool = MySqlPoolOptions::new().connect_with(options).await?;

        Ok(Self {
            pool,
            category_table: quote_mysql(&config.db_category_table)?,
            sentence_table: quote_mysql(&config.db_sentence_table)?,
        })
    }
}

#[async_trait]
impl DataSource for MySqlSource {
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
