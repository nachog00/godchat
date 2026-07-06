use std::fs;
use std::path::Path;

use crate::paths::Paths;
use crate::Step;

pub fn install(paths: &Paths) -> Result<Step, crate::Error> {
    let claude_md = paths.claude_md();
    let import_line = paths.import_line();

    if !claude_md.exists() {
        fs::write(&claude_md, format!("{import_line}\n"))?;
        return Ok(Step::Created(claude_md.display().to_string()));
    }

    let content = fs::read_to_string(&claude_md)?;
    if content.lines().any(|line| line.trim() == import_line) {
        return Ok(Step::AlreadyExists(claude_md.display().to_string()));
    }

    let separator = if content.ends_with('\n') { "" } else { "\n" };
    fs::write(&claude_md, format!("{content}{separator}{import_line}\n"))?;
    Ok(Step::Modified(claude_md.display().to_string()))
}

pub fn uninstall(paths: &Paths) -> Result<Step, crate::Error> {
    let claude_md = paths.claude_md();
    let import_line = paths.import_line();

    if !claude_md.exists() {
        return Ok(Step::NotPresent(claude_md.display().to_string()));
    }

    let content = fs::read_to_string(&claude_md)?;
    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| line.trim() != import_line)
        .collect();

    if filtered.len() == content.lines().count() {
        return Ok(Step::NotPresent(import_line));
    }

    write_lines(&claude_md, &filtered)?;
    Ok(Step::Removed(claude_md.display().to_string()))
}

fn write_lines(path: &Path, lines: &[&str]) -> Result<(), crate::Error> {
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    fs::write(path, out)?;
    Ok(())
}
