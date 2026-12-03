# catalog classes

the rust types in `app/src/catalog/` and the repositories that read and write them. ids are
newtypes so a track id can never be passed where an artist id is expected. repositories borrow
the single connection from `db` and use parameterized queries only.

```mermaid
classDiagram
    class TrackId { +String }
    class ArtistId { +String }
    class AlbumId { +String }
    class AudioHash { +[u8; 32] }

    class Track {
        +TrackId id
        +Option~AudioHash~ audio_hash
        +Option~String~ mb_recording_id
        +String title
        +String title_clean
        +Option~String~ version_tag
        +u32 duration_ms
        +Option~AlbumId~ album_id
        +Option~i32~ year
    }
    class TrackFile {
        +i64 id
        +TrackId track_id
        +i64 root_id
        +String rel_path
        +u64 size
        +i64 mtime
        +bool present
    }
    class Artist {
        +ArtistId id
        +String name
        +String sort_name
        +Option~String~ mb_artist_id
    }
    class Album {
        +AlbumId id
        +String title
        +Option~ArtistId~ album_artist_id
        +Option~i32~ year
        +Option~String~ mb_release_id
    }
    class Credit {
        +ArtistId artist_id
        +CreditRole role
        +u32 position
    }
    class CreditRole {
        <<enumeration>>
        Primary
        Featured
        Producer
    }

    class TrackRepository {
        +insert(NewTrack) Track
        +get(TrackId) Option~Track~
        +find_by_audio_hash(AudioHash) Option~Track~
        +find_by_recording_id(str) Option~Track~
        +add_file(TrackId, NewFile) TrackFile
        +files(TrackId) Vec~TrackFile~
        +move_file(i64, i64, str)
        +mark_missing(i64)
        +set_credits(TrackId, Credit[])
        +credits(TrackId) Vec~Credit~
    }
    class ArtistRepository {
        +insert(name, sort_name) Artist
        +get(ArtistId) Option~Artist~
        +find_by_name(str) Option~Artist~
        +credited_tracks(ArtistId, CreditRole) Vec~TrackId~
    }
    class AlbumRepository {
        +insert(NewAlbum) Album
        +get(AlbumId) Option~Album~
        +tracks(AlbumId) Vec~Track~
    }

    Track "1" --> "0..*" TrackFile : located at
    Track "1" --> "0..*" Credit : credits
    Credit --> CreditRole
    Credit "0..*" --> "1" Artist
    Album "0..1" <-- "0..*" Track : on
    Album --> "0..1" Artist : album artist
    TrackRepository ..> Track
    TrackRepository ..> TrackFile
    TrackRepository ..> Credit
    ArtistRepository ..> Artist
    AlbumRepository ..> Album
```

files and credits belong to their track, so `TrackRepository` owns them instead of having
repositories of their own. `set_credits` replaces a track's credits in one transaction, so a
rescan never leaves a half-written credit list.
