//! The read side: every stored record whose `ts` falls in the window.

use crate::contract::{RecordSource, SourceError, Window};
use crate::record::types::Record;
use crate::shard::{scan_store, UnsafeShard};
use crate::time::ParsedWindow;
use fgos_host_runtime::civil_time::parse_rfc3339_millis;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// The shard store name under `.fgos/observe/`.
pub const RECORDS_STORE: &str = "records";
const SOURCE_ID: &str = "fgos.observe.records";

/// Reads `.fgos/observe/records`. A line that is not a record is skipped, as the shard door skips a bad line; an
/// unsafe shard is skipped too, so one planted entry cannot hide the rest.
pub struct RecordStoreSource;

/// One whole read of the record store, made on first use and then shared. A caller that runs several queries in one
/// pass (a watcher tick) holds one of these, so the store is read once and held once, not once per query.
#[derive(Default)]
pub struct HeldStore(OnceLock<Result<Arc<Vec<Record>>, String>>);

impl HeldStore {
    pub fn read(&self, root: &Path) -> Result<Arc<Vec<Record>>, String> {
        self.0
            .get_or_init(|| {
                RecordStoreSource
                    .records(root, &Window::default())
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            })
            .clone()
    }
}

impl RecordStoreSource {
    /// The stored records inside the window that `keep` wants. Each line is read straight into a [`Record`] and
    /// dropped at once when not wanted, so the memory held is the answer's, not the store's.
    pub fn matching(
        &self,
        root: &Path,
        w: &Window,
        keep: impl Fn(&Record) -> bool,
    ) -> Result<Vec<Record>, SourceError> {
        let window = ParsedWindow::parse(w).map_err(|message| SourceError::ReadFailed {
            source_id: SOURCE_ID,
            message,
        })?;
        let mut records = Vec::new();
        scan_store(root, RECORDS_STORE, UnsafeShard::Report, |_, _, bytes| {
            if let Ok(record) = serde_json::from_slice::<Record>(bytes) {
                if keep(&record)
                    && parse_rfc3339_millis(&record.ts).is_some_and(|ms| window.contains(ms))
                {
                    records.push(record);
                }
            }
            Ok(())
        })
        .map_err(|e| SourceError::Io(SOURCE_ID, e))?;
        Ok(records)
    }
}

impl RecordSource for RecordStoreSource {
    fn source_id(&self) -> &'static str {
        SOURCE_ID
    }

    /// Any registered kind may be stored; the registry checks it on write.
    fn kinds(&self) -> &[&str] {
        &[]
    }

    fn records(&self, root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        self.matching(root, w, |_| true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_store_is_read_once_however_many_queries_ask() {
        let root = std::env::temp_dir().join(format!("fgos-held-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(".fgos/observe").join(RECORDS_STORE);
        std::fs::create_dir_all(&dir).unwrap();
        let line = |id: &str| {
            format!(
                "{{\"v\":2,\"id\":\"{id}\",\"kind\":\"k\",\"ts\":\"2026-01-01T00:00:00Z\",\
                 \"subject\":{{\"kind\":\"run\",\"id\":\"r\"}},\"basis\":\"observed\",\
                 \"origin\":{{\"source\":\"t\"}}}}\n"
            )
        };
        std::fs::write(dir.join("a.jsonl"), line("one")).unwrap();
        let held = HeldStore::default();
        let first = held.read(&root).unwrap();
        std::fs::write(dir.join("b.jsonl"), line("two")).unwrap();
        assert!(Arc::ptr_eq(&first, &held.read(&root).unwrap()));
        assert_eq!(first.len(), 1);
        assert_eq!(HeldStore::default().read(&root).unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }
}
