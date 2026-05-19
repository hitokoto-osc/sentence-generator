use crate::bundle::io::read_version_json;
use crate::ctx::AppContext;
use crate::error::Result;
use crate::git::{GitAuth, GitSignature};

pub async fn run(ctx: &AppContext) -> Result<()> {
    let auth = GitAuth::from_config(&ctx.config)?;
    let signature = GitSignature::from_config(&ctx.config);
    let version = read_version_json(&ctx.bundle_fs)?.bundle_version;

    tracing::info!(version = %version, "Commit changes");
    ctx.git.add_all_commit(
        &ctx.config.core_workdir,
        &format!("build: v{version}"),
        &signature,
    )?;

    tracing::info!(version = %version, "Create release tag");
    ctx.git.annotated_tag(
        &ctx.config.core_workdir,
        &format!("v{version}"),
        &format!("release v{version}"),
        &signature,
    )?;

    tracing::info!("Push commits and tags");
    ctx.git
        .push_commits_and_tags(&ctx.config.core_workdir, &auth)?;

    tracing::info!("Do release successfully");
    Ok(())
}
