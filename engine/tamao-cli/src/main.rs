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
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Doctor => doctor(),
    }
}
fn check(tool: &str) -> Option<String> {
    let output = std::process::Command::new(tool)
        .arg("--version")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next()?;
    Some(first_line.trim().to_string())
}

fn doctor() {
    let tools = ["git", "docker", "cargo"];
    let mut missing = false;

    for tool in tools {
        match check(tool) {
            Some(version) => println!("✔ {tool:<8} {}", exact_version(&version)),
            None => {
                println!("✘ {tool:<8} not found");
                missing = true;
            }
        }
    }
    if missing {
        std::process::exit(1);
    }
}

fn exact_version(line: &str) -> &str {
    line.split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| w.trim_end_matches(','))
        .unwrap_or(line)
}
