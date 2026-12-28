//! Reading kept rows, and remembering which kept states turned out damaged.

use fgos_store_core::{
    error::{Error, ErrorCode},
    ledger::LedgerId,
    state::{Direction, FieldValue, Query, Row},
};
use rusqlite::{params_from_iter, types::Type, types::Value};
use std::{
    cell::RefCell,
    collections::BTreeSet,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

pub fn field_columns(value: &FieldValue) -> (i64, Value) {
    match value {
        FieldValue::Boolean(b) => (1, Value::Integer(i64::from(*b))),
        FieldValue::Integer(n) => (2, Value::Integer(*n)),
        FieldValue::Text(t) => (3, Value::Text(t.clone())),
    }
}

/// The statement for a query on declared fields. The first wanted field drives it, so only its matches are read;
/// a row without an ordering field sorts first ascending and last descending, as a NULL does.
pub fn select(ledger: &LedgerId, fold: &str, query: &Query) -> (String, Vec<Value>) {
    let mut values = Vec::new();
    let mut from = String::new();
    let bind = |values: &mut Vec<Value>, value: Value| {
        values.push(value);
        format!("?{}", values.len())
    };
    let ledger = bind(&mut values, Value::Text(ledger.as_str().to_owned()));
    let fold = bind(&mut values, Value::Text(fold.to_owned()));
    for (n, (name, value)) in query.wanted.iter().enumerate() {
        let name = bind(&mut values, Value::Text(name.clone()));
        let (kind, value) = field_columns(value);
        let value = bind(&mut values, value);
        let on = format!(
            "w{n}.ledger = {ledger} AND w{n}.fold = {fold} AND w{n}.name = {name} AND w{n}.kind = {kind} \
             AND w{n}.val = {value}"
        );
        if n == 0 {
            // CROSS JOIN keeps this order in SQLite's planner.
            from = format!(
                "state_fields w0 CROSS JOIN state_rows r ON r.ledger = {ledger} AND r.fold = {fold} \
                 AND r.key = w0.key AND {on}"
            );
        } else {
            from.push_str(&format!(
                " CROSS JOIN state_fields w{n} ON {on} AND w{n}.key = r.key"
            ));
        }
    }
    if from.is_empty() {
        from = "state_rows r".into();
    }
    let mut order = Vec::new();
    for (n, (name, direction)) in query.order.iter().enumerate() {
        let name = bind(&mut values, Value::Text(name.clone()));
        from.push_str(&format!(
            " LEFT JOIN state_fields o{n} ON o{n}.ledger = {ledger} AND o{n}.fold = {fold} \
             AND o{n}.key = r.key AND o{n}.name = {name}"
        ));
        let way = match direction {
            Direction::Ascending => "ASC",
            Direction::Descending => "DESC",
        };
        order.push(format!("o{n}.kind {way}, o{n}.val {way}"));
    }
    order.push("r.key".into());
    let limit = query
        .limit
        .map_or(-1, |limit| i64::try_from(limit).unwrap_or(-1));
    let limit = bind(&mut values, Value::Integer(limit));
    let sql = format!(
        "SELECT r.key, r.value, r.fields FROM {from} WHERE r.ledger = {ledger} AND r.fold = {fold} \
         ORDER BY {} LIMIT {limit}",
        order.join(", ")
    );
    (sql, values)
}

pub fn rows(
    db: &rusqlite::Connection,
    sql: &str,
    values: Vec<Value>,
) -> rusqlite::Result<Vec<Row>> {
    let decoded = |column: usize, e: serde_json::Error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(e))
    };
    let mut statement = db.prepare_cached(sql)?;
    let rows = statement.query_map(params_from_iter(values), |row| {
        let value: String = row.get(1)?;
        let fields: String = row.get(2)?;
        Ok(Row {
            key: row.get(0)?,
            value: serde_json::from_str(&value).map_err(|e| decoded(1, e))?,
            fields: serde_json::from_str(&fields).map_err(|e| decoded(2, e))?,
        })
    })?;
    rows.collect()
}

/// The kept states found damaged while reading. A read may not write the database, so each is noted in a file
/// beside it: the next program to open the store rebuilds the state too. Where no file can be made the note lasts
/// as long as this adapter.
pub struct Damaged {
    database: PathBuf,
    seen: RefCell<BTreeSet<(String, String)>>,
}

impl Damaged {
    pub fn new(database: &Path) -> Self {
        Self {
            database: database.to_owned(),
            seen: RefCell::default(),
        }
    }

    fn file(&self, ledger: &str, fold: &str) -> PathBuf {
        let mut name = OsString::from(self.database.as_os_str());
        // Neither a ledger id nor a fold name holds a `.` or a path separator.
        name.push(format!(".damaged.{}.{fold}", ledger.replace(':', ".")));
        name.into()
    }

    pub fn holds(&self, ledger: &str, fold: &str) -> bool {
        self.seen
            .borrow()
            .contains(&(ledger.to_owned(), fold.to_owned()))
            || self.file(ledger, fold).exists()
    }

    /// Notes the damage and says it.
    pub fn found(&self, ledger: &LedgerId, fold: &str, detail: impl std::fmt::Display) -> Error {
        self.seen
            .borrow_mut()
            .insert((ledger.as_str().to_owned(), fold.to_owned()));
        let _ = fs::File::create(self.file(ledger.as_str(), fold));
        Error::new(
            ErrorCode::StoreIntegrity,
            format!(
                "the kept state {fold} of {ledger} is damaged ({detail}); it is rebuilt from the events on the next call"
            ),
        )
    }

    pub fn rebuilt(&self, ledger: &str, fold: &str) {
        self.seen
            .borrow_mut()
            .remove(&(ledger.to_owned(), fold.to_owned()));
        let _ = fs::remove_file(self.file(ledger, fold));
    }
}
