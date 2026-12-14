pub fn run()->Result<(),String>{
    let tools = ["git","docker","cargo"];
    let mut missing = false;

    for tool in tools{
        match check(tool){
            Some(version) =>println!("✔ {tool:<8} {}", exact_version(&version)),
            None => {
                println!("✘ {tool:<8} not found");
                missing = true;
            }
        }
    }
    if missing {
        Err("some required tools are missing".into())
    }else{
        Ok(())
    }
}

fn check(tool:&str)-> Option<String>{
    let output = std::process::Command::new(tool)
        .arg("--version")
        .output()
        .ok()?;

    if !output.status.success(){
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_line = stdout.lines().next()?;
    Some(first_line.trim().to_string())
}

fn exact_version(line: &str) -> &str {
    line.split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| w.trim_end_matches(','))
        .unwrap_or(line)
}