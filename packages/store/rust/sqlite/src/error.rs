//! SQLite's failures in the store's words.

use fgos_store_core::error::{Error, ErrorCode};
use std::path::Path;

/// What an error about one database has to say.
pub struct Failure<'a> {
    path: &'a Path,
    refill: &'a [String],
}

/// Whether SQLite says the file itself cannot be trusted.
pub fn is_damage(error: &rusqlite::Error) -> bool {
    use rusqlite::Error as E;
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    ) || matches!(
        error,
        E::FromSqlConversionFailure(..)
            | E::InvalidColumnType(..)
            | E::IntegralValueOutOfRange(..)
            | E::Utf8Error(..)
    )
}

impl<'a> Failure<'a> {
    pub fn new(path: &'a Path, refill: &'a [String]) -> Self {
        Self { path, refill }
    }

    /// The data is damaged. It is never read as empty: the error says where it can be filled from again.
    pub fn damaged(&self, detail: impl std::fmt::Display) -> Error {
        let from = if self.refill.is_empty() {
            "no durable place or machine is recorded to refill it from".to_owned()
        } else {
            format!("refill it from: {}", self.refill.join(", "))
        };
        Error::new(
            ErrorCode::StoreIntegrity,
            format!(
                "the store database {} is damaged ({detail}); {from}",
                self.path.display()
            ),
        )
    }

    pub fn sql(&self, error: rusqlite::Error) -> Error {
        if is_damage(&error) {
            return self.damaged(error);
        }
        let code = match error.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked) => {
                ErrorCode::StoreLockTimeout
            }
            _ => ErrorCode::StoreIo,
        };
        Error::new(code, format!("{}: {error}", self.path.display()))
    }
}
