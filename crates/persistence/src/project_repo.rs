use std::str::FromStr;
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, Row, params};

use godchat_core::ports::ProjectRepo;
use godchat_core::types::*;

pub struct SqliteProjectRepo {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteProjectRepo {
    pub fn new(conn: Arc<Mutex<Connection>>) -> Self {
        Self { conn }
    }
}

impl ProjectRepo for SqliteProjectRepo {
    fn list(&self) -> Vec<Project> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, name, tier, status FROM projects")
            .expect("failed to prepare list query");

        stmt.query_map([], row_to_project)
            .expect("failed to query projects")
            .filter_map(Result::ok)
            .collect()
    }

    fn get(&self, id: &ProjectId) -> Option<Project> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, name, tier, status FROM projects WHERE id = ?1",
            params![id.as_str()],
            row_to_project,
        )
        .ok()
    }

    fn upsert(&self, project: &Project) {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO projects (id, name, tier, status)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 tier = excluded.tier,
                 status = excluded.status",
            params![
                project.id.as_str(),
                project.name,
                project.tier.to_string(),
                project.status.to_string(),
            ],
        )
        .expect("failed to upsert project");
    }
}

fn row_to_project(row: &Row<'_>) -> rusqlite::Result<Project> {
    let id: String = row.get("id")?;
    let name: String = row.get("name")?;
    let tier: String = row.get("tier")?;
    let status: String = row.get("status")?;

    Ok(Project {
        id: ProjectId::parse(id).map_err(|e| rusqlite::Error::FromSqlConversionFailure(
            0, rusqlite::types::Type::Text, Box::new(e),
        ))?,
        name,
        tier: Tier::from_str(&tier).map_err(|e| rusqlite::Error::FromSqlConversionFailure(
            0, rusqlite::types::Type::Text, Box::new(e),
        ))?,
        status: ProjectStatus::from_str(&status).map_err(|e| rusqlite::Error::FromSqlConversionFailure(
            0, rusqlite::types::Type::Text, Box::new(e),
        ))?,
    })
}
