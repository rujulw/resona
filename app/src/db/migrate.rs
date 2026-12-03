use rusqlite::{Connection, TransactionBehavior};

/// Every migration, in order. The schema version is the number applied, stored in
/// `PRAGMA user_version`. Migrations are append-only: never edit one that has shipped.
pub const MIGRATIONS: &[&str] = &[include_str!("../../migrations/0001_initial.sql")];

#[derive(Debug, thiserror::Error)]
pub enum MigrateError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("database schema version {found} is newer than this build supports ({supported})")]
    TooNew { found: usize, supported: usize },
}

/// Applies every migration the database has not seen yet. Each one runs in its own
/// transaction together with the version bump, so a failure leaves the previous version intact.
pub fn migrate(conn: &mut Connection) -> Result<usize, MigrateError> {
    let current = schema_version(conn)?;
    if current > MIGRATIONS.len() {
        return Err(MigrateError::TooNew {
            found: current,
            supported: MIGRATIONS.len(),
        });
    }

    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version_value(index + 1))?;
        tx.commit()?;
    }

    Ok(MIGRATIONS.len() - current)
}

pub(crate) fn schema_version(conn: &Connection) -> rusqlite::Result<usize> {
    let raw: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    // user_version is a signed 32-bit field; a negative value can only come from outside resona
    Ok(usize::try_from(raw).unwrap_or(usize::MAX))
}

fn version_value(version: usize) -> i64 {
    // the migration list will never come close to i64::MAX entries
    i64::try_from(version).unwrap_or(i64::MAX)
}
