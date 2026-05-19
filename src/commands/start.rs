use std::io::ErrorKind;
use std::path::Path;

use crate::commands::clone;
use crate::ctx::AppContext;
use crate::error::Result;
use crate::task::run_start_loop;

pub async fn run(ctx: AppContext) -> Result<()> {
    check_init_lock(&ctx).await?;
    run_start_loop(&ctx, ctx.config.core_interval).await
}

pub async fn check_init_lock(ctx: &AppContext) -> Result<()> {
    let lock = Path::new("./data/init.lock");

    match std::fs::metadata(lock) {
        Ok(_) => Ok(()),
        Err(err) if err.kind() == ErrorKind::NotFound => {
            clone::run(ctx).await?;
            if let Some(parent) = lock.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(lock, b"")?;
            Ok(())
        }
        Err(err) => Err(err.into()),
    }
}
