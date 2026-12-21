//! The job table: rows a project extends, resolved against configuration into `Job`s.
//!
//! A row is `{name, argv, intervalSec | intervalKey, switchKey?, leavesProcessesRunning?}`
//! (`packages/scheduler/contracts/job-table.v1.json`). Built-in rows come from `core/config-standard/scheduler.yaml`,
//! a project adds its own under `scheduler.jobs`; a name that clashes with a built-in row is refused by name.

use crate::ports::Job;
use serde_json::Value;

/// Where a row's interval comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Interval {
    Seconds(u64),
    Key(String),
}

/// One row of the table, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub argv: Vec<String>,
    pub interval: Interval,
    pub switch_key: Option<String>,
    pub leaves_processes_running: bool,
}

/// Reads configuration values by dotted key.
pub trait Settings {
    fn flag(&self, key: &str) -> Option<bool>;
    fn seconds(&self, key: &str) -> Option<u64>;
}

/// Parses a JSON array of rows; the refusal names the row and the field.
pub fn parse_rows(value: &Value) -> Result<Vec<Row>, String> {
    let rows = value.as_array().ok_or("a job table is an array of rows")?;
    rows.iter()
        .enumerate()
        .map(|(at, row)| parse_row(at, row))
        .collect()
}

fn parse_row(at: usize, row: &Value) -> Result<Row, String> {
    let name = row
        .get("name")
        .and_then(Value::as_str)
        .filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| format!("job row {at}: name is missing"))?;
    let argv: Option<Vec<String>> = row
        .get("argv")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().map(str::to_string))
                .collect::<Option<_>>()
        })
        .unwrap_or(None);
    let argv = argv
        .filter(|a| !a.is_empty())
        .ok_or_else(|| format!("job '{name}': argv must be a non-empty list of strings"))?;
    let seconds = row
        .get("intervalSec")
        .and_then(Value::as_u64)
        .filter(|s| *s > 0);
    let key = row.get("intervalKey").and_then(Value::as_str);
    let interval = match (seconds, key) {
        (Some(s), None) => Interval::Seconds(s),
        (None, Some(k)) => Interval::Key(k.to_string()),
        _ => {
            return Err(format!(
                "job '{name}': exactly one of intervalSec (positive) or intervalKey"
            ))
        }
    };
    let switch_key = row
        .get("switchKey")
        .and_then(Value::as_str)
        .map(str::to_string);
    let leaves = row
        .get("leavesProcessesRunning")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(Row {
        name: name.to_string(),
        argv,
        interval,
        switch_key,
        leaves_processes_running: leaves,
    })
}

/// Built-in rows first, then the project's; a duplicate name (within or across) is refused by name.
pub fn merge(builtin: Vec<Row>, project: Vec<Row>) -> Result<Vec<Row>, String> {
    let mut all = builtin;
    for row in project {
        if all.iter().any(|r| r.name == row.name) {
            return Err(format!("job '{}' is already in the table", row.name));
        }
        all.push(row);
    }
    Ok(all)
}

/// Reads the row's switch and interval keys. A row with no switch is always on; a switch key that is unset
/// counts as off; an interval key that is unset is refused, and one that reads 0 turns the job off (the
/// convention of `dispatch.probeAccount.intervalSec`).
pub fn resolve(row: &Row, settings: &dyn Settings) -> Result<Job, String> {
    let interval_sec = match &row.interval {
        Interval::Seconds(s) => *s,
        Interval::Key(k) => settings
            .seconds(k)
            .ok_or_else(|| format!("job '{}': interval key {k} is not set", row.name))?,
    };
    let enabled = interval_sec > 0
        && row
            .switch_key
            .as_deref()
            .map_or(true, |k| settings.flag(k).unwrap_or(false));
    Ok(Job {
        name: row.name.clone(),
        argv: row.argv.clone(),
        enabled,
        interval_sec,
        leaves_processes_running: row.leaves_processes_running,
    })
}
