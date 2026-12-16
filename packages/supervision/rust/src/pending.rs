//! Pending footprint widens: the one durable record of a widen that waits for its phase's land.
//!
//! A widen no longer lands a plan commit of its own. It is written here, one file per widen, under the
//! main checkout's ignored runtime directory, so every reader on the machine (the land door, admission,
//! the run door through the host) shares one copy. One file per widen means two concurrent widens never
//! read-modify-write the same bytes. The land that carries the widened footprint into `plan.md` clears
//! the entries it settled only after it is published.

use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Where the pending widens live, relative to the main checkout.
const PENDING_DIR: &str = ".fgos/runtime/pending-widens";

/// One recorded widen of a plan phase: the canonical paths it added and the criterion that asked for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingWiden {
    pub phase: String,
    pub paths: Vec<String>,
    pub criterion: u32,
}

/// The pending widens of one plan directory, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PendingPlan {
    pub dir: String,
    pub widens: Vec<PendingWiden>,
}

/// The pending-widen store of one main checkout.
#[derive(Debug, Clone)]
pub struct PendingStore {
    dir: PathBuf,
}

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn plain_dir(plan_dir: &str) -> Result<(), String> {
    if plan_dir.is_empty() || plan_dir.contains(['/', '\\']) || plan_dir == "." || plan_dir == ".."
    {
        return Err(format!("pending-widen-plan-invalid: {plan_dir:?}"));
    }
    Ok(())
}

/// One store entry's name: sorts by write time, then process and a process-local counter.
fn entry_name() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:040}-{:08}-{seq:08}.json", std::process::id())
}

/// Writes `value` as a new entry of `dir`: the durable-file door syncs the bytes and the directory and never
/// replaces an existing name. It keeps a failed write's temporary for diagnosis; nothing reads it, so it is
/// removed here. `tag` prefixes a failure (`pending-widen-write-failed`).
fn install_entry<T: Serialize>(dir: &Path, value: &T, tag: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{tag}: {e}"))?;
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    fgos_durable_file::install_once(dir, &entry_name(), &bytes)
        .map(|_| ())
        .map_err(|e| {
            if let Some(tmp) = &e.temporary {
                let _ = std::fs::remove_file(tmp);
            }
            format!("{tag}: {e}")
        })
}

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

impl PendingStore {
    /// The store under `main_root`, the main checkout every worktree of the project shares.
    pub fn under(main_root: &Path) -> Self {
        Self {
            dir: main_root.join(PENDING_DIR),
        }
    }

    /// Records one widen. Nothing is written for a widen that names no path.
    pub fn record(&self, plan_dir: &str, widen: &PendingWiden) -> Result<(), String> {
        plain_dir(plan_dir)?;
        if widen.paths.is_empty() {
            return Ok(());
        }
        install_entry(
            &self.dir.join(plan_dir),
            widen,
            "pending-widen-write-failed",
        )
    }

    /// The pending widens of one plan, oldest first; a plan with none (or no store yet) has an empty list.
    pub fn read(&self, plan_dir: &str) -> Result<Vec<PendingWiden>, String> {
        self.read_with_warnings(plan_dir).map(|(widens, _)| widens)
    }

    /// [`Self::read`] plus a warning for each entry that could not be read. An unreadable entry is skipped and its
    /// file left for a person: its paths are simply not in the effective footprint (fail closed).
    pub fn read_with_warnings(
        &self,
        plan_dir: &str,
    ) -> Result<(Vec<PendingWiden>, Vec<String>), String> {
        plain_dir(plan_dir)?;
        let (entries, warnings) = self.entries(plan_dir)?;
        Ok((
            entries.into_iter().map(|(_, widen)| widen).collect(),
            warnings,
        ))
    }

    /// Every plan that has a pending widen, in directory order.
    pub fn read_all(&self) -> Result<Vec<PendingPlan>, String> {
        self.read_all_with_warnings().map(|(plans, _)| plans)
    }

    /// [`Self::read_all`] plus the warnings of [`Self::read_with_warnings`].
    pub fn read_all_with_warnings(&self) -> Result<(Vec<PendingPlan>, Vec<String>), String> {
        let listing = match std::fs::read_dir(&self.dir) {
            Ok(listing) => listing,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Vec::new(), Vec::new()))
            }
            Err(e) => return Err(format!("pending-widen-unreadable: {e}")),
        };
        let mut dirs = Vec::new();
        for entry in listing {
            let entry = entry.map_err(|e| format!("pending-widen-unreadable: {e}"))?;
            if entry.path().is_dir() {
                dirs.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        dirs.sort();
        let mut plans = Vec::new();
        let mut warnings = Vec::new();
        for dir in dirs {
            let (widens, skipped) = self.read_with_warnings(&dir)?;
            warnings.extend(skipped);
            if !widens.is_empty() {
                plans.push(PendingPlan { dir, widens });
            }
        }
        Ok((plans, warnings))
    }

    /// Removes the entries equal to `settled` (each match once), keeping any widen recorded since they were read.
    pub fn clear(&self, plan_dir: &str, settled: &[PendingWiden]) -> Result<(), String> {
        plain_dir(plan_dir)?;
        let mut left: Vec<&PendingWiden> = settled.iter().collect();
        for (path, widen) in self.entries(plan_dir)?.0 {
            if let Some(at) = left.iter().position(|s| **s == widen) {
                left.remove(at);
                std::fs::remove_file(&path)
                    .map_err(|e| format!("pending-widen-clear-failed: {e}"))?;
            }
        }
        // An emptied directory goes with its last entry; another widen may have just made it, so a refusal is fine.
        let _ = std::fs::remove_dir(self.dir.join(plan_dir));
        Ok(())
    }

    /// Takes `paths` out of the pending widens of `phase`. Every named path must be pending in that phase, else
    /// `pending-widen-not-found` and nothing changes. An entry that holds a named path is replaced by one with
    /// its remaining paths (none when nothing remains): the replacement is installed before the old file goes, so
    /// a crash in between leaves a superset and never loses a path. Returns the paths withdrawn.
    pub fn withdraw(
        &self,
        plan_dir: &str,
        phase: &str,
        paths: &[String],
    ) -> Result<Vec<String>, String> {
        plain_dir(plan_dir)?;
        let entries = self.entries(plan_dir)?.0;
        let pending = |path: &String| {
            entries
                .iter()
                .any(|(_, w)| w.phase == phase && w.paths.contains(path))
        };
        if let Some(missing) = paths.iter().find(|p| !pending(p)) {
            return Err(format!(
                "pending-widen-not-found: {missing} is not pending in phase {phase} of {plan_dir}"
            ));
        }
        let dir = self.dir.join(plan_dir);
        for (file, widen) in &entries {
            if widen.phase != phase || !widen.paths.iter().any(|p| paths.contains(p)) {
                continue;
            }
            let rest: Vec<String> = widen
                .paths
                .iter()
                .filter(|p| !paths.contains(p))
                .cloned()
                .collect();
            if !rest.is_empty() {
                let kept = PendingWiden {
                    phase: widen.phase.clone(),
                    paths: rest,
                    criterion: widen.criterion,
                };
                install_entry(&dir, &kept, "pending-widen-write-failed")?;
            }
            std::fs::remove_file(file).map_err(|e| format!("pending-widen-clear-failed: {e}"))?;
        }
        // An emptied directory goes with its last entry; another widen may have just made it, so a refusal is fine.
        let _ = std::fs::remove_dir(&dir);
        Ok(paths.to_vec())
    }

    #[allow(clippy::type_complexity)]
    fn entries(
        &self,
        plan_dir: &str,
    ) -> Result<(Vec<(PathBuf, PendingWiden)>, Vec<String>), String> {
        read_entries(
            &self.dir.join(plan_dir),
            "pending-widen",
            "; its paths stay out of the effective footprint until a person fixes or removes the file",
        )
    }
}

/// Where the pending portfolio files live, relative to the main checkout.
const PENDING_FILES_DIR: &str = ".fgos/runtime/pending-files";

/// One portfolio file waiting for the next land that touches the portfolio: its repo-relative path and its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// The pending-portfolio-file store of one main checkout: one file per entry, written the way a widen is (durable,
/// never replacing a name), so two concurrent `add` calls never touch the same bytes.
#[derive(Debug, Clone)]
pub struct PendingFileStore {
    dir: PathBuf,
}

fn plain_path(path: &str) -> Result<(), String> {
    let bad = path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..");
    if bad {
        return Err(format!("pending-file-path-invalid: {path:?}"));
    }
    Ok(())
}

impl PendingFileStore {
    /// The store under `main_root`, the main checkout every worktree of the project shares.
    pub fn under(main_root: &Path) -> Self {
        Self {
            dir: main_root.join(PENDING_FILES_DIR),
        }
    }

    /// Records one file; a later entry for the same path supersedes an earlier one in [`Self::list`].
    pub fn record(&self, file: &PendingFile) -> Result<(), String> {
        plain_path(&file.path)?;
        install_entry(&self.dir, file, "pending-file-write-failed")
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

    /// Removes every entry equal to one of `settled`, and every older entry of the same path (a superseded entry
    /// would otherwise come back once the settled one is gone), keeping any entry recorded since they were read.
    pub fn clear(&self, settled: &[PendingFile]) -> Result<(), String> {
        let entries = self.entries()?.0;
        // Entries are in name (write) order: the last settled entry of a path bounds what is cleared for it.
        let mut bound: std::collections::BTreeMap<&str, usize> = Default::default();
        for (at, (_, file)) in entries.iter().enumerate() {
            if settled.contains(file) {
                bound.insert(file.path.as_str(), at);
            }
        }
        for (at, (path, file)) in entries.iter().enumerate() {
            if bound
                .get(file.path.as_str())
                .is_some_and(|last| at <= *last)
            {
                std::fs::remove_file(path)
                    .map_err(|e| format!("pending-file-clear-failed: {e}"))?;
            }
        }
        Ok(())
    }

    #[allow(clippy::type_complexity)]
    fn entries(&self) -> Result<(Vec<(PathBuf, PendingFile)>, Vec<String>), String> {
        read_entries(&self.dir, "pending-file", "")
    }
}

#[cfg(test)]
mod pending_widen_tests {
    //! The widen store's own proofs (moved from the retired land suite, whose door used to read and clear it).
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fgos-pending-widens-{label}-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn widen(phase: &str, path: &str) -> PendingWiden {
        PendingWiden {
            phase: phase.into(),
            paths: vec![path.into()],
            criterion: 1,
        }
    }

    #[test]
    fn a_widen_recorded_after_the_read_survives_the_clear() {
        let store = PendingStore::under(&scratch("clear-keeps"));
        let first = widen("1", "lib/one.rs");
        store.record("p", &first).unwrap();
        store.record("p", &widen("1", "lib/late.rs")).unwrap();
        store.clear("p", std::slice::from_ref(&first)).unwrap();
        assert_eq!(store.read("p").unwrap(), [widen("1", "lib/late.rs")]);
    }

    #[test]
    fn a_withdraw_removes_only_the_named_paths_and_keeps_the_rest_of_the_entry() {
        let store = PendingStore::under(&scratch("withdraw-part"));
        store
            .record(
                "p",
                &PendingWiden {
                    phase: "1".into(),
                    paths: vec!["lib/a.rs".into(), "lib/b.rs".into()],
                    criterion: 2,
                },
            )
            .unwrap();
        store.record("p", &widen("2", "lib/a.rs")).unwrap();
        store.withdraw("p", "1", &["lib/a.rs".to_owned()]).unwrap();
        let left = store.read("p").unwrap();
        assert_eq!(left.len(), 2);
        assert!(left.contains(&PendingWiden {
            phase: "1".into(),
            paths: vec!["lib/b.rs".into()],
            criterion: 2,
        }));
        assert!(
            left.contains(&widen("2", "lib/a.rs")),
            "another phase is untouched"
        );
    }

    #[test]
    fn a_withdraw_of_a_path_not_pending_in_the_phase_changes_nothing() {
        let store = PendingStore::under(&scratch("withdraw-missing"));
        store.record("p", &widen("1", "lib/a.rs")).unwrap();
        let err = store
            .withdraw("p", "1", &["lib/a.rs".to_owned(), "lib/zz.rs".to_owned()])
            .unwrap_err();
        assert!(err.starts_with("pending-widen-not-found"), "{err}");
        assert_eq!(store.read("p").unwrap(), [widen("1", "lib/a.rs")]);
    }

    #[test]
    fn withdrawing_the_last_path_removes_the_plan_directory() {
        let root = scratch("withdraw-last");
        let store = PendingStore::under(&root);
        store.record("p", &widen("1", "lib/a.rs")).unwrap();
        store.withdraw("p", "1", &["lib/a.rs".to_owned()]).unwrap();
        assert!(store.read("p").unwrap().is_empty());
        assert!(!root.join(PENDING_DIR).join("p").exists());
    }

    #[test]
    fn an_unreadable_widen_is_skipped_with_a_warning_and_left_in_place() {
        let root = scratch("unreadable");
        let store = PendingStore::under(&root);
        store.record("p", &widen("1", "lib/one.rs")).unwrap();
        let broken = root.join(PENDING_DIR).join("p/0-broken.json");
        std::fs::write(&broken, "{not json").unwrap();
        let (plans, warnings) = store.read_all_with_warnings().unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].widens, [widen("1", "lib/one.rs")]);
        assert_eq!(warnings.len(), 1);
        assert!(
            warnings[0].contains("pending-widen-skipped") && warnings[0].contains("0-broken.json")
        );
        assert!(broken.exists(), "the file is left for a person");
    }
}

#[cfg(test)]
mod pending_file_tests {
    use super::*;

    fn scratch(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fgos-pending-files-{label}-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(path: &str, text: &str) -> PendingFile {
        PendingFile {
            path: path.to_owned(),
            bytes: text.as_bytes().to_vec(),
        }
    }

    #[test]
    fn a_recorded_file_is_listed_found_and_cleared() {
        let root = scratch("roundtrip");
        let store = PendingFileStore::under(&root);
        assert!(store.list().unwrap().is_empty());
        let row = file("plans/backlog/p-aaaaaaaaaa-x.md", "prose\n");
        store.record(&row).unwrap();
        assert_eq!(store.list().unwrap(), vec![row.clone()]);
        assert_eq!(store.find(&row.path).unwrap(), Some(row.clone()));
        store.clear(std::slice::from_ref(&row)).unwrap();
        assert!(store.list().unwrap().is_empty());
        assert_eq!(store.find(&row.path).unwrap(), None);
    }

    #[test]
    fn clearing_keeps_an_entry_recorded_after_the_read() {
        let root = scratch("clear-keeps");
        let store = PendingFileStore::under(&root);
        let read = file("plans/backlog/p-bbbbbbbbbb-y.md", "first\n");
        store.record(&read).unwrap();
        let later = file("plans/backlog/p-bbbbbbbbbb-y.md", "second\n");
        store.record(&later).unwrap();
        store.clear(&[read]).unwrap();
        assert_eq!(store.list().unwrap(), vec![later]);
    }

    #[test]
    fn clearing_a_settled_entry_clears_the_older_entries_of_its_path() {
        let root = scratch("clear-superseded");
        let store = PendingFileStore::under(&root);
        store
            .record(&file("plans/backlog/a.md", "first\n"))
            .unwrap();
        let settled = file("plans/backlog/a.md", "second\n");
        store.record(&settled).unwrap();
        let later = file("plans/backlog/a.md", "third\n");
        store.record(&later).unwrap();
        store.clear(&[settled]).unwrap();
        assert_eq!(store.list().unwrap(), vec![later]);
        let left = std::fs::read_dir(root.join(PENDING_FILES_DIR))
            .unwrap()
            .count();
        assert_eq!(left, 1, "the superseded entry is gone too");
    }

    #[test]
    fn two_paths_make_two_entries_and_a_bad_path_is_refused() {
        let root = scratch("paths");
        let store = PendingFileStore::under(&root);
        store.record(&file("plans/backlog/b.md", "b")).unwrap();
        store.record(&file("plans/backlog/a.md", "a")).unwrap();
        let paths: Vec<String> = store.list().unwrap().into_iter().map(|f| f.path).collect();
        assert_eq!(paths, ["plans/backlog/a.md", "plans/backlog/b.md"]);
        for bad in ["", "/abs.md", "../x.md", "plans//x.md", "plans\\x.md"] {
            assert!(store.record(&file(bad, "x")).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn an_unreadable_entry_is_skipped_with_a_warning_and_left_in_place() {
        let root = scratch("unreadable");
        let store = PendingFileStore::under(&root);
        store.record(&file("plans/backlog/a.md", "a")).unwrap();
        let dir = root.join(PENDING_FILES_DIR);
        std::fs::write(dir.join("0-broken.json"), b"{not json").unwrap();
        let (files, warnings) = store.list_with_warnings().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(warnings.len(), 1);
        assert!(dir.join("0-broken.json").exists());
    }
}
