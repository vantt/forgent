//! The one writer door for a running head-request ticket's sidecar progress file.
//!
//! A ticket runner (`fgos internal head-ticket`) sets [`HEAD_TICKET_PROGRESS_ENV`] to `<ticket dir>/<id>.progress`.
//! Host verbs running under that ticket merge their progress fields through [`record`], replacing
//! the sidecar atomically via `fgos_durable_file::replace_durably` without ever failing the caller.

use std::path::Path;

use serde_json::{Map, Value};

/// The variable a ticket runner gives the host verb for its sidecar progress file (`<ticket dir>/<id>.progress`),
/// replaced atomically by the running verb through `ticket_progress::record`.
pub const HEAD_TICKET_PROGRESS_ENV: &str = "FGOS_HEAD_TICKET_PROGRESS";

/// The progress keys accepted into the sidecar file; any other key is dropped.
const ALLOWED_KEYS: &[&str] = &["phase", "gate", "attempt", "unitRunId", "waitingOn"];

/// Merges `fields` into the ticket progress file named by [`HEAD_TICKET_PROGRESS_ENV`].
///
/// An absent or empty env var is a no-op. Existing accepted fields are kept unless overwritten;
/// `at` is updated to now on every write, and `since` is updated to now when `phase` changes (or
/// when no `since` is stored yet). Only [`ALLOWED_KEYS`] are accepted; every I/O or JSON error is
/// swallowed because progress is a side channel.
pub fn record(fields: &Map<String, Value>) {
    let Some(path) = std::env::var_os(HEAD_TICKET_PROGRESS_ENV).filter(|v| !v.is_empty()) else {
        return;
    };
    record_to(
        Path::new(&path),
        fields,
        &fgos_identity::text::iso_utc_now(),
    );
}

/// [`record`] into the file at `path`, for a child whose environment does not name the ticket's progress file.
pub fn record_at(path: &Path, fields: &Map<String, Value>) {
    record_to(path, fields, &fgos_identity::text::iso_utc_now());
}

fn record_to(path: &Path, fields: &Map<String, Value>, now: &str) {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut current =
        match fgos_durable_file::read_capped(path, fgos_durable_file::AGENT_FILE_READ_CAP) {
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(Value::Object(map)) => map,
                _ => Map::new(),
            },
            Err(_) => Map::new(),
        };

    let prev_phase = current.get("phase").cloned();
    for (key, value) in fields {
        if !ALLOWED_KEYS.contains(&key.as_str()) {
            continue;
        }
        if value.is_null() {
            current.remove(key);
        } else {
            current.insert(key.clone(), value.clone());
        }
    }

    let phase_changed = current.get("phase") != prev_phase.as_ref();
    current.insert("at".to_owned(), Value::String(now.to_owned()));
    if phase_changed || !current.contains_key("since") {
        current.insert("since".to_owned(), Value::String(now.to_owned()));
    }

    let Ok(bytes) = serde_json::to_vec(&Value::Object(current)) else {
        return;
    };
    let _ = fgos_durable_file::replace_durably(dir, name, &bytes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn scratch_dir(tag: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-ticket-progress-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read_json(path: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn merge_keeps_earlier_keys() {
        let dir = scratch_dir("merge");
        let file = dir.join("t1.progress");

        let mut first = Map::new();
        first.insert("unitRunId".into(), json!("ur-1"));
        first.insert("phase".into(), json!("candidate"));
        first.insert("attempt".into(), json!(1));
        record_to(&file, &first, "2026-12-13T00:00:00.000Z");

        let mut second = Map::new();
        second.insert("phase".into(), json!("candidate"));
        second.insert("gate".into(), json!("cargo test"));
        record_to(&file, &second, "2026-12-13T00:00:05.000Z");

        let stored = read_json(&file);
        assert_eq!(stored["unitRunId"], json!("ur-1"));
        assert_eq!(stored["phase"], json!("candidate"));
        assert_eq!(stored["attempt"], json!(1));
        assert_eq!(stored["gate"], json!("cargo test"));
        assert_eq!(stored["since"], json!("2026-12-13T00:00:00.000Z"));
        assert_eq!(stored["at"], json!("2026-12-13T00:00:05.000Z"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn phase_change_moves_since() {
        let dir = scratch_dir("phase");
        let file = dir.join("t2.progress");

        let mut first = Map::new();
        first.insert("phase".into(), json!("candidate"));
        record_to(&file, &first, "2026-12-13T00:00:00.000Z");

        let mut second = Map::new();
        second.insert("phase".into(), json!("gate"));
        second.insert("gate".into(), json!("run-tests"));
        record_to(&file, &second, "2026-12-13T00:00:10.000Z");

        let stored = read_json(&file);
        assert_eq!(stored["phase"], json!("gate"));
        assert_eq!(stored["gate"], json!("run-tests"));
        assert_eq!(stored["since"], json!("2026-12-13T00:00:10.000Z"));
        assert_eq!(stored["at"], json!("2026-12-13T00:00:10.000Z"));

        // Same phase with a new gate preserves `since` and updates `at`.
        let mut third = Map::new();
        third.insert("phase".into(), json!("gate"));
        third.insert("gate".into(), json!("cargo test"));
        record_to(&file, &third, "2026-12-13T00:00:20.000Z");

        let stored = read_json(&file);
        assert_eq!(stored["gate"], json!("cargo test"));
        assert_eq!(stored["since"], json!("2026-12-13T00:00:10.000Z"));
        assert_eq!(stored["at"], json!("2026-12-13T00:00:20.000Z"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unset_env_writes_nothing() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let prev = std::env::var_os(HEAD_TICKET_PROGRESS_ENV);
        std::env::remove_var(HEAD_TICKET_PROGRESS_ENV);

        let dir = scratch_dir("unset");
        let file = dir.join("t3.progress");
        let mut fields = Map::new();
        fields.insert("phase".into(), json!("candidate"));
        record(&fields);
        assert!(!file.exists());

        std::env::set_var(HEAD_TICKET_PROGRESS_ENV, "");
        record(&fields);
        assert!(!file.exists());

        if let Some(prev) = prev {
            std::env::set_var(HEAD_TICKET_PROGRESS_ENV, prev);
        } else {
            std::env::remove_var(HEAD_TICKET_PROGRESS_ENV);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_key_is_dropped() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let prev = std::env::var_os(HEAD_TICKET_PROGRESS_ENV);
        let dir = scratch_dir("unknown");
        let file = dir.join("t4.progress");
        std::env::set_var(HEAD_TICKET_PROGRESS_ENV, &file);

        let mut fields = Map::new();
        fields.insert("phase".into(), json!("slot-wait"));
        fields.insert("secret".into(), json!("drop-me"));
        fields.insert("ahead".into(), json!(99));
        record(&fields);

        let stored = read_json(&file);
        assert_eq!(stored["phase"], json!("slot-wait"));
        assert!(stored.get("secret").is_none());
        assert!(stored.get("ahead").is_none());
        assert!(stored.get("at").is_some());
        assert!(stored.get("since").is_some());

        if let Some(prev) = prev {
            std::env::set_var(HEAD_TICKET_PROGRESS_ENV, prev);
        } else {
            std::env::remove_var(HEAD_TICKET_PROGRESS_ENV);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_or_invalid_target_swallows_errors() {
        let dir = scratch_dir("errors");
        let file = dir.join("t5.progress");
        std::fs::write(&file, b"not json").unwrap();

        let mut fields = Map::new();
        fields.insert("phase".into(), json!("candidate"));
        record_to(&file, &fields, "2026-12-13T00:00:00.000Z");
        let stored = read_json(&file);
        assert_eq!(stored["phase"], json!("candidate"));

        // Unwritable directory (missing parent) never fails or panics.
        let missing = dir.join("missing").join("t5.progress");
        record_to(&missing, &fields, "2026-12-13T00:00:00.000Z");
        assert!(!missing.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
