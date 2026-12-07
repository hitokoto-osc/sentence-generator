#![cfg_attr(not(test), deny(clippy::unwrap_used))]

mod cli;

use std::process::ExitCode;

use clap::Parser;
use cli::{Cli, Commands};
use hitokoto_sentence_generator::{commands, config, error::Result, git::GitCli, logging};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    if matches!(cli.command, Commands::Version) {
        commands::version::run();
        return ExitCode::SUCCESS;
    }
    logging::init_logging(cli.debug);
    match run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error,"Generator failed");
            ExitCode::from(error.exit_code())
        }
    }
}
async fn run(cli: Cli) -> Result<()> {
    let config = config::loader::load(cli.config.as_deref())?;
    let git = GitCli::try_new().await?;
    match cli.command {
        Commands::Version => unreachable!("handled before initialization"),
        Commands::Start { once, no_push } => commands::start::run(config, git, once, no_push).await,
        Commands::Clone => commands::clone::run(&config, &git).await,
        Commands::Sync => commands::sync::run(&config, &git).await,
        Commands::Release => commands::release::run(&config, &git).await,
    }
}
