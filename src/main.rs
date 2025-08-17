use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Show {
        pr_number: u32,
        #[arg(long)]
        repo: Option<String>,
    }
}

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Show { pr_number, repo } => {
            println!("PR #{} in repo #{:?}", pr_number, repo);
        }
    }
}
