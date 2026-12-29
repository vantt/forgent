//! Opening the file: creating it, checking that it is whole, and reading it where nothing can be written.

use crate::{error::Failure, schema, SqliteStorage};
use fgos_store_core::{
    error::{Error, ErrorCode},
    ports::lock::Lock,
};
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// A wait on SQLite itself, for what the queue does not cover: the recovery of a log and the close of a last reader.
const BUSY_WAIT: Duration = Duration::from_secs(5);
/// The log is cut back to this size after a checkpoint.
const LOG_LIMIT: i64 = 4 * 1024 * 1024;

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    name.into()
}

fn length(path: &Path) -> Option<u64> {
    fs::metadata(path).ok().map(|m| m.len())
}

fn io_error(path: &Path, error: std::io::Error) -> Error {
    Error::new(ErrorCode::StoreIo, format!("{}: {error}", path.display()))
}

/// Every commit is on disk before it returns, and the log stays beside the file after the last close, so that a
/// reader on a read-only mount finds it.
fn configure_writer(db: &Connection) -> rusqlite::Result<()> {
    db.busy_timeout(BUSY_WAIT)?;
    let mode: String = db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
    if mode != "wal" {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "journal mode is {mode}, not wal"
        )));
    }
    db.execute_batch("PRAGMA synchronous=FULL; PRAGMA fullfsync=ON;")?;
    db.query_row(
        &format!("PRAGMA journal_size_limit={LOG_LIMIT}"),
        [],
        |_| Ok(()),
    )?;
    let mut on: std::ffi::c_int = 1;
    // SAFETY: the handle is that of an open connection, the name is a C string, and the opcode takes a pointer to
    // an int that lives through the call.
    let code = unsafe {
        rusqlite::ffi::sqlite3_file_control(
            db.handle(),
            c"main".as_ptr(),
            rusqlite::ffi::SQLITE_FCNTL_PERSIST_WAL,
            std::ptr::from_mut(&mut on).cast(),
        )
    };
    if code != rusqlite::ffi::SQLITE_OK {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(code),
            Some("the log cannot be kept after a close".into()),
        ));
    }
    Ok(())
}

/// Builds the database under another name and moves it into place, so that a file at the store's path is never
/// one that was only half made.
fn create(path: &Path) -> Result<(), Error> {
    let fresh = beside(path, ".new");
    for stale in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(beside(&fresh, stale));
    }
    // What is left of a log or its index without its database would be applied to the new one.
    for stale in ["-wal", "-shm"] {
        let _ = fs::remove_file(beside(path, stale));
    }
    let build = || -> rusqlite::Result<()> {
        let db = Connection::open(&fresh)?;
        let _: String = db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
        db.execute_batch("PRAGMA synchronous=FULL")?;
        db.execute_batch(&format!(
            "BEGIN; {}{}{} INSERT INTO meta VALUES ('schema', '{}'); COMMIT;",
            schema::DATA,
            schema::INDEXES,
            schema::STATE,
            schema::VERSION
        ))?;
        db.close().map_err(|(_, error)| error)
    };
    build().map_err(|e| Error::new(ErrorCode::StoreIo, format!("{}: {e}", fresh.display())))?;
    // The close above synced the database; what is left to make durable is its name.
    fs::rename(&fresh, path).map_err(|e| io_error(path, e))?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fgos_durable_file::sync_directory(dir).map_err(|e| io_error(dir, e))?;
    }
    Ok(())
}

/// The path as a `file:` URI, with `immutable=1`.
fn immutable_uri(path: &Path) -> Result<String, Error> {
    let absolute = std::path::absolute(path).map_err(|e| io_error(path, e))?;
    #[cfg(unix)]
    let text = std::os::unix::ffi::OsStrExt::as_bytes(absolute.as_os_str()).to_vec();
    #[cfg(not(unix))]
    let text = {
        let text = absolute.to_string_lossy().replace('\\', "/");
        format!("/{}", text.trim_start_matches('/')).into_bytes()
    };
    let mut uri = String::from("file:");
    for byte in text {
        if byte.is_ascii_alphanumeric() || b"/._-~:".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri.push_str("?immutable=1");
    Ok(uri)
}

impl SqliteStorage {
    /// Opens the database for writing, creating it when there is none. `lock` is the store's short lock: nothing
    /// here may run beside a writer. `refill` names the durable places and machines that hold the events, for the
    /// error a damaged database gives.
    pub fn open(path: &Path, lock: &dyn Lock, refill: Vec<String>) -> Result<Self, Error> {
        let _guard = lock.acquire()?;
        let failure = Failure::new(path, &refill);
        let created = match fs::metadata(path) {
            Ok(_) => false,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if length(&beside(path, "-wal")).is_some_and(|bytes| bytes > 0) {
                    return Err(failure.damaged("the database is gone but its log is not"));
                }
                create(path)?;
                true
            }
            Err(e) => return Err(io_error(path, e)),
        };
        let db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| failure.sql(e))?;
        // Looked at first: setting the journal mode would write a header into an empty file.
        db.busy_timeout(BUSY_WAIT).map_err(|e| failure.sql(e))?;
        check(&db, &failure)?;
        configure_writer(&db).map_err(|e| failure.sql(e))?;
        db.execute_batch(schema::INDEXES)
            .map_err(|e| failure.sql(e))?;
        if missing(&db, &schema::STATE_TABLES)
            .map_err(|e| failure.sql(e))?
            .is_some()
        {
            schema::remake_state(&db).map_err(|e| failure.sql(e))?;
        }
        Ok(Self::new(db, path, refill, created))
    }

    /// Opens what is there without writing, also where nothing can be written. `None` when the store was never
    /// written. It takes no lock and creates no database.
    pub fn open_read_only(path: &Path, refill: Vec<String>) -> Result<Option<Self>, Error> {
        match fs::metadata(path) {
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io_error(path, e)),
        }
        let failure = Failure::new(path, &refill);
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let probe = |db: Connection| -> rusqlite::Result<Connection> {
            db.busy_timeout(BUSY_WAIT)?;
            db.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))?;
            Ok(db)
        };
        let db = match Connection::open_with_flags(path, flags).and_then(probe) {
            Ok(db) => db,
            // Without its log and index a database in this mode opens only as one that cannot change. With them
            // that would silently miss what is only in the log.
            Err(e)
                if matches!(
                    e.sqlite_error_code(),
                    Some(rusqlite::ErrorCode::CannotOpen | rusqlite::ErrorCode::ReadOnly)
                ) && length(&beside(path, "-wal")).is_none()
                    && length(&beside(path, "-shm")).is_none() =>
            {
                Connection::open_with_flags(
                    immutable_uri(path)?,
                    flags | OpenFlags::SQLITE_OPEN_URI,
                )
                .and_then(probe)
                .map_err(|e| failure.sql(e))?
            }
            Err(e) => return Err(failure.sql(e)),
        };
        check(&db, &failure)?;
        Ok(Some(Self::new(db, path, refill, false)))
    }
}

/// The first of `tables` the database lacks.
fn missing(db: &Connection, tables: &[&'static str]) -> rusqlite::Result<Option<&'static str>> {
    for table in tables {
        let found = db
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |_| Ok(()),
            )
            .optional()?;
        if found.is_none() {
            return Ok(Some(table));
        }
    }
    Ok(None)
}

/// A file at the store's path that is not a whole store is damage, never an empty store.
fn check(db: &Connection, failure: &Failure) -> Result<(), Error> {
    // The version first: what a newer program made may lack tables of this one, and is not damage.
    let version: Option<String> = if missing(db, &["meta"])
        .map_err(|e| failure.sql(e))?
        .is_none()
    {
        db.query_row("SELECT value FROM meta WHERE name = 'schema'", [], |r| {
            r.get(0)
        })
        .optional()
        .map_err(|e| failure.sql(e))?
    } else {
        None
    };
    if let Some(version) = version.as_deref().filter(|v| *v != schema::VERSION) {
        return Err(Error::new(
            ErrorCode::StoreSchemaUnknown,
            format!("schema version {version} is not one this program knows"),
        ));
    }
    if let Some(table) = missing(db, &schema::DATA_TABLES).map_err(|e| failure.sql(e))? {
        return Err(failure.damaged(format!("the table {table} is missing")));
    }
    match version {
        Some(_) => Ok(()),
        None => Err(failure.damaged("the schema version is missing")),
    }
}
