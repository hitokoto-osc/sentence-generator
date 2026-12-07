use crate::{
    config::AppConfig,
    error::Result,
    git::{GitAuth, GitCli},
};
pub async fn run(config: &AppConfig, git: &GitCli) -> Result<()> {
    git.clone_repo(
        &config.core.remote_repository,
        &config.core.workdir,
        &config.git.branch,
        &GitAuth::from(&config.git),
    )
    .await?;
    tracing::info!("Clone repository successfully");
    Ok(())
}
