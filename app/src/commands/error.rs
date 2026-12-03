use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::catalog::CatalogError;
use crate::db::MigrateError;

/// The error every command returns. It crosses the ipc boundary as `{ kind, message }`.
#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("{0} not found")]
    NotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("database error: {0}")]
    Database(String),
}

impl IpcError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotFound(_) => "not_found",
            Self::InvalidInput(_) => "invalid_input",
            Self::Database(_) => "database",
        }
    }
}

impl Serialize for IpcError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("IpcError", 2)?;
        state.serialize_field("kind", self.kind())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

impl From<CatalogError> for IpcError {
    fn from(err: CatalogError) -> Self {
        Self::Database(err.to_string())
    }
}

impl From<MigrateError> for IpcError {
    fn from(err: MigrateError) -> Self {
        Self::Database(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_kind_and_message() {
        let json = serde_json::to_value(IpcError::NotFound("album".into())).expect("serialize");
        assert_eq!(
            json,
            serde_json::json!({ "kind": "not_found", "message": "album not found" })
        );
    }
}
