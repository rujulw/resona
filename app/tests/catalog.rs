use resona_lib::catalog::{
    AlbumRepository, ArtistRepository, AudioHash, Credit, CreditRole, NewAlbum, NewFile, NewTrack,
    TrackRepository,
};
use resona_lib::db;
use rusqlite::Connection;

fn conn_with_root() -> Connection {
    let conn = db::open_in_memory().expect("open");
    conn.execute(
        "INSERT INTO library_roots (id, path) VALUES (1, '/music')",
        [],
    )
    .expect("insert root");
    conn
}

fn new_track(title: &str, hash: Option<u8>) -> NewTrack {
    NewTrack {
        audio_hash: hash.map(|b| AudioHash([b; 32])),
        mb_recording_id: None,
        title: title.to_owned(),
        title_clean: title.to_owned(),
        version_tag: None,
        duration_ms: 180_000,
        album_id: None,
        year: Some(2024),
    }
}

fn file(path: &str) -> NewFile {
    NewFile {
        root_id: 1,
        rel_path: path.to_owned(),
        size: 4_000_000,
        mtime: 1_700_000_000,
    }
}

#[test]
fn inserted_track_round_trips() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);

    let inserted = tracks.insert(new_track("intro", Some(7))).expect("insert");
    let loaded = tracks
        .get(&inserted.id)
        .expect("get")
        .expect("track exists");

    assert_eq!(loaded, inserted);
    assert_eq!(loaded.id.as_str().len(), 26, "ids are ulids");
}

#[test]
fn finds_a_track_by_audio_hash_and_recording_id() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let mut new = new_track("song", Some(1));
    new.mb_recording_id = Some("rec-1".to_owned());
    let inserted = tracks.insert(new).expect("insert");

    let by_hash = tracks
        .find_by_audio_hash(&AudioHash([1; 32]))
        .expect("by hash");
    let by_mbid = tracks.find_by_recording_id("rec-1").expect("by mbid");
    let missing = tracks
        .find_by_audio_hash(&AudioHash([2; 32]))
        .expect("no match");

    assert_eq!(by_hash.map(|t| t.id), Some(inserted.id.clone()));
    assert_eq!(by_mbid.map(|t| t.id), Some(inserted.id));
    assert!(missing.is_none());
}

#[test]
fn moving_a_file_keeps_the_same_track() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let track = tracks.insert(new_track("song", Some(1))).expect("insert");
    let added = tracks
        .add_file(&track.id, file("old/song.flac"))
        .expect("add file");

    tracks
        .move_file(added.id, 1, "new/song.flac")
        .expect("move");

    let files = tracks.files(&track.id).expect("files");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].rel_path, "new/song.flac");
    assert_eq!(files[0].track_id, track.id);
}

#[test]
fn duplicate_copies_share_one_track() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let track = tracks.insert(new_track("song", Some(1))).expect("insert");

    tracks
        .add_file(&track.id, file("a/song.flac"))
        .expect("first copy");
    tracks
        .add_file(&track.id, file("b/song.flac"))
        .expect("second copy");

    assert_eq!(tracks.files(&track.id).expect("files").len(), 2);
}

#[test]
fn a_missing_file_is_flagged_not_removed() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let track = tracks.insert(new_track("song", Some(1))).expect("insert");
    let added = tracks
        .add_file(&track.id, file("song.flac"))
        .expect("add file");

    tracks.mark_missing(added.id).expect("mark missing");

    let files = tracks.files(&track.id).expect("files");
    assert_eq!(files.len(), 1);
    assert!(!files[0].present);
}

#[test]
fn credits_keep_role_and_order_and_replace_atomically() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let artists = ArtistRepository::new(&conn);
    let main = artists.insert("Adéla", "Adéla").expect("artist");
    let guest = artists.insert("Guest", "Guest").expect("artist");
    let track = tracks.insert(new_track("duet", Some(3))).expect("insert");

    let first = vec![
        Credit {
            artist_id: main.id.clone(),
            role: CreditRole::Primary,
            position: 0,
        },
        Credit {
            artist_id: guest.id.clone(),
            role: CreditRole::Featured,
            position: 0,
        },
    ];
    tracks.set_credits(&track.id, &first).expect("set credits");
    assert_eq!(tracks.credits(&track.id).expect("credits"), first);

    let second = vec![Credit {
        artist_id: main.id.clone(),
        role: CreditRole::Primary,
        position: 0,
    }];
    tracks
        .set_credits(&track.id, &second)
        .expect("replace credits");
    assert_eq!(tracks.credits(&track.id).expect("credits"), second);
}

#[test]
fn featured_appearances_are_listed_per_artist() {
    let conn = conn_with_root();
    let tracks = TrackRepository::new(&conn);
    let artists = ArtistRepository::new(&conn);
    let main = artists.insert("Main", "Main").expect("artist");
    let guest = artists.insert("Guest", "Guest").expect("artist");
    let track = tracks.insert(new_track("collab", Some(4))).expect("insert");
    tracks
        .set_credits(
            &track.id,
            &[
                Credit {
                    artist_id: main.id.clone(),
                    role: CreditRole::Primary,
                    position: 0,
                },
                Credit {
                    artist_id: guest.id.clone(),
                    role: CreditRole::Featured,
                    position: 0,
                },
            ],
        )
        .expect("set credits");

    let featured = artists
        .credited_tracks(&guest.id, CreditRole::Featured)
        .expect("featured");
    let guest_primary = artists
        .credited_tracks(&guest.id, CreditRole::Primary)
        .expect("primary");

    assert_eq!(featured, vec![track.id]);
    assert!(guest_primary.is_empty());
}

#[test]
fn artist_lookup_ignores_case() {
    let conn = conn_with_root();
    let artists = ArtistRepository::new(&conn);
    let inserted = artists
        .insert("Phoebe Bridgers", "Bridgers, Phoebe")
        .expect("artist");

    let found = artists.find_by_name("phoebe bridgers").expect("lookup");

    assert_eq!(found.map(|a| a.id), Some(inserted.id));
}

#[test]
fn album_lists_its_tracks() {
    let conn = conn_with_root();
    let artists = ArtistRepository::new(&conn);
    let albums = AlbumRepository::new(&conn);
    let tracks = TrackRepository::new(&conn);
    let artist = artists.insert("Band", "Band").expect("artist");
    let album = albums
        .insert(NewAlbum {
            title: "record".to_owned(),
            album_artist_id: Some(artist.id),
            year: Some(2020),
            mb_release_id: None,
        })
        .expect("album");
    for (title, hash) in [("b side", 1), ("a side", 2)] {
        let mut new = new_track(title, Some(hash));
        new.album_id = Some(album.id.clone());
        tracks.insert(new).expect("track");
    }

    let listed: Vec<String> = albums
        .tracks(&album.id)
        .expect("tracks")
        .into_iter()
        .map(|t| t.title)
        .collect();

    assert_eq!(
        albums.get(&album.id).expect("get").map(|a| a.title),
        Some("record".to_owned())
    );
    assert_eq!(listed, vec!["a side", "b side"]);
}

#[test]
fn queries_treat_input_as_data() {
    let conn = conn_with_root();
    let artists = ArtistRepository::new(&conn);
    let hostile = "x' OR '1'='1";
    artists.insert("real", "real").expect("artist");

    let found = artists.find_by_name(hostile).expect("lookup");
    let stored = artists
        .insert(hostile, hostile)
        .expect("insert hostile name");

    assert!(found.is_none());
    assert_eq!(
        artists.get(&stored.id).expect("get").map(|a| a.name),
        Some(hostile.to_owned())
    );
}
