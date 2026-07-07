use rusqlite::Connection;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS projects (
    id     TEXT PRIMARY KEY,
    name   TEXT NOT NULL,
    tier   TEXT NOT NULL,
    status TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id     TEXT    NOT NULL REFERENCES projects(id),
    parent_id      INTEGER REFERENCES tasks(id),
    name           TEXT    NOT NULL,
    title          TEXT    NOT NULL,
    status         TEXT    NOT NULL,
    context_brief  TEXT,
    summary        TEXT,
    claude_session TEXT,
    created_at     TEXT    NOT NULL,
    updated_at     TEXT    NOT NULL
);
";

pub fn initialize(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(SCHEMA)
}
