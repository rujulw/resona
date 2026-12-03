use std::fmt;

use super::CatalogError;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(pub String);

        impl $name {
            /// A fresh ulid: sortable by creation time and unique without coordination.
            pub fn generate() -> Self {
                Self(ulid::Ulid::generate().to_string())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

id_type!(TrackId);
id_type!(ArtistId);
id_type!(AlbumId);

/// blake3 of a file's audio frames, tag blocks excluded (adr 0003).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudioHash(pub [u8; 32]);

impl AudioHash {
    pub(crate) fn from_blob(blob: &[u8]) -> Result<Self, CatalogError> {
        let bytes: [u8; 32] = blob
            .try_into()
            .map_err(|_| CatalogError::BadHash(blob.len()))?;
        Ok(Self(bytes))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: TrackId,
    pub audio_hash: Option<AudioHash>,
    pub mb_recording_id: Option<String>,
    pub title: String,
    pub title_clean: String,
    pub version_tag: Option<String>,
    pub duration_ms: u32,
    pub album_id: Option<AlbumId>,
    pub year: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFile {
    pub id: i64,
    pub track_id: TrackId,
    pub root_id: i64,
    pub rel_path: String,
    pub size: u64,
    pub mtime: i64,
    pub present: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artist {
    pub id: ArtistId,
    pub name: String,
    pub sort_name: String,
    pub mb_artist_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    pub id: AlbumId,
    pub title: String,
    pub album_artist_id: Option<ArtistId>,
    pub year: Option<i32>,
    pub mb_release_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CreditRole {
    Primary,
    Featured,
    Producer,
}

impl CreditRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Featured => "featured",
            Self::Producer => "producer",
        }
    }

    pub fn parse(value: &str) -> Result<Self, CatalogError> {
        match value {
            "primary" => Ok(Self::Primary),
            "featured" => Ok(Self::Featured),
            "producer" => Ok(Self::Producer),
            other => Err(CatalogError::UnknownRole(other.to_owned())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub artist_id: ArtistId,
    pub role: CreditRole,
    pub position: u32,
}
