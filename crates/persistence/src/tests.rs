use godchat_core::mocks::fixtures::{pid, tname};
use godchat_core::ports::{ProjectRepo, TaskRepo};
use godchat_core::types::*;

use crate::{SqliteProjectRepo, SqliteTaskRepo, open_in_memory};

const ALPHA: &str = "alpha";

fn alpha_project() -> Project {
    Project {
        id: pid(ALPHA),
        name: "Alpha".into(),
        tier: Tier::Critical,
        status: ProjectStatus::Active,
    }
}

fn task_for(project: &str) -> Task<Conceptualizing> {
    let now = Utc::now();
    Task::new(TaskData {
        id: TaskId::parse(1).unwrap(),
        project_id: pid(project),
        parent_id: None,
        name: tname("fix-auth"),
        title: "Fix authentication".into(),
        context_brief: Some("auth is broken".into()),
        summary: None,
        claude_session: Some(format!("{project}-fix-auth")),
        created_at: now,
        updated_at: now,
    })
}

// -- ProjectRepo tests --

#[test]
fn project_upsert_and_get() {
    let conn = open_in_memory().unwrap();
    let repo = SqliteProjectRepo::new(conn);

    let project = alpha_project();
    repo.upsert(&project);
    let found = repo.get(&pid(ALPHA)).unwrap();

    assert_eq!(found.name, project.name);
    assert_eq!(found.tier, Tier::Critical);
    assert_eq!(found.status, ProjectStatus::Active);
}

#[test]
fn project_get_missing_returns_none() {
    let conn = open_in_memory().unwrap();
    let repo = SqliteProjectRepo::new(conn);

    assert!(repo.get(&pid("nope")).is_none());
}

#[test]
fn project_upsert_overwrites() {
    let conn = open_in_memory().unwrap();
    let repo = SqliteProjectRepo::new(conn);

    repo.upsert(&alpha_project());

    let mut updated = alpha_project();
    updated.name = "Alpha Reloaded".into();
    updated.tier = Tier::Side;
    repo.upsert(&updated);

    let found = repo.get(&pid(ALPHA)).unwrap();
    assert_eq!(found.name, "Alpha Reloaded");
    assert_eq!(found.tier, Tier::Side);
}

#[test]
fn project_list_returns_all() {
    let conn = open_in_memory().unwrap();
    let repo = SqliteProjectRepo::new(conn);

    repo.upsert(&alpha_project());
    repo.upsert(&Project {
        id: pid("beta"),
        name: "Beta".into(),
        tier: Tier::Side,
        status: ProjectStatus::Active,
    });

    assert_eq!(repo.list().len(), 2);
}

// -- TaskRepo tests --

#[test]
fn task_create_and_get() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let id = tasks.create(&task_for(ALPHA));

    let found = tasks.get(&id).unwrap();
    assert_eq!(found.name, tname("fix-auth"));
    assert_eq!(found.status, TaskStatus::Conceptualizing);
    assert_eq!(found.context_brief.as_deref(), Some("auth is broken"));
}

#[test]
fn task_create_assigns_incrementing_ids() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let id1 = tasks.create(&task_for(ALPHA));
    let id2 = tasks.create(&task_for(ALPHA));

    assert_eq!(id1.as_i64(), 1);
    assert_eq!(id2.as_i64(), 2);
}

#[test]
fn task_save_persists_changes() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let id = tasks.create(&task_for(ALPHA));

    let mut summary = tasks.get(&id).unwrap();
    summary.status = TaskStatus::Executing;
    summary.updated_at = Utc::now();
    tasks.save(&summary);

    let found = tasks.get(&id).unwrap();
    assert_eq!(found.status, TaskStatus::Executing);
}

#[test]
fn task_list_by_project_filters() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    projects.upsert(&Project {
        id: pid("other"),
        name: "Other".into(),
        tier: Tier::Idea,
        status: ProjectStatus::Active,
    });

    tasks.create(&task_for(ALPHA));
    tasks.create(&task_for("other"));

    let alpha_tasks = tasks.list_by_project(&pid(ALPHA));
    assert_eq!(alpha_tasks.len(), 1);
}

#[test]
fn task_children() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let parent_id = tasks.create(&task_for(ALPHA));

    let now = Utc::now();
    let child = Task::new(TaskData {
        id: TaskId::parse(1).unwrap(),
        project_id: pid(ALPHA),
        parent_id: Some(parent_id.clone()),
        name: tname("subtask"),
        title: "A subtask".into(),
        context_brief: None,
        summary: None,
        claude_session: None,
        created_at: now,
        updated_at: now,
    });
    tasks.create(&child);

    let kids = tasks.children(&parent_id);
    assert_eq!(kids.len(), 1);
    assert_eq!(kids[0].name, tname("subtask"));
}

#[test]
fn task_timestamps_roundtrip() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let id = tasks.create(&task_for(ALPHA));

    let found = tasks.get(&id).unwrap();
    assert!(found.created_at <= Utc::now());
    assert!(found.updated_at <= Utc::now());
    assert_eq!(found.created_at, found.updated_at);
}

#[test]
fn task_complete_persists_summary() {
    let conn = open_in_memory().unwrap();
    let projects = SqliteProjectRepo::new(conn.clone());
    let tasks = SqliteTaskRepo::new(conn);

    projects.upsert(&alpha_project());
    let id = tasks.create(&task_for(ALPHA));

    let mut summary = tasks.get(&id).unwrap();
    summary.status = TaskStatus::Completed;
    summary.summary = Some("shipped it".into());
    summary.updated_at = Utc::now();
    tasks.save(&summary);

    let found = tasks.get(&id).unwrap();
    assert_eq!(found.status, TaskStatus::Completed);
    assert_eq!(found.summary.as_deref(), Some("shipped it"));
}
