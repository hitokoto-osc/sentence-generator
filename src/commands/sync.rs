use crate::ctx::AppContext;
use crate::error::Result;
use crate::git::GitAuth;

pub async fn run(ctx: &AppContext) -> Result<()> {
    let auth = GitAuth::from_config(&ctx.config)?;
    tracing::info!("Open local repository");
    ctx.git
        .sync_hard_reset(&ctx.config.core_workdir, &ctx.config.git_branch, &auth)?;
    tracing::info!("Sync repository successfully");
    Ok(())
}
