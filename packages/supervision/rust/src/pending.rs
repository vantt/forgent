//! Files an earlier release left in the main checkout's ignored runtime directory: the pending portfolio files of
//! its `backlog add`, still read and never written, and its widens. A widen is now a fact of the
//! work-item record; a file still here is recorded once by the first `supervisor widen` or `footprint` that finds it,
//! then removed.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where an earlier release left its widens, relative to the main checkout: one directory per plan.
const PENDING_DIR: &str = ".fgos/runtime/pending-widens";

/// The readable entries of `dir` in name order, and a warning for each one that could not be read (left in place
/// for a person). A missing directory is an empty store. `store` names the store in failures and warnings;
/// `hint` ends each warning.
#[allow(clippy::type_complexity)]
fn read_entries<T: serde::de::DeserializeOwned>(
    dir: &Path,
    store: &str,
    hint: &str,
) -> Result<(Vec<(PathBuf, T)>, Vec<String>), String> {
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((Vec::new(), Vec::new())),
        Err(e) => return Err(format!("{store}-unreadable: {e}")),
    };
    let mut files = Vec::new();
    for entry in listing {
        let path = entry
            .map_err(|e| format!("{store}-unreadable: {e}"))?
            .path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".json") && !name.starts_with('.') {
            files.push(path);
        }
    }
    files.sort();
    let (mut entries, mut warnings) = (Vec::new(), Vec::new());
    for path in files {
        let read = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| serde_json::from_slice::<T>(&bytes).map_err(|e| e.to_string()));
        match read {
            Ok(value) => entries.push((path, value)),
            Err(why) => warnings.push(format!("{store}-skipped: {}: {why}{hint}", path.display())),
        }
    }
    Ok((entries, warnings))
}

/// One widen an earlier release left as a file: the paths it added to a phase and the criterion that asked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WaitingWiden {
    pub phase: String,
    pub paths: Vec<String>,
    pub criterion: u32,
}

/// A waiting widen with the plan directory it belongs to and the file that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingEntry {
    pub plan: String,
    pub file: PathBuf,
    pub widen: WaitingWiden,
}

/// The widens still waiting as files under `main_root`, by plan directory and oldest first, with a warning for each
/// entry that could not be read (left for a person: its paths are in no footprint).
pub fn waiting_widens(main_root: &Path) -> Result<(Vec<WaitingEntry>, Vec<String>), String> {
    let store = main_root.join(PENDING_DIR);
    let listing = match std::fs::read_dir(&store) {
        Ok(listing) => listing,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((Vec::new(), Vec::new())),
        Err(e) => return Err(format!("pending-widen-unreadable: {e}")),
    };
    let mut plans = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|e| format!("pending-widen-unreadable: {e}"))?;
        if entry.path().is_dir() {
            plans.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    plans.sort();
    let (mut waiting, mut warnings) = (Vec::new(), Vec::new());
    for plan in plans {
        let (entries, skipped) = read_entries::<WaitingWiden>(
            &store.join(&plan),
            "pending-widen",
            "; its paths stay out of the footprint until a person fixes or removes the file",
        )?;
        warnings.extend(skipped);
        waiting.extend(entries.into_iter().map(|(file, widen)| WaitingEntry {
            plan: plan.clone(),
            file,
            widen,
        }));
    }
    Ok((waiting, warnings))
}

/// Removes the file of a waiting widen that the record now holds, and its plan directory once empty.
pub fn remove_waiting(entry: &WaitingEntry) -> Result<(), String> {
    match std::fs::remove_file(&entry.file) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("pending-widen-clear-failed: {e}")),
    }
    if let Some(dir) = entry.file.parent() {
        // Refused while another entry is still in it.
        let _ = std::fs::remove_dir(dir);
    }
    Ok(())
}

/// Where the pending portfolio files live, relative to the main checkout.
const PENDING_FILES_DIR: &str = ".fgos/runtime/pending-files";

/// One portfolio file an earlier release left behind: its repo-relative path and its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// The reader of the pending portfolio files of one main checkout: one file per entry.
#[derive(Debug, Clone)]
pub struct PendingFileStore {
    dir: PathBuf,
}

impl PendingFileStore {
    /// The store under `main_root`, the main checkout every worktree of the project shares.
    pub fn under(main_root: &Path) -> Self {
        Self {
            dir: main_root.join(PENDING_FILES_DIR),
        }
    }

    /// The pending files, one per path (the newest entry of a path), in path order, with a warning for each entry
    /// that could not be read; such a file is left for a person.
    pub fn list_with_warnings(&self) -> Result<(Vec<PendingFile>, Vec<String>), String> {
        let (entries, warnings) = self.entries()?;
        let mut newest: std::collections::BTreeMap<String, PendingFile> = Default::default();
        for (_, file) in entries {
            newest.insert(file.path.clone(), file);
        }
        Ok((newest.into_values().collect(), warnings))
    }

    /// [`Self::list_with_warnings`] without the warnings.
    pub fn list(&self) -> Result<Vec<PendingFile>, String> {
        self.list_with_warnings().map(|(files, _)| files)
    }

    /// The pending file for `path`, if one waits.
    pub fn find(&self, path: &str) -> Result<Option<PendingFile>, String> {
        Ok(self.list()?.into_iter().find(|file| file.path == path))
    }

    #[allow(clippy::type_complexity)]
    fn entries(&self) -> Result<(Vec<(PathBuf, PendingFile)>, Vec<String>), String> {
        read_entries(&self.dir, "pending-file", "")
    }
}

#[cfg(test)]
mod waiting_widen_tests {
    use super::*;

    // Why no existing test proves it: the door test records a readable entry; an unreadable one is never recorded.
    #[test]
    fn an_unreadable_waiting_widen_is_named_and_left_in_place() {
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-waiting-widens-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(PENDING_DIR).join("p");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("1.json"),
            r#"{"phase":"1","paths":["lib/one.rs"],"criterion":1}"#,
        )
        .unwrap();
        std::fs::write(dir.join("0-broken.json"), "{not json").unwrap();
        let (waiting, warnings) = waiting_widens(&root).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].widen.paths, ["lib/one.rs"]);
        assert!(warnings.len() == 1 && warnings[0].contains("0-broken.json"));
        remove_waiting(&waiting[0]).unwrap();
        assert!(dir.join("0-broken.json").exists());
        assert!(waiting_widens(&root).unwrap().0.is_empty());
    }
}

#[cfg(test)]
mod pending_file_tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-pending-files-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(PENDING_FILES_DIR)).unwrap();
        dir
    }

    /// An entry as an earlier release left it: the name sorts by write time.
    fn left(root: &Path, name: &str, path: &str, text: &str) {
        let file = PendingFile {
            path: path.to_owned(),
            bytes: text.as_bytes().to_vec(),
        };
        std::fs::write(
            root.join(PENDING_FILES_DIR).join(name),
            serde_json::to_vec(&file).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn a_file_an_earlier_release_left_is_listed_and_found_by_its_newest_entry() {
        let root = scratch("newest");
        let store = PendingFileStore::under(&root);
        left(&root, "2.json", "plans/backlog/b.md", "b");
        left(&root, "1.json", "plans/backlog/a.md", "first\n");
        left(&root, "3.json", "plans/backlog/a.md", "second\n");
        let paths: Vec<String> = store.list().unwrap().into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["plans/backlog/a.md", "plans/backlog/b.md"]);
        let found = store.find("plans/backlog/a.md").unwrap().unwrap();
        assert_eq!(found.bytes, b"second\n");
        assert_eq!(store.find("plans/backlog/c.md").unwrap(), None);
    }

    #[test]
    fn an_unreadable_entry_is_skipped_with_a_warning_and_left_in_place() {
        let root = scratch("unreadable");
        let store = PendingFileStore::under(&root);
        left(&root, "1.json", "plans/backlog/a.md", "a");
        let dir = root.join(PENDING_FILES_DIR);
        std::fs::write(dir.join("0-broken.json"), b"{not json").unwrap();
        let (files, warnings) = store.list_with_warnings().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(warnings.len(), 1);
        assert!(dir.join("0-broken.json").exists());
    }
}
