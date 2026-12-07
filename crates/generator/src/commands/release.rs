use vfs::{PhysicalFS, VfsPath};

use crate::{
    bundle::io::read_version_json,
    config::AppConfig,
    error::Result,
    git::{GitAuth, GitCli, GitSignature},
};
pub async fn run(config: &AppConfig, git: &GitCli) -> Result<()> {
    let fs = VfsPath::new(PhysicalFS::new(&config.core.workdir));
    let version = read_version_json(&fs)?;
    git.release(
        &config.core.workdir,
        &config.git.branch,
        &version.bundle_version,
        &GitSignature::from(&config.git),
        &GitAuth::from(&config.git),
    )
    .await?;
    tracing::info!("Release completed");
    Ok(())
}
