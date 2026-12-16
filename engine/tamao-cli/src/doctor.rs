use std::io::ErrorKind;
use std::process::Command;

struct Tool {
    name: &'static str,
    min_major: Option<u32>, // Some(25) = "must be version 25 or newer"
}

const TOOLS: &[Tool] = &[
    Tool { name: "git",     min_major: None },
    Tool { name: "cargo",   min_major: None },
    Tool { name: "java",    min_major: Some(25) },
    Tool { name: "docker",  min_major: None },
    Tool { name: "protoc",  min_major: None },
    Tool { name: "grpcurl", min_major: None },
];

pub fn run() -> Result<(), String> {
    let mut failed = 0;
    for tool in TOOLS {
        match check(tool) {
            Ok(version) => println!("✔ {:<8} {version}", tool.name),
            Err(reason) => {
                println!("✘ {:<8} {reason}", tool.name);
                failed += 1;
            }
        }
    }
    if failed > 0 {
        Err(format!("{failed} check(s) failed"))
    } else {
        Ok(())
    }
}

fn check(tool: &Tool) -> Result<String, String> {
    let line = version_line(tool.name)?;
    let version = exact_version(&line).to_string();

    if let Some(min) = tool.min_major {
        let major = major_of(&version)
            .ok_or_else(|| format!("could not read a version from '{line}'"))?;
        if major < min {
            return Err(format!("found {version}, need {min} or newer"));
        }
    }
    Ok(version)
}

/// Runs `<name> --version` and returns the first non-empty line from stdout or stderr.
fn version_line(name: &str) -> Result<String, String> {
    let output = Command::new(name)
        .arg("--version")
        .output()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => "not found".to_string(),
            _ => format!("could not run: {e}"),
        })?;

    if !output.status.success() {
        return Err(format!("`{name} --version` failed ({})", output.status));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    stdout
        .lines()
        .chain(stderr.lines())
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
        .ok_or_else(|| "printed no version".to_string())
}

/// "Docker version 29.10.2, build x" -> "29.10.2", "grpcurl.exe v1.9.4" -> "1.9.4"
fn exact_version(line: &str) -> &str {
    line.split_whitespace()
        .map(|w| w.trim_start_matches('v').trim_end_matches(','))
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(line)
}

/// "25.0.5.1" -> Some(25), "21.0.2" -> Some(21), "abc" -> None
fn major_of(version: &str) -> Option<u32> {
    version.split('.').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_of_works() {
        assert_eq!(major_of("25.0.5.1"), Some(25));
        assert_eq!(major_of("21.0.2"), Some(21));
        assert_eq!(major_of("25"), Some(25));
        assert_eq!(major_of("abc"), None);
    }

    #[test]
    fn exact_version_works() {
        assert_eq!(exact_version("Docker version 29.10.2, build 57d3ebd"), "29.10.2");
        assert_eq!(exact_version("libprotoc 36.2"), "36.2");
        assert_eq!(exact_version("grpcurl.exe v1.9.4"), "1.9.4");
        assert_eq!(exact_version("openjdk 25.0.5.1 2026-11-17 LTS"), "25.0.5.1");
    }
}