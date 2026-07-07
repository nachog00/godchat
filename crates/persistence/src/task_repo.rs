use std::str::FromStr;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, params};

use godchat_core::ports::TaskRepo;
use godchat_core::types::*;

pub struct SqliteTaskRepo {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteTaskRepo {
    pub fn new(conn: Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }
}

impl TaskRepo for SqliteTaskRepo {
    fn create(&self, task: &Task<Conceptualizing>) -> TaskId {
        let conn = self.conn.lock().unwrap();
        let s = task.to_summary();
        conn.execute(
            "INSERT INTO tasks (project_id, parent_id, name, title, status,
                                context_brief, summary, claude_session,
                                created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                s.project_id.as_str(),
                s.parent_id.as_ref().map(TaskId::as_i64),
                s.name.as_str(),
                s.title,
                s.status.to_string(),
                s.context_brief,
                s.summary,
                s.claude_session,
                s.created_at.to_rfc3339(),
                s.updated_at.to_rfc3339(),
            ],
        )
        .expect("failed to insert task");

        let id = conn.last_insert_rowid();
        TaskId::parse(id).expect("sqlite rowid should be positive")
    }

    fn get(&self, id: &TaskId) -> Option<TaskSummary> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, project_id, parent_id, name, title, status,
                    context_brief, summary, claude_session,
                    created_at, updated_at
             FROM tasks WHERE id = ?1",
            params![id.as_i64()],
            row_to_summary,
        )
        .ok()
    }

    fn get_by_name(&self, project_id: &ProjectId, name: &TaskName) -> Option<TaskSummary> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, project_id, parent_id, name, title, status,
                    context_brief, summary, claude_session,
                    created_at, updated_at
             FROM tasks WHERE project_id = ?1 AND name = ?2",
            params![project_id.as_str(), name.as_str()],
            row_to_summary,
        )
        .ok()
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Vec<TaskSummary> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, project_id, parent_id, name, title, status,
                        context_brief, summary, claude_session,
                        created_at, updated_at
                 FROM tasks WHERE project_id = ?1",
            )
            .expect("failed to prepare list query");

        stmt.query_map(params![project_id.as_str()], row_to_summary)
            .expect("failed to query tasks")
            .filter_map(Result::ok)
            .collect()
    }

    fn save(&self, task: &TaskSummary) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE tasks SET status = ?1, context_brief = ?2, summary = ?3,
                              claude_session = ?4, updated_at = ?5
             WHERE id = ?6",
            params![
                task.status.to_string(),
                task.context_brief,
                task.summary,
                task.claude_session,
                task.updated_at.to_rfc3339(),
                task.id.as_i64(),
            ],
        )
        .expect("failed to update task");
    }

    fn children(&self, parent_id: &TaskId) -> Vec<TaskSummary> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, project_id, parent_id, name, title, status,
                        context_brief, summary, claude_session,
                        created_at, updated_at
                 FROM tasks WHERE parent_id = ?1",
            )
            .expect("failed to prepare children query");

        stmt.query_map(params![parent_id.as_i64()], row_to_summary)
            .expect("failed to query children")
            .filter_map(Result::ok)
            .collect()
    }
}

fn row_to_summary(row: &Row<'_>) -> rusqlite::Result<TaskSummary> {
    let id: i64 = row.get("id")?;
    let project_id: String = row.get("project_id")?;
    let parent_id: Option<i64> = row.get("parent_id")?;
    let name: String = row.get("name")?;
    let title: String = row.get("title")?;
    let status: String = row.get("status")?;
    let context_brief: Option<String> = row.get("context_brief")?;
    let summary: Option<String> = row.get("summary")?;
    let claude_session: Option<String> = row.get("claude_session")?;
    let created_at: String = row.get("created_at")?;
    let updated_at: String = row.get("updated_at")?;

    let conv_err = |e: Box<dyn std::error::Error + Send + Sync>| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, e)
    };

    Ok(TaskSummary {
        id: TaskId::parse(id).map_err(|e| conv_err(Box::new(e)))?,
        project_id: ProjectId::parse(project_id).map_err(|e| conv_err(Box::new(e)))?,
        parent_id: parent_id.map(TaskId::parse).transpose().map_err(|e| conv_err(Box::new(e)))?,
        name: TaskName::parse(name).map_err(|e| conv_err(Box::new(e)))?,
        title,
        status: TaskStatus::from_str(&status).map_err(|e| conv_err(Box::new(e)))?,
        context_brief,
        summary,
        claude_session,
        created_at: DateTime::parse_from_rfc3339(&created_at)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|e| conv_err(Box::new(e)))?,
        updated_at: DateTime::parse_from_rfc3339(&updated_at)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|e| conv_err(Box::new(e)))?,
    })
}
