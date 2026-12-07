use std::{io::ErrorKind, path::Path};

use crate::{
    commands::clone, config::AppConfig, ctx::AppContext, error::Result, git::GitCli,
    task::run_start_loop,
};
pub async fn run(config: AppConfig, git: GitCli, once: bool, no_push: bool) -> Result<()> {
    let lock = Path::new("./data/init.lock");
    match std::fs::metadata(lock) {
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {
            tracing::warn!("First initialization, cloning repository");
            clone::run(&config, &git).await?;
            if let Some(parent) = lock.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(lock, b"")?;
        }
        Err(err) => return Err(err.into()),
    }
    let ctx = AppContext::build(config, git).await?;
    run_start_loop(&ctx, once, no_push).await
}
