use std::fs;
use std::path::Path;

use crate::backup;
use crate::paths::Paths;
use crate::Step;

pub fn install(paths: &Paths) -> Result<Vec<Step>, crate::Error> {
    let claude_md = paths.claude_md();
    let import_line = paths.import_line();

    if !claude_md.exists() {
        fs::write(&claude_md, format!("{import_line}\n"))?;
        return Ok(vec![Step::Created(claude_md.display().to_string())]);
    }

    let content = fs::read_to_string(&claude_md)?;
    if content.lines().any(|line| line.trim() == import_line) {
        return Ok(vec![Step::AlreadyExists(claude_md.display().to_string())]);
    }

    let mut steps = Vec::new();
    steps.extend(backup::create(&claude_md)?);

    let separator = if content.ends_with('\n') { "" } else { "\n" };
    fs::write(&claude_md, format!("{content}{separator}{import_line}\n"))?;
    steps.push(Step::Modified(claude_md.display().to_string()));
    Ok(steps)
}

pub fn uninstall(paths: &Paths) -> Result<Vec<Step>, crate::Error> {
    let claude_md = paths.claude_md();
    let import_line = paths.import_line();

    if !claude_md.exists() {
        return Ok(vec![Step::NotPresent(claude_md.display().to_string())]);
    }

    let content = fs::read_to_string(&claude_md)?;
    let filtered: Vec<&str> = content
        .lines()
        .filter(|line| line.trim() != import_line)
        .collect();

    if filtered.len() == content.lines().count() {
        return Ok(vec![Step::NotPresent(import_line)]);
    }

    let mut steps = Vec::new();
    steps.extend(backup::create(&claude_md)?);

    if filtered.is_empty() {
        fs::remove_file(&claude_md)?;
    } else {
        write_lines(&claude_md, &filtered)?;
    }
    steps.push(Step::Removed(claude_md.display().to_string()));
    Ok(steps)
}

fn write_lines(path: &Path, lines: &[&str]) -> Result<(), crate::Error> {
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    fs::write(path, out)?;
    Ok(())
}
