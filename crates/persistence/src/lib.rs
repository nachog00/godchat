mod project_repo;
mod schema;
mod task_repo;

pub use project_repo::SqliteProjectRepo;
pub use task_repo::SqliteTaskRepo;

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

pub fn open(path: &Path) -> Result<Arc<Mutex<Connection>>, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    schema::initialize(&conn)?;
    Ok(Arc::new(Mutex::new(conn)))
}

pub fn open_in_memory() -> Result<Arc<Mutex<Connection>>, rusqlite::Error> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("PRAGMA foreign_keys=ON;")?;
    schema::initialize(&conn)?;
    Ok(Arc::new(Mutex::new(conn)))
}

#[cfg(test)]
mod tests;
