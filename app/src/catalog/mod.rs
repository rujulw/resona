//! Artists, albums, tracks, their files, and credits. See docs/architecture/catalog-classes.md.

mod albums;
mod artists;
mod tracks;
mod types;

pub use albums::{AlbumRepository, NewAlbum};
pub use artists::ArtistRepository;
pub use tracks::{NewFile, NewTrack, TrackRepository};
pub use types::*;

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("unknown credit role {0:?}")]
    UnknownRole(String),
    #[error("stored audio hash has {0} bytes, expected 32")]
    BadHash(usize),
}

pub type Result<T> = std::result::Result<T, CatalogError>;
