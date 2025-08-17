use clap::Parser;

use prctl::cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Show { pr_number, repo } => {
            let path = repo.as_deref().unwrap_or(".");

            match gix::discover(path) {
                Ok(repo) => {
                    println!("Found repo at: {:?}", repo.git_dir());
                }
                Err(e) => {
                    println!("Not in a git repo: {}", e);
                }
            }

            println!("PR #{} in repo #{:?}", pr_number, repo);
        }
    }
}
