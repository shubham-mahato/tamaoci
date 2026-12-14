mod doctor;
mod worktree;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "tamao", about = "tamaoCI command-line tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that required tools are installed
    Doctor,
    /// Manage agent worktrees
    Worktree {
        #[command(subcommand)]
        cmd: worktree::WorktreeCmd,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Doctor =>doctor::run(),
        Command::Worktree {cmd} => worktree::run(cmd),
    };

    if let Err(err) = result{
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
