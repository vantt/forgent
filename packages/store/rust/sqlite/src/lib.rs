//! The local-storage port of the store over SQLite.

/// The version of the SQLite library this adapter links.
pub fn sqlite_version() -> &'static str {
    rusqlite::version()
}
