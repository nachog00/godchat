use std::fs;
use std::path::{Path, PathBuf};

use crate::Step;

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".gc-backup");
    path.with_file_name(name)
}

pub fn create(path: &Path) -> Result<Option<Step>, crate::Error> {
    if !path.exists() {
        return Ok(None);
    }

    let dest = backup_path(path);
    if dest.exists() {
        return Ok(None);
    }

    fs::copy(path, &dest)?;
    Ok(Some(Step::BackedUp(path.display().to_string())))
}
