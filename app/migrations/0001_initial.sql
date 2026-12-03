-- library, catalog, play history, and playlists. see docs/architecture/er.md.

CREATE TABLE library_roots (
    id   INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE
);

CREATE TABLE artwork (
    id           TEXT PRIMARY KEY,
    content_hash BLOB NOT NULL UNIQUE,
    source       TEXT NOT NULL CHECK (source IN ('user', 'embedded', 'sidecar', 'online', 'generated')),
    width        INTEGER NOT NULL,
    height       INTEGER NOT NULL
);

CREATE TABLE artists (
    id           TEXT PRIMARY KEY,
    name         TEXT NOT NULL,
    sort_name    TEXT NOT NULL,
    mb_artist_id TEXT UNIQUE,
    artwork_id   TEXT REFERENCES artwork (id) ON DELETE SET NULL
);

CREATE TABLE albums (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL,
    album_artist_id TEXT REFERENCES artists (id) ON DELETE SET NULL,
    year            INTEGER,
    artwork_id      TEXT REFERENCES artwork (id) ON DELETE SET NULL,
    mb_release_id   TEXT UNIQUE
);

-- identity: a ulid assigned once. audio_hash is null only for stubs created by history imports.
CREATE TABLE tracks (
    id              TEXT PRIMARY KEY,
    audio_hash      BLOB UNIQUE,
    mb_recording_id TEXT UNIQUE,
    title           TEXT NOT NULL,
    title_clean     TEXT NOT NULL,
    version_tag     TEXT,
    duration_ms     INTEGER NOT NULL DEFAULT 0,
    album_id        TEXT REFERENCES albums (id) ON DELETE SET NULL,
    year            INTEGER
);

-- location: renames and moves only touch this table.
CREATE TABLE track_files (
    id       INTEGER PRIMARY KEY,
    track_id TEXT NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    root_id  INTEGER NOT NULL REFERENCES library_roots (id) ON DELETE CASCADE,
    rel_path TEXT NOT NULL,
    size     INTEGER NOT NULL,
    mtime    INTEGER NOT NULL,
    present  INTEGER NOT NULL DEFAULT 1 CHECK (present IN (0, 1)),
    UNIQUE (root_id, rel_path)
);
CREATE INDEX track_files_track ON track_files (track_id);

CREATE TABLE track_credits (
    track_id  TEXT NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    artist_id TEXT NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
    role      TEXT NOT NULL CHECK (role IN ('primary', 'featured', 'producer')),
    position  INTEGER NOT NULL,
    PRIMARY KEY (track_id, artist_id, role)
);
CREATE INDEX track_credits_artist ON track_credits (artist_id);

CREATE TABLE genres (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE track_genres (
    track_id TEXT NOT NULL REFERENCES tracks (id) ON DELETE CASCADE,
    genre_id INTEGER NOT NULL REFERENCES genres (id) ON DELETE CASCADE,
    PRIMARY KEY (track_id, genre_id)
);

-- history is never removed by a cascade: a track with plays cannot be deleted.
CREATE TABLE play_events (
    id            INTEGER PRIMARY KEY,
    track_id      TEXT NOT NULL REFERENCES tracks (id) ON DELETE RESTRICT,
    started_at    INTEGER NOT NULL,
    ended_at      INTEGER NOT NULL,
    position_ms   INTEGER NOT NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('complete', 'skip', 'partial')),
    source        TEXT NOT NULL CHECK (source IN ('local', 'spotify_import')),
    context       TEXT NOT NULL CHECK (context IN ('queue', 'auto', 'shuffle', 'search')),
    prev_track_id TEXT REFERENCES tracks (id) ON DELETE RESTRICT
);
CREATE INDEX play_events_track ON play_events (track_id, started_at);
CREATE INDEX play_events_started ON play_events (started_at);

CREATE TABLE collections (
    id         TEXT PRIMARY KEY,
    kind       TEXT NOT NULL DEFAULT 'playlist' CHECK (kind IN ('playlist')),
    name       TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE collection_entries (
    collection_id TEXT NOT NULL REFERENCES collections (id) ON DELETE CASCADE,
    track_id      TEXT NOT NULL REFERENCES tracks (id) ON DELETE RESTRICT,
    position      INTEGER NOT NULL,
    PRIMARY KEY (collection_id, position)
);

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
