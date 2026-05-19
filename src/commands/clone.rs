use crate::ctx::AppContext;
use crate::error::Result;
use crate::git::GitAuth;

pub async fn run(ctx: &AppContext) -> Result<()> {
    let auth = GitAuth::from_config(&ctx.config)?;
    tracing::info!(
        repository = %ctx.config.core_remote_repository,
        "Start clone repository"
    );
    ctx.git.clone_repo(
        &ctx.config.core_remote_repository,
        &ctx.config.core_workdir,
        &auth,
    )?;
    tracing::info!("Clone repository successfully");
    Ok(())
}
