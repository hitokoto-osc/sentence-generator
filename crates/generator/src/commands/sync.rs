use crate::{
    config::AppConfig,
    error::Result,
    git::{GitAuth, GitCli},
};
pub async fn run(config: &AppConfig, git: &GitCli) -> Result<()> {
    git.sync(
        &config.core.workdir,
        &config.git.branch,
        &GitAuth::from(&config.git),
    )
    .await?;
    tracing::info!("Sync repository successfully");
    Ok(())
}
