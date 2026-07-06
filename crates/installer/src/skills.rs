use std::fs;

use crate::paths::Paths;
use crate::Step;

pub fn install(paths: &Paths) -> Result<Step, crate::Error> {
    let link = paths.skills_link();
    let target = paths.skills_dir();

    if link.exists() || link.symlink_metadata().is_ok() {
        return Ok(Step::AlreadyExists(link.display().to_string()));
    }

    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }

    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link)?;

    Ok(Step::Created(link.display().to_string()))
}

pub fn uninstall(paths: &Paths) -> Result<Step, crate::Error> {
    let link = paths.skills_link();

    if link.symlink_metadata().is_err() {
        return Ok(Step::NotPresent(link.display().to_string()));
    }

    fs::remove_file(&link)?;
    Ok(Step::Removed(link.display().to_string()))
}
