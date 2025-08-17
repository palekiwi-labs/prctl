use clap::Parser;

use prctl::cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Show { pr_number, repo } => {
            println!("PR #{} in repo #{:?}", pr_number, repo);
        }
    }
}
