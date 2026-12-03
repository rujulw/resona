# data model

the tables behind the library, the catalog, play history, and playlists. the key split is
between `tracks` (what a recording is) and `track_files` (where a copy of it lives): renaming,
moving, or retagging a file only touches `track_files`, so plays and playlist entries stay put.

```mermaid
erDiagram
    library_roots ||--o{ track_files : contains
    tracks ||--o{ track_files : "located at"
    albums ||--o{ tracks : contains
    artists ||--o{ albums : "album artist"
    tracks ||--o{ track_credits : has
    artists ||--o{ track_credits : credited
    tracks ||--o{ track_genres : tagged
    genres ||--o{ track_genres : groups
    tracks ||--o{ play_events : played
    tracks |o--o{ play_events : "played before"
    collections ||--o{ collection_entries : orders
    tracks ||--o{ collection_entries : "appears in"
    artwork |o--o{ albums : cover
    artwork |o--o{ artists : photo

    tracks {
        text id PK "ulid, assigned once"
        blob audio_hash UK "null for import stubs"
        text mb_recording_id
        text title
        text title_clean
        text version_tag
        int duration_ms
        text album_id FK
        int year
    }
    track_files {
        int id PK
        text track_id FK
        int root_id FK
        text rel_path
        int size
        int mtime
        int present
    }
    library_roots {
        int id PK
        text path UK
    }
    artists {
        text id PK
        text name
        text sort_name
        text mb_artist_id
        text artwork_id FK
    }
    albums {
        text id PK
        text title
        text album_artist_id FK
        int year
        text artwork_id FK
        text mb_release_id
    }
    track_credits {
        text track_id FK
        text artist_id FK
        text role "primary, featured, producer"
        int position
    }
    genres {
        int id PK
        text name UK
    }
    track_genres {
        text track_id FK
        int genre_id FK
    }
    play_events {
        int id PK
        text track_id FK
        int started_at
        int ended_at
        int position_ms
        text kind "complete, skip, partial"
        text source "local, spotify_import"
        text context "queue, auto, shuffle, search"
        text prev_track_id FK
    }
    collections {
        text id PK
        text kind "playlist"
        text name
        int created_at
    }
    collection_entries {
        text collection_id FK
        text track_id FK
        int position
    }
    artwork {
        text id PK
        blob content_hash UK
        text source "user, embedded, sidecar, online, generated"
        int width
        int height
    }
```

## rules
- a track with plays or playlist entries is never deleted. when its last file disappears, its
  `track_files` rows are marked `present = 0` and the track shows as missing.
- `play_events.kind` and `prev_track_id` exist from the first migration, because skips and
  sequences are the training signal for insights.
- plays imported for files that are not in the library attach to a stub track with no
  `audio_hash` and no files. the stub is linked when a matching file shows up.
- search indexes, the lookup job queue, and user overrides arrive in later migrations with the
  features that use them.
