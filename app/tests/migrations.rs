use resona_lib::db::{self, migrate, MigrateError, MIGRATIONS};
use rusqlite::{params, Connection};

fn table_names(conn: &Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .expect("prepare table list");
    stmt.query_map([], |row| row.get(0))
        .expect("query table list")
        .collect::<Result<_, _>>()
        .expect("read table list")
}

fn user_version(conn: &Connection) -> i64 {
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .expect("read user_version")
}

fn insert_track(conn: &Connection, id: &str, hash: &[u8]) {
    conn.execute(
        "INSERT INTO tracks (id, audio_hash, title, title_clean) VALUES (?1, ?2, 't', 't')",
        params![id, hash],
    )
    .expect("insert track");
}

#[test]
fn applies_every_migration_on_an_empty_database() {
    let mut conn = Connection::open_in_memory().expect("open");
    let applied = migrate(&mut conn).expect("migrate");

    assert_eq!(applied, MIGRATIONS.len());
    assert_eq!(user_version(&conn), MIGRATIONS.len() as i64);
    let tables = table_names(&conn);
    for expected in [
        "albums",
        "artists",
        "artwork",
        "collection_entries",
        "collections",
        "genres",
        "library_roots",
        "play_events",
        "settings",
        "track_credits",
        "track_files",
        "track_genres",
        "tracks",
    ] {
        assert!(
            tables.iter().any(|t| t == expected),
            "missing table {expected}"
        );
    }
}

#[test]
fn running_again_is_a_no_op() {
    let mut conn = Connection::open_in_memory().expect("open");
    migrate(&mut conn).expect("first run");
    let before = table_names(&conn);

    let applied = migrate(&mut conn).expect("second run");

    assert_eq!(applied, 0);
    assert_eq!(table_names(&conn), before);
    assert_eq!(user_version(&conn), MIGRATIONS.len() as i64);
}

#[test]
fn refuses_a_database_from_a_newer_build() {
    let mut conn = Connection::open_in_memory().expect("open");
    conn.pragma_update(None, "user_version", 99)
        .expect("set version");

    let err = migrate(&mut conn).expect_err("should refuse");

    assert!(matches!(err, MigrateError::TooNew { found: 99, .. }));
}

#[test]
fn removing_a_file_keeps_the_track_and_its_plays() {
    let conn = db::open_in_memory().expect("open");
    insert_track(&conn, "t1", b"hash-1");
    conn.execute(
        "INSERT INTO library_roots (id, path) VALUES (1, '/music')",
        [],
    )
    .expect("insert root");
    conn.execute(
        "INSERT INTO track_files (track_id, root_id, rel_path, size, mtime) VALUES ('t1', 1, 'a.flac', 1, 1)",
        [],
    )
    .expect("insert file");
    conn.execute(
        "INSERT INTO play_events (track_id, started_at, ended_at, position_ms, kind, source, context)
         VALUES ('t1', 1, 2, 1000, 'complete', 'local', 'queue')",
        [],
    )
    .expect("insert play");

    conn.execute("DELETE FROM track_files WHERE track_id = 't1'", [])
        .expect("delete file");

    let plays: i64 = conn
        .query_row(
            "SELECT count(*) FROM play_events WHERE track_id = 't1'",
            [],
            |r| r.get(0),
        )
        .expect("count plays");
    assert_eq!(plays, 1);
}

#[test]
fn a_track_with_plays_cannot_be_deleted() {
    let conn = db::open_in_memory().expect("open");
    insert_track(&conn, "t1", b"hash-1");
    conn.execute(
        "INSERT INTO play_events (track_id, started_at, ended_at, position_ms, kind, source, context)
         VALUES ('t1', 1, 2, 1000, 'skip', 'local', 'auto')",
        [],
    )
    .expect("insert play");

    let result = conn.execute("DELETE FROM tracks WHERE id = 't1'", []);

    assert!(result.is_err(), "deleting a track with history must fail");
}

#[test]
fn import_stubs_may_share_a_missing_audio_hash() {
    let conn = db::open_in_memory().expect("open");
    for id in ["stub-1", "stub-2"] {
        conn.execute(
            "INSERT INTO tracks (id, title, title_clean) VALUES (?1, 't', 't')",
            params![id],
        )
        .expect("insert stub");
    }
    let duplicate = conn.execute(
        "INSERT INTO tracks (id, audio_hash, title, title_clean) VALUES ('a', x'01', 't', 't'), ('b', x'01', 't', 't')",
        [],
    );
    assert!(
        duplicate.is_err(),
        "two tracks must not share an audio hash"
    );
}

#[test]
fn opening_a_file_enables_wal_and_foreign_keys() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = db::open(&dir.path().join("resona.db")).expect("open file");

    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |r| r.get(0))
        .expect("journal mode");
    let fks: i64 = conn
        .pragma_query_value(None, "foreign_keys", |r| r.get(0))
        .expect("foreign keys");
    assert_eq!(mode.to_lowercase(), "wal");
    assert_eq!(fks, 1);
}
