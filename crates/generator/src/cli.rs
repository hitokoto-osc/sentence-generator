use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "generator",
    version = env!("BUILD_VERSION"),
    about = "A lightweight and swift hitokoto sentences generator tool."
)]
pub struct Cli {
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        help = "config file (default is ./config.toml)"
    )]
    pub config: Option<PathBuf>,

    #[arg(short = 'D', long, global = true, help = "program debug mode")]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Commands {
    #[command(about = "start generator task")]
    Start {
        #[arg(long)]
        once: bool,
        #[arg(long, requires = "once")]
        no_push: bool,
    },

    #[command(about = "clone sentences repository")]
    Clone,

    #[command(about = "sync local repository from remote")]
    Sync,

    #[command(about = "release sentences bundle")]
    Release,

    #[command(about = "version and build information about hitokoto sentences generator")]
    Version,
}
