//! The placement record of a head lineage: where the live head of `<persona>-<name>` was placed, in
//! `placement.json` of its lineage folder (`rotation::handoff::lineage_dir`). A start writes it whole, a stop stamps
//! `retiredAt` (and the sleep facts) into it, and the head-state source, `session list` and a wake read it. Its fields
//! are those of `packages/session-host/contracts/rotation-files.v1.json` (`{ role, gen, placement, runDir, persona,
//! startedAt, ... }`, session-host spec 8.4); this module keeps them as JSON so a field it does not name survives a
//! stamp, and writes the file the way the Node writer did (one JSON line, mode 0600, folder 0700, atomic replace).

use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

use serde_json::Value;

/// The file name of the record inside the lineage folder.
pub const PLACEMENT_FILE: &str = "placement.json";
const FILE_MODE: u32 = 0o600;
const DIR_MODE: u32 = 0o700;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{path}: {why}")]
pub struct PlacementError {
    pub path: String,
    pub why: String,
}

fn failed(path: &Path, why: impl std::fmt::Display) -> PlacementError {
    PlacementError {
        path: path.display().to_string(),
        why: why.to_string(),
    }
}

/// The record of `lineage`, or `None` when it has none: no file, a file that is not JSON, or a record that names no
/// placement key (a record no start finished writing). Any other read failure is an error.
pub fn read(lineage: &Path) -> Result<Option<Value>, PlacementError> {
    let path = lineage.join(PLACEMENT_FILE);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(serde_json::from_slice::<Value>(&bytes)
            .ok()
            .filter(|record| has_key(&record["placement"]["key"]))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(failed(&path, error)),
    }
}

fn has_key(key: &Value) -> bool {
    match key {
        Value::String(text) => !text.is_empty(),
        Value::Null | Value::Bool(false) => false,
        _ => true,
    }
}

/// Replaces the record of `lineage` with `record` atomically, creating the lineage folder (mode 0700) when it is
/// missing; the file is one JSON line, mode 0600.
pub fn write(lineage: &Path, record: &Value) -> Result<(), PlacementError> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(DIR_MODE)
        .create(lineage)
        .map_err(|error| failed(lineage, error))?;
    let mut bytes = serde_json::to_vec(record).map_err(|error| failed(lineage, error))?;
    bytes.push(b'\n');
    fgos_durable_file::replace_durably_with_mode(lineage, PLACEMENT_FILE, &bytes, FILE_MODE)
        .map(|_| ())
        .map_err(|error| failed(&lineage.join(PLACEMENT_FILE), error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_written_record_reads_back_whole_and_a_record_without_a_placement_key_is_none() {
        let dir = crate::rotation::TestDir::new("fgos-placement", "rw");
        let lineage = crate::rotation::handoff::lineage_dir(&dir, "lead", "x").unwrap();
        assert_eq!(read(&lineage).unwrap(), None, "no folder is no record");
        let record = json!({
            "role": "head:lead-x", "gen": 2, "placement": {"host": "terminal", "key": "k"},
            "runDir": "/r", "persona": "lead", "startedAt": "2026-12-15T00:00:00.000Z", "extra": true,
        });
        write(&lineage, &record).unwrap();
        assert_eq!(read(&lineage).unwrap(), Some(record));
        let file = lineage.join(PLACEMENT_FILE);
        assert!(std::fs::read_to_string(&file).unwrap().ends_with("}\n"));
        assert_eq!(
            std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(&lineage).unwrap().permissions().mode() & 0o777,
            0o700
        );
        for unfinished in [
            json!({"role": "head:lead-x"}),
            json!({"placement": {"key": ""}}),
        ] {
            write(&lineage, &unfinished).unwrap();
            assert_eq!(read(&lineage).unwrap(), None, "{unfinished}");
        }
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(read(&lineage).unwrap(), None);
    }
}
