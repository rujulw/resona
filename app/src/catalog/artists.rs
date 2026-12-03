use rusqlite::{params, Connection, OptionalExtension, Row};

use super::{Artist, ArtistId, CreditRole, Result, TrackId};

pub struct ArtistRepository<'c> {
    conn: &'c Connection,
}

impl<'c> ArtistRepository<'c> {
    pub fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    pub fn insert(&self, name: &str, sort_name: &str) -> Result<Artist> {
        let artist = Artist {
            id: ArtistId::generate(),
            name: name.to_owned(),
            sort_name: sort_name.to_owned(),
            mb_artist_id: None,
        };
        self.conn.execute(
            "INSERT INTO artists (id, name, sort_name) VALUES (?1, ?2, ?3)",
            params![artist.id.as_str(), artist.name, artist.sort_name],
        )?;
        Ok(artist)
    }

    pub fn get(&self, id: &ArtistId) -> Result<Option<Artist>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, sort_name, mb_artist_id FROM artists WHERE id = ?1",
                [id.as_str()],
                artist_from_row,
            )
            .optional()?)
    }

    /// Exact name match, ignoring ascii case. Accent-insensitive lookup belongs to search.
    pub fn find_by_name(&self, name: &str) -> Result<Option<Artist>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, sort_name, mb_artist_id FROM artists WHERE name = ?1 COLLATE NOCASE LIMIT 1",
                [name],
                artist_from_row,
            )
            .optional()?)
    }

    /// Tracks that credit this artist in the given role, e.g. featured appearances.
    pub fn credited_tracks(&self, id: &ArtistId, role: CreditRole) -> Result<Vec<TrackId>> {
        let mut stmt = self.conn.prepare(
            "SELECT track_id FROM track_credits WHERE artist_id = ?1 AND role = ?2 ORDER BY track_id",
        )?;
        let rows = stmt.query_map(params![id.as_str(), role.as_str()], |row| {
            Ok(TrackId(row.get(0)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn artist_from_row(row: &Row<'_>) -> rusqlite::Result<Artist> {
    Ok(Artist {
        id: ArtistId(row.get(0)?),
        name: row.get(1)?,
        sort_name: row.get(2)?,
        mb_artist_id: row.get(3)?,
    })
}
