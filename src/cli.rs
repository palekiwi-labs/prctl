use std::path::PathBuf;
use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Show {
        pr_number: u32,
        #[arg(long)]
        repo: Option<PathBuf>,
    }
}

