use std::sync::Arc;

use vfs::{PhysicalFS, VfsPath};

use crate::config::AppConfig;
use crate::db::{self, DataSource};
use crate::error::Result;
use crate::git::{self, GitClient};

pub struct AppContext {
    pub config: Arc<AppConfig>,
    pub db: Arc<dyn DataSource>,
    pub git: Arc<dyn GitClient>,
    pub bundle_fs: VfsPath,
}

impl AppContext {
    pub async fn build(config: AppConfig) -> Result<Self> {
        let db = db::build(&config).await?;
        let git = git::build();
        let bundle_fs = VfsPath::new(PhysicalFS::new(&config.core_workdir));
        Ok(Self {
            config: Arc::new(config),
            db: Arc::from(db),
            git: Arc::from(git),
            bundle_fs,
        })
    }
}
