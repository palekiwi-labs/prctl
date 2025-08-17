use clap::Parser;

use prctl::cli::{Cli, Commands};
use prctl::git::GitHubRepo;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Show { pr_number, repo } => {
            let repo = GitHubRepo::from_path(repo)?;

            println!("PR #{} for repo {}/{}", pr_number, repo.owner, repo.name);
        }
    }

    Ok(())
}
