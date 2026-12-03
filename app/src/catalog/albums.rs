use rusqlite::{params, Connection, OptionalExtension, Row};

use super::tracks::{RawTrack, TRACK_SELECT};
use super::{Album, AlbumId, ArtistId, Result, Track};

pub struct NewAlbum {
    pub title: String,
    pub album_artist_id: Option<ArtistId>,
    pub year: Option<i32>,
    pub mb_release_id: Option<String>,
}

pub struct AlbumRepository<'c> {
    conn: &'c Connection,
}

impl<'c> AlbumRepository<'c> {
    pub fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    pub fn insert(&self, new: NewAlbum) -> Result<Album> {
        let album = Album {
            id: AlbumId::generate(),
            title: new.title,
            album_artist_id: new.album_artist_id,
            year: new.year,
            mb_release_id: new.mb_release_id,
        };
        self.conn.execute(
            "INSERT INTO albums (id, title, album_artist_id, year, mb_release_id) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                album.id.as_str(),
                album.title,
                album.album_artist_id.as_ref().map(ArtistId::as_str),
                album.year,
                album.mb_release_id,
            ],
        )?;
        Ok(album)
    }

    pub fn get(&self, id: &AlbumId) -> Result<Option<Album>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, title, album_artist_id, year, mb_release_id FROM albums WHERE id = ?1",
                [id.as_str()],
                album_from_row,
            )
            .optional()?)
    }

    pub fn tracks(&self, id: &AlbumId) -> Result<Vec<Track>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TRACK_SELECT} FROM tracks WHERE album_id = ?1 ORDER BY title_clean"
        ))?;
        let rows = stmt.query_map([id.as_str()], RawTrack::from_row)?;
        rows.map(|raw| raw?.into_track()).collect()
    }
}

fn album_from_row(row: &Row<'_>) -> rusqlite::Result<Album> {
    Ok(Album {
        id: AlbumId(row.get(0)?),
        title: row.get(1)?,
        album_artist_id: row.get::<_, Option<String>>(2)?.map(ArtistId),
        year: row.get(3)?,
        mb_release_id: row.get(4)?,
    })
}
