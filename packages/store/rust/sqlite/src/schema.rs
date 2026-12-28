//! The tables. Events and the store's own records are the data; the three kept-state tables are derived from the
//! events and may be dropped and created again at any time.

use rusqlite::Connection;

pub const VERSION: &str = "1";

macro_rules! event_columns {
    () => {
        "stream TEXT NOT NULL, origin TEXT NOT NULL, seq INTEGER NOT NULL, type TEXT NOT NULL, scope TEXT NOT NULL, \
         v INTEGER NOT NULL, schema_version INTEGER NOT NULL, ts TEXT NOT NULL, src TEXT NOT NULL, \
         seen TEXT NOT NULL, h TEXT NOT NULL, payload BLOB NOT NULL"
    };
}

/// Every table that holds something the events cannot give back. A database that lacks one is damaged.
pub const DATA_TABLES: [&str; 7] = [
    "meta",
    "events",
    "set_aside",
    "writers",
    "floors",
    "policies",
    "notes",
];

pub const DATA: &str = concat!(
    "CREATE TABLE meta (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;",
    "CREATE TABLE events (",
    event_columns!(),
    ", UNIQUE (stream, origin, seq));",
    "CREATE TABLE set_aside (",
    event_columns!(),
    ", UNIQUE (h));",
    // The highest number held without a gap, kept so that asking it does not read the events.
    "CREATE TABLE writers (stream TEXT NOT NULL, origin TEXT NOT NULL, held INTEGER NOT NULL, \
     PRIMARY KEY (stream, origin)) WITHOUT ROWID;",
    "CREATE TABLE floors (ledger TEXT PRIMARY KEY, record TEXT NOT NULL) WITHOUT ROWID;",
    "CREATE TABLE policies (ledger TEXT PRIMARY KEY, policy TEXT NOT NULL) WITHOUT ROWID;",
    "CREATE TABLE notes (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;",
);

/// The term that picks the store's own statements; the partial index below is used only for this exact text.
macro_rules! statement_types {
    () => {
        "type IN ('store.writer-closed', 'store.writer-lost')"
    };
}

/// Indexes that hold nothing of their own. They are added to a database made without them, and a program that does
/// not know them reads and writes the database as before; so they change no [`VERSION`].
pub const INDEXES: &str = concat!(
    "CREATE INDEX IF NOT EXISTS events_statements ON events (stream, type) WHERE ",
    statement_types!(),
    ";",
    "CREATE INDEX IF NOT EXISTS events_by_time ON events (stream, ts, origin, seq);",
);

pub const STATE_TABLES: [&str; 3] = ["folds", "state_rows", "state_fields"];

/// One row per declared field of a kept row, so that a query on fields searches an index. `kind` keeps the three
/// kinds of value apart and in their order: boolean, integer, text.
pub const STATE: &str = "
CREATE TABLE IF NOT EXISTS folds (ledger TEXT NOT NULL, fold TEXT NOT NULL, rule_version INTEGER NOT NULL,
  covers TEXT NOT NULL, PRIMARY KEY (ledger, fold)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS state_rows (ledger TEXT NOT NULL, fold TEXT NOT NULL, key TEXT NOT NULL,
  value TEXT NOT NULL, fields TEXT NOT NULL, PRIMARY KEY (ledger, fold, key)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS state_fields (ledger TEXT NOT NULL, fold TEXT NOT NULL, name TEXT NOT NULL,
  kind INTEGER NOT NULL, val NOT NULL, key TEXT NOT NULL,
  PRIMARY KEY (ledger, fold, name, kind, val, key)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS state_fields_by_key ON state_fields (ledger, fold, key, name);
";

/// Drops the kept-state tables and makes them again, empty. A table whose pages are damaged cannot be dropped, so
/// then it is taken out of the schema and the file is written anew without its pages.
pub fn remake_state(db: &Connection) -> rusqlite::Result<()> {
    let drops: String = STATE_TABLES
        .map(|table| format!("DROP TABLE IF EXISTS {table};"))
        .concat();
    let remade = db.execute_batch(&format!("BEGIN IMMEDIATE; {drops}{STATE} COMMIT;"));
    if remade.is_ok() {
        return remade;
    }
    let _ = db.execute_batch("ROLLBACK");
    let names = STATE_TABLES.map(|table| format!("'{table}'")).join(", ");
    db.execute_batch(&format!(
        "PRAGMA writable_schema=ON; DELETE FROM sqlite_master WHERE tbl_name IN ({names}); \
         PRAGMA writable_schema=RESET; VACUUM;"
    ))?;
    db.execute_batch(&format!("BEGIN IMMEDIATE; {STATE} COMMIT;"))
}
