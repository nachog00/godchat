use std::fs;

use tempfile::TempDir;

use crate::{Paths, Step, setup_with, uninstall_with};

fn test_paths() -> (TempDir, Paths) {
    let tmp = TempDir::new().unwrap();
    let paths = Paths::rooted(tmp.path());
    fs::create_dir_all(&paths.claude_dir).unwrap();
    (tmp, paths)
}

fn step_tags(steps: &[Step]) -> Vec<&'static str> {
    steps
        .iter()
        .map(|s| match s {
            Step::Created(_) => "created",
            Step::Modified(_) => "modified",
            Step::Removed(_) => "removed",
            Step::BackedUp(_) => "backed_up",
            Step::AlreadyExists(_) => "already_exists",
            Step::NotPresent(_) => "not_present",
        })
        .collect()
}

#[test]
fn setup_creates_dirs_and_integration_points() {
    let (_tmp, paths) = test_paths();

    let report = setup_with(&paths).unwrap();

    assert!(paths.config.exists());
    assert!(paths.data.exists());
    assert!(paths.cache.exists());
    assert!(paths.directives_file().exists());
    assert!(paths.skills_dir().exists());
    assert!(paths.skills_link().symlink_metadata().is_ok());
    assert!(paths.mcp_json().exists());

    let claude_md = fs::read_to_string(paths.claude_md()).unwrap();
    assert!(claude_md.contains(&paths.import_line()));

    let mcp = fs::read_to_string(paths.mcp_json()).unwrap();
    let mcp_json: serde_json::Value = serde_json::from_str(&mcp).unwrap();
    assert!(mcp_json["mcpServers"]["godchat"].is_object());

    assert_eq!(
        step_tags(&report.steps),
        vec!["created", "created", "created", "created", "created", "modified"],
    );
}

#[test]
fn setup_is_idempotent() {
    let (_tmp, paths) = test_paths();

    setup_with(&paths).unwrap();
    let report = setup_with(&paths).unwrap();

    assert_eq!(
        step_tags(&report.steps),
        vec![
            "already_exists",
            "already_exists",
            "already_exists",
            "already_exists",
            "already_exists",
            "already_exists",
        ],
    );
}

#[test]
fn uninstall_reverses_setup() {
    let (_tmp, paths) = test_paths();

    setup_with(&paths).unwrap();
    let report = uninstall_with(&paths).unwrap();

    let claude_md = fs::read_to_string(paths.claude_md()).unwrap();
    assert!(!claude_md.contains(&paths.import_line()));
    assert!(paths.skills_link().symlink_metadata().is_err());

    let mcp: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(paths.mcp_json()).unwrap()).unwrap();
    assert!(mcp["mcpServers"]["godchat"].is_null());

    assert_eq!(
        step_tags(&report.steps),
        vec!["backed_up", "removed", "removed", "backed_up", "removed"],
    );
}

#[test]
fn uninstall_on_clean_slate_is_safe() {
    let (_tmp, paths) = test_paths();

    let report = uninstall_with(&paths).unwrap();

    assert_eq!(
        step_tags(&report.steps),
        vec!["not_present", "not_present", "not_present"],
    );
}

#[test]
fn setup_preserves_existing_claude_md_content() {
    let (_tmp, paths) = test_paths();
    let existing = "# My existing CLAUDE.md\nSome content here\n";
    fs::write(paths.claude_md(), existing).unwrap();

    let report = setup_with(&paths).unwrap();

    let content = fs::read_to_string(paths.claude_md()).unwrap();
    assert!(content.starts_with(existing));
    assert!(content.contains(&paths.import_line()));

    assert!(step_tags(&report.steps).contains(&"backed_up"));
}

#[test]
fn setup_backs_up_claude_md_before_modifying() {
    let (_tmp, paths) = test_paths();
    let existing = "# My existing CLAUDE.md\n";
    fs::write(paths.claude_md(), existing).unwrap();

    setup_with(&paths).unwrap();

    let backup = paths.claude_dir.join("CLAUDE.md.gc-backup");
    assert!(backup.exists());
    assert_eq!(fs::read_to_string(backup).unwrap(), existing);
}

#[test]
fn setup_backs_up_mcp_json_before_modifying() {
    let (_tmp, paths) = test_paths();
    let existing = r#"{"mcpServers": {"other": {"command": "other"}}}"#;
    fs::write(paths.mcp_json(), existing).unwrap();

    setup_with(&paths).unwrap();

    let backup = paths.claude_dir.join(".mcp.json.gc-backup");
    assert!(backup.exists());
    assert_eq!(fs::read_to_string(backup).unwrap(), existing);
}

#[test]
fn backup_is_not_overwritten_on_second_run() {
    let (_tmp, paths) = test_paths();
    let original = "# Original content\n";
    fs::write(paths.claude_md(), original).unwrap();

    setup_with(&paths).unwrap();

    // Manually modify CLAUDE.md so a second setup would want to back up again
    let modified = fs::read_to_string(paths.claude_md()).unwrap();
    assert_ne!(modified, original);

    // Uninstall and re-setup — backup should still be the original
    uninstall_with(&paths).unwrap();
    setup_with(&paths).unwrap();

    let backup = paths.claude_dir.join("CLAUDE.md.gc-backup");
    assert_eq!(fs::read_to_string(backup).unwrap(), original);
}

#[test]
fn uninstall_preserves_other_claude_md_content() {
    let (_tmp, paths) = test_paths();
    let existing = "# My existing CLAUDE.md\nSome content here\n";
    fs::write(paths.claude_md(), existing).unwrap();

    setup_with(&paths).unwrap();
    uninstall_with(&paths).unwrap();

    let content = fs::read_to_string(paths.claude_md()).unwrap();
    assert!(content.contains("My existing CLAUDE.md"));
    assert!(content.contains("Some content here"));
    assert!(!content.contains(&paths.import_line()));
}

#[test]
fn setup_preserves_existing_mcp_servers() {
    let (_tmp, paths) = test_paths();
    let existing = r#"{"mcpServers": {"other-tool": {"command": "other"}}}"#;
    fs::write(paths.mcp_json(), existing).unwrap();

    setup_with(&paths).unwrap();

    let mcp: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(paths.mcp_json()).unwrap()).unwrap();
    assert!(mcp["mcpServers"]["other-tool"].is_object());
    assert!(mcp["mcpServers"]["godchat"].is_object());
}

#[test]
fn uninstall_preserves_other_mcp_servers() {
    let (_tmp, paths) = test_paths();
    let existing = r#"{"mcpServers": {"other-tool": {"command": "other"}}}"#;
    fs::write(paths.mcp_json(), existing).unwrap();

    setup_with(&paths).unwrap();
    uninstall_with(&paths).unwrap();

    let mcp: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(paths.mcp_json()).unwrap()).unwrap();
    assert!(mcp["mcpServers"]["other-tool"].is_object());
    assert!(mcp["mcpServers"]["godchat"].is_null());
}
