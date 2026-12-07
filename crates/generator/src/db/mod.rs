pub mod identifier;
pub mod models;

#[cfg(feature = "mysql")]
pub mod mysql;
#[cfg(feature = "postgres")]
pub mod postgres;

use async_trait::async_trait;

#[allow(unused_imports)]
use crate::error::{HitokotoError, Result};
use crate::{
    config::{AppConfig, DbDriver},
    db::models::{Category, Sentence},
};

#[async_trait]
pub trait DataSource: Send + Sync {
    async fn fetch_categories(&self) -> Result<Vec<Category>>;
    async fn fetch_sentences(&self) -> Result<Vec<Sentence>>;
}

pub async fn build(config: &AppConfig) -> Result<Box<dyn DataSource>> {
    match &config.db_driver {
        DbDriver::Mysql => build_mysql(config).await,
        DbDriver::Postgres => build_postgres(config).await,
    }
}

#[cfg(feature = "mysql")]
async fn build_mysql(config: &AppConfig) -> Result<Box<dyn DataSource>> {
    Ok(Box::new(mysql::MySqlSource::connect(config).await?))
}

#[cfg(not(feature = "mysql"))]
async fn build_mysql(_config: &AppConfig) -> Result<Box<dyn DataSource>> {
    Err(HitokotoError::Other(
        "mysql support was not enabled at compile time".to_string(),
    ))
}

#[cfg(feature = "postgres")]
async fn build_postgres(config: &AppConfig) -> Result<Box<dyn DataSource>> {
    Ok(Box::new(postgres::PostgresSource::connect(config).await?))
}

#[cfg(not(feature = "postgres"))]
async fn build_postgres(_config: &AppConfig) -> Result<Box<dyn DataSource>> {
    Err(HitokotoError::Other(
        "postgres support was not enabled at compile time".to_string(),
    ))
}
