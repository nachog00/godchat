mod backup;
mod directives;
mod mcp;
mod paths;
mod skills;

pub use paths::Paths;

use std::fs;
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot determine home directory")]
    NoHomeDir,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("invalid JSON in {path}")]
    InvalidJson {
        path: String,
        source: serde_json::Error,
    },
    #[error("malformed .mcp.json: missing or invalid mcpServers object")]
    MalformedMcpJson,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Created,
    Modified,
    Removed,
    BackedUp,
    AlreadyExists,
    NotPresent,
}

#[derive(Debug)]
pub enum Step {
    Created(String),
    Modified(String),
    Removed(String),
    BackedUp(String),
    AlreadyExists(String),
    NotPresent(String),
}

impl Step {
    pub fn kind(&self) -> StepKind {
        match self {
            Self::Created(_) => StepKind::Created,
            Self::Modified(_) => StepKind::Modified,
            Self::Removed(_) => StepKind::Removed,
            Self::BackedUp(_) => StepKind::BackedUp,
            Self::AlreadyExists(_) => StepKind::AlreadyExists,
            Self::NotPresent(_) => StepKind::NotPresent,
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created(p) => write!(f, "created {p}"),
            Self::Modified(p) => write!(f, "modified {p}"),
            Self::Removed(p) => write!(f, "removed {p}"),
            Self::BackedUp(p) => write!(f, "backed up {p}"),
            Self::AlreadyExists(p) => write!(f, "already exists: {p}"),
            Self::NotPresent(p) => write!(f, "not present: {p}"),
        }
    }
}

pub struct Report {
    pub steps: Vec<Step>,
}

pub fn setup() -> Result<Report, Error> {
    setup_with(&Paths::resolve()?)
}

pub fn uninstall() -> Result<Report, Error> {
    uninstall_with(&Paths::resolve()?)
}

pub fn setup_with(paths: &Paths) -> Result<Report, Error> {
    let mut steps = Vec::new();

    for dir in [&paths.config, &paths.data, &paths.cache] {
        if dir.exists() {
            steps.push(Step::AlreadyExists(dir.display().to_string()));
        } else {
            fs::create_dir_all(dir)?;
            steps.push(Step::Created(dir.display().to_string()));
        }
    }

    ensure_template_files(paths)?;

    steps.extend(directives::install(paths)?);
    steps.push(skills::install(paths)?);
    steps.extend(mcp::install(paths)?);

    Ok(Report { steps })
}

pub fn uninstall_with(paths: &Paths) -> Result<Report, Error> {
    let mut steps = Vec::new();

    steps.extend(directives::uninstall(paths)?);
    steps.push(skills::uninstall(paths)?);
    steps.extend(mcp::uninstall(paths)?);

    Ok(Report { steps })
}

fn ensure_template_files(paths: &Paths) -> Result<(), Error> {
    let directives = paths.directives_file();
    if !directives.exists() {
        fs::write(&directives, include_str!("templates/claude-directives.md"))?;
    }

    let skills_dir = paths.skills_dir();
    if !skills_dir.exists() {
        fs::create_dir_all(&skills_dir)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests;
