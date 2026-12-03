use rusqlite::{params, Connection, OptionalExtension, Row};

use super::{AlbumId, ArtistId, AudioHash, Credit, CreditRole, Result, Track, TrackFile, TrackId};

pub struct NewTrack {
    pub audio_hash: Option<AudioHash>,
    pub mb_recording_id: Option<String>,
    pub title: String,
    pub title_clean: String,
    pub version_tag: Option<String>,
    pub duration_ms: u32,
    pub album_id: Option<AlbumId>,
    pub year: Option<i32>,
}

pub struct NewFile {
    pub root_id: i64,
    pub rel_path: String,
    pub size: u64,
    pub mtime: i64,
}

const TRACK_COLUMNS: &str = "id, audio_hash, mb_recording_id, title, title_clean, version_tag, \
                             duration_ms, album_id, year";
const FILE_COLUMNS: &str = "id, track_id, root_id, rel_path, size, mtime, present";

/// Tracks plus the files and credits that belong to them.
pub struct TrackRepository<'c> {
    conn: &'c Connection,
}

impl<'c> TrackRepository<'c> {
    pub fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    pub fn insert(&self, new: NewTrack) -> Result<Track> {
        let track = Track {
            id: TrackId::generate(),
            audio_hash: new.audio_hash,
            mb_recording_id: new.mb_recording_id,
            title: new.title,
            title_clean: new.title_clean,
            version_tag: new.version_tag,
            duration_ms: new.duration_ms,
            album_id: new.album_id,
            year: new.year,
        };
        self.conn.execute(
            &format!(
                "INSERT INTO tracks ({TRACK_COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
            ),
            params![
                track.id.as_str(),
                track.audio_hash.as_ref().map(|h| h.0.as_slice()),
                track.mb_recording_id,
                track.title,
                track.title_clean,
                track.version_tag,
                track.duration_ms,
                track.album_id.as_ref().map(AlbumId::as_str),
                track.year,
            ],
        )?;
        Ok(track)
    }

    pub fn get(&self, id: &TrackId) -> Result<Option<Track>> {
        self.find_one("id = ?1", id.as_str())
    }

    pub fn find_by_audio_hash(&self, hash: &AudioHash) -> Result<Option<Track>> {
        self.find_one("audio_hash = ?1", hash.0.as_slice())
    }

    pub fn find_by_recording_id(&self, mbid: &str) -> Result<Option<Track>> {
        self.find_one("mb_recording_id = ?1", mbid)
    }

    pub fn add_file(&self, track_id: &TrackId, file: NewFile) -> Result<TrackFile> {
        let size = i64::try_from(file.size).unwrap_or(i64::MAX);
        self.conn.execute(
            "INSERT INTO track_files (track_id, root_id, rel_path, size, mtime) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![track_id.as_str(), file.root_id, file.rel_path, size, file.mtime],
        )?;
        Ok(TrackFile {
            id: self.conn.last_insert_rowid(),
            track_id: track_id.clone(),
            root_id: file.root_id,
            rel_path: file.rel_path,
            size: file.size,
            mtime: file.mtime,
            present: true,
        })
    }

    pub fn files(&self, track_id: &TrackId) -> Result<Vec<TrackFile>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {FILE_COLUMNS} FROM track_files WHERE track_id = ?1 ORDER BY id"
        ))?;
        let rows = stmt.query_map([track_id.as_str()], file_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// A rename or move: only the location changes, so plays and playlist entries stay attached.
    pub fn move_file(&self, file_id: i64, root_id: i64, rel_path: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE track_files SET root_id = ?1, rel_path = ?2, present = 1 WHERE id = ?3",
            params![root_id, rel_path, file_id],
        )?;
        Ok(())
    }

    pub fn mark_missing(&self, file_id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE track_files SET present = 0 WHERE id = ?1",
            [file_id],
        )?;
        Ok(())
    }

    /// Replaces every credit on a track in one transaction.
    pub fn set_credits(&self, track_id: &TrackId, credits: &[Credit]) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM track_credits WHERE track_id = ?1",
            [track_id.as_str()],
        )?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO track_credits (track_id, artist_id, role, position) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for credit in credits {
                insert.execute(params![
                    track_id.as_str(),
                    credit.artist_id.as_str(),
                    credit.role.as_str(),
                    credit.position,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn credits(&self, track_id: &TrackId) -> Result<Vec<Credit>> {
        let mut stmt = self.conn.prepare(
            "SELECT artist_id, role, position FROM track_credits WHERE track_id = ?1 \
             ORDER BY CASE role WHEN 'primary' THEN 0 WHEN 'featured' THEN 1 ELSE 2 END, position",
        )?;
        let rows = stmt.query_map([track_id.as_str()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, u32>(2)?,
            ))
        })?;
        let mut credits = Vec::new();
        for row in rows {
            let (artist_id, role, position) = row?;
            credits.push(Credit {
                artist_id: ArtistId(artist_id),
                role: CreditRole::parse(&role)?,
                position,
            });
        }
        Ok(credits)
    }

    fn find_one(&self, filter: &str, value: impl rusqlite::ToSql) -> Result<Option<Track>> {
        let raw = self
            .conn
            .query_row(
                &format!("SELECT {TRACK_COLUMNS} FROM tracks WHERE {filter}"),
                [value],
                RawTrack::from_row,
            )
            .optional()?;
        raw.map(RawTrack::into_track).transpose()
    }
}

/// A track row before its hash blob is validated.
pub(super) struct RawTrack {
    track: Track,
    hash: Option<Vec<u8>>,
}

impl RawTrack {
    pub(super) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            hash: row.get(1)?,
            track: Track {
                id: TrackId(row.get(0)?),
                audio_hash: None,
                mb_recording_id: row.get(2)?,
                title: row.get(3)?,
                title_clean: row.get(4)?,
                version_tag: row.get(5)?,
                duration_ms: row.get(6)?,
                album_id: row.get::<_, Option<String>>(7)?.map(AlbumId),
                year: row.get(8)?,
            },
        })
    }

    pub(super) fn into_track(self) -> Result<Track> {
        let audio_hash = self.hash.as_deref().map(AudioHash::from_blob).transpose()?;
        Ok(Track {
            audio_hash,
            ..self.track
        })
    }
}

pub(super) const TRACK_SELECT: &str = TRACK_COLUMNS;

fn file_from_row(row: &Row<'_>) -> rusqlite::Result<TrackFile> {
    Ok(TrackFile {
        id: row.get(0)?,
        track_id: TrackId(row.get(1)?),
        root_id: row.get(2)?,
        rel_path: row.get(3)?,
        size: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
        mtime: row.get(5)?,
        present: row.get(6)?,
    })
}
