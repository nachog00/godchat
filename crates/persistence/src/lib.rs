mod project_repo;
mod schema;
mod task_repo;

pub use project_repo::SqliteProjectRepo;
pub use task_repo::SqliteTaskRepo;

use std::path::Path;

use rusqlite::Connection;

pub fn open(path: &Path) -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    schema::initialize(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection, rusqlite::Error> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys=ON;")?;
    schema::initialize(&conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests;
