//! Which CLI versions a typed line has been submitted at on this machine, so a later line to the same
//! version is not read back first. A lost or unwritable record only costs one more read-back; it never
//! fails a typing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Versions kept per CLI, most recently used first.
const KEPT: usize = 5;
const FILE: &str = "typed-wake-versions.json";
/// Far above five short versions for each CLI.
const MAX_BYTES: u64 = 16 * 1024;

pub trait VersionRecord {
    fn knows(&self, cli: &str, version: &str) -> bool;
    fn remember(&self, cli: &str, version: &str);
}

/// The record as one file under the machine's state root.
pub struct FileVersionRecord {
    dir: PathBuf,
}

impl FileVersionRecord {
    pub fn at(state_root: &Path) -> Self {
        Self {
            dir: state_root.to_path_buf(),
        }
    }

    fn read(&self) -> BTreeMap<String, Vec<String>> {
        fgos_durable_file::read_capped(&self.dir.join(FILE), MAX_BYTES)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
}

impl VersionRecord for FileVersionRecord {
    fn knows(&self, cli: &str, version: &str) -> bool {
        self.read()
            .get(cli)
            .is_some_and(|kept| kept.iter().any(|v| v == version))
    }

    fn remember(&self, cli: &str, version: &str) {
        let mut all = self.read();
        let kept = all.entry(cli.to_owned()).or_default();
        if kept.first().is_some_and(|first| first == version) {
            return;
        }
        kept.retain(|v| v != version);
        kept.insert(0, version.to_owned());
        kept.truncate(KEPT);
        let Ok(bytes) = serde_json::to_vec(&all) else {
            return;
        };
        if std::fs::create_dir_all(&self.dir).is_ok() {
            // Two writers can lose one entry, which only means one more read-back.
            let _ = fgos_durable_file::replace_durably(&self.dir, FILE, &bytes);
        }
    }
}
