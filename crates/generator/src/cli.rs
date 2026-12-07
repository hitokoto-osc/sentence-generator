use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "generator",
    version = env!("CARGO_PKG_VERSION"),
    about = "A lightweight and swift hitokoto sentences generator tool."
)]
pub struct Cli {
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[arg(short = 'D', long, global = true)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Commands {
    #[command(about = "start generator task")]
    Start,

    #[command(about = "clone sentences repository")]
    Clone,

    #[command(about = "sync local repository from remote")]
    Sync,

    #[command(about = "release sentences bundle")]
    Release,

    #[command(about = "version and build information about hitokoto sentences generator")]
    Version,
}
