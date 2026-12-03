//! The single sqlite connection and its schema. Other modules borrow it; nothing else opens one.

mod migrate;

use std::path::Path;

use rusqlite::Connection;

pub use migrate::{migrate, MigrateError, MIGRATIONS};

/// Opens the database at `path`, applies connection pragmas, and brings the schema up to date.
pub fn open(path: &Path) -> Result<Connection, MigrateError> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

/// Opens a fresh in-memory database with the full schema. Used by tests across modules.
pub fn open_in_memory() -> Result<Connection, MigrateError> {
    let mut conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&mut conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> rusqlite::Result<()> {
    // foreign keys are off by default in sqlite; the schema's restrict rules depend on them
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    Ok(())
}
