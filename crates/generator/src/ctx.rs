use vfs::{PhysicalFS, VfsPath};

use crate::{
    config::AppConfig,
    error::Result,
    git::GitCli,
    store::{SeaOrmSource, SentenceSource},
};

pub struct AppContext {
    pub config: AppConfig,
    pub db: Box<dyn SentenceSource>,
    pub git: GitCli,
    pub bundle_fs: VfsPath,
}
impl AppContext {
    pub async fn build(config: AppConfig, git: GitCli) -> Result<Self> {
        let source = SeaOrmSource::connect(&config.database).await?;
        let bundle_fs = VfsPath::new(PhysicalFS::new(&config.core.workdir));
        Ok(Self {
            config,
            db: Box::new(source),
            git,
            bundle_fs,
        })
    }
}
