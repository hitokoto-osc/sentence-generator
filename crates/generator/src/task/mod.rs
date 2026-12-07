pub mod pipeline;

use std::time::Duration;

use crate::{ctx::AppContext, error::Result, util::time::timestamp_millis};

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

pub async fn run_start_loop(ctx: &AppContext, once: bool, no_push: bool) -> Result<()> {
    let mut stop = tokio::spawn(shutdown());
    if once {
        let result = pipeline::run_once(ctx, no_push, timestamp_millis()).await;
        stop.abort();
        return result.map(|_| ());
    }
    let mut failures = 0;
    loop {
        match pipeline::run_once(ctx, no_push, timestamp_millis()).await {
            Ok(_) => failures = 0,
            Err(error) => {
                failures += 1;
                tracing::error!(%error, failures, "Task execution failed");
                if failures >= ctx.config.core.max_failures {
                    stop.abort();
                    return Err(error);
                }
            }
        }
        tokio::select! {
            _ = &mut stop => return Ok(()),
            _ = tokio::time::sleep(Duration::from_secs(ctx.config.core.interval)) => {}
        }
    }
}
