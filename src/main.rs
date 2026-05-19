use clap::Parser;
use hitokoto_sentence_generator::cli::{Cli, Commands};
use hitokoto_sentence_generator::commands;
use hitokoto_sentence_generator::config;
use hitokoto_sentence_generator::ctx::AppContext;
use hitokoto_sentence_generator::logging;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if matches!(cli.command, Commands::Version) {
        commands::version::run();
        return Ok(());
    }

    logging::init_logging(cli.debug);
    let config = config::loader::load(cli.config.as_deref())?;
    let ctx = AppContext::build(config).await?;

    match cli.command {
        Commands::Version => unreachable!("handled above"),
        Commands::Start => commands::start::run(ctx).await?,
        Commands::Clone => commands::clone::run(&ctx).await?,
        Commands::Sync => commands::sync::run(&ctx).await?,
        Commands::Release => commands::release::run(&ctx).await?,
    }

    Ok(())
}
