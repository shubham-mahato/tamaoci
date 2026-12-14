// src/worktree.rs
use clap::Subcommand;
use std::path::PathBuf;
use std::process::Command;

#[derive(Subcommand)]
pub enum WorktreeCmd {
    /// Create a worktree on branch tamao/<name>
    Add { name: String },
    /// List tamao worktrees
    List,
    /// Remove a worktree
    Remove { name: String },
}

pub fn run(cmd: WorktreeCmd) -> Result<(), String> {
    match cmd {
        WorktreeCmd::Add { name } => add(&name),
        WorktreeCmd::List => list(),
        WorktreeCmd::Remove { name } => remove(&name),
    }
}

/// Run git with args. Ok(stdout) on success, Err(stderr) on failure.
fn git(args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn repo_root() -> Result<PathBuf, String> {
    git(&["rev-parse", "--show-toplevel"])
        .map(PathBuf::from)
        .map_err(|_| "not inside a git repository".to_string())
}

fn worktree_path(name: &str) -> Result<PathBuf, String> {
    Ok(repo_root()?.join(".tamaoci").join("worktrees").join(name))
}

fn add(name: &str) -> Result<(), String> {
    let path = worktree_path(name)?;
    if path.exists() {
        return Err(format!("worktree '{name}' already exists at {}", path.display()));
    }
    let branch = format!("tamao/{name}");
    let path_str = path.to_string_lossy();
    git(&["worktree", "add", "-b", &branch, &path_str])?;
    println!("{}", path.display());
    Ok(())
}

fn list() -> Result<(), String> {
    let root = repo_root()?;
    let worktrees_dir = root.join(".tamaoci").join("worktrees");
    if !worktrees_dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(worktrees_dir).map_err(|e| format!("could not read worktrees dir: {e}"))? {
        let entry = entry.map_err(|e| format!("could not read worktree entry: {e}"))?;
        let path = entry.path();
        if path.is_dir()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            println!("{name}");
        }
    }
    Ok(())
}

fn remove(name: &str) -> Result<(), String> {
    let path = worktree_path(name)?;
    if !path.exists() {
        return Err(format!("worktree '{name}' does not exist"));
    }
    git(&["worktree", "remove", &path.to_string_lossy()])?;

    let branch = format!("tamao/{name}");
    if let Err(e) = git(&["branch", "-d", &branch]) {
        eprintln!("warning: kept branch {branch}: {e}");
    }

    println!("removed {name}");
    Ok(())
}