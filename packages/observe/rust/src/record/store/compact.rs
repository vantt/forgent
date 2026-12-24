//! Folding the per-process shards of the record store into day shards, so a read opens as many files as the days it
//! holds and not as many as the processes that ever wrote.
//!
//! Only `pid-*` shards and health files untouched for [`SETTLED_AFTER`] are folded, one day at a time under the
//! observe lock. The day file is replaced before its sources are removed, and a line the day file already holds is
//! not appended again, so a run that stopped half way is finished by running it again. No record is dropped.

use super::health;
use super::source::RECORDS_STORE;
use crate::shard::open_regular;
use crate::store_lock::acquire_store_lock;
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// How long a per-process shard must have been quiet before it is folded.
pub const SETTLED_AFTER: Duration = Duration::from_secs(24 * 3600);

/// What a compaction folded, or would fold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompactReport {
    pub shards: usize,
    pub health_files: usize,
    pub days: usize,
}

/// The shard stem of the day `at` falls in (UTC).
pub fn day_stem(at: SystemTime) -> String {
    let secs = at
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let stamp = fgos_host_runtime::civil_time::format_unix_millis_rfc3339((secs * 1000) as i64, 0)
        .unwrap_or_default();
    format!("day-{}", stamp.get(..10).unwrap_or("1970-01-01"))
}

fn settled(
    dir: &Path,
    extension: &str,
    now: SystemTime,
) -> io::Result<BTreeMap<String, Vec<PathBuf>>> {
    let mut days: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(days),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let named = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("pid-") && n.ends_with(extension));
        if !named || !entry.file_type()?.is_file() {
            continue;
        }
        let modified = entry.metadata()?.modified()?;
        if now.duration_since(modified).unwrap_or_default() >= SETTLED_AFTER {
            days.entry(day_stem(modified)).or_default().push(path);
        }
    }
    for paths in days.values_mut() {
        paths.sort();
    }
    Ok(days)
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(path, OpenOptions::new().read(true))?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn replace(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    fgos_durable_file::replace_durably(dir, name, bytes)
        .map(|_| ())
        .map_err(|e| e.source)
}

/// Appends to `merged` the lines of `bytes` that `held` does not have yet.
fn append_new(merged: &mut Vec<u8>, held: &mut HashSet<Vec<u8>>, bytes: &[u8]) {
    for line in bytes.split(|b| *b == b'\n').filter(|l| !l.is_empty()) {
        if held.insert(line.to_vec()) {
            merged.extend_from_slice(line);
            merged.push(b'\n');
        }
    }
}

fn fold_day(dir: &Path, day: &str, sources: &[PathBuf]) -> io::Result<()> {
    let name = format!("{day}.jsonl");
    let mut held = HashSet::new();
    let mut merged = Vec::new();
    match read(&dir.join(&name)) {
        Ok(bytes) => append_new(&mut merged, &mut held, &bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    for source in sources {
        append_new(&mut merged, &mut held, &read(source)?);
    }
    replace(dir, &name, &merged)?;
    for source in sources {
        fs::remove_file(source)?;
    }
    Ok(())
}

/// Folds the quiet per-process shards and health files. Without `apply` it only counts them.
pub fn compact(root: &Path, apply: bool) -> io::Result<CompactReport> {
    let dir = root.join(".fgos").join("observe").join(RECORDS_STORE);
    let now = SystemTime::now();
    let shards = settled(&dir, ".jsonl", now)?;
    let health_dir = dir.join(health::HEALTH_DIR);
    let counters = settled(&health_dir, ".json", now)?;
    let report = CompactReport {
        shards: shards.values().map(Vec::len).sum(),
        health_files: counters.values().map(Vec::len).sum(),
        days: shards.len(),
    };
    if !apply {
        return Ok(report);
    }
    for (day, sources) in &shards {
        let _lock = acquire_store_lock(root).map_err(|e| io::Error::other(e.to_string()))?;
        fold_day(&dir, day, sources)?;
    }
    for (day, sources) in &counters {
        let _lock = acquire_store_lock(root).map_err(|e| io::Error::other(e.to_string()))?;
        health::fold(root, day, sources)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_process_shards_fold_into_their_day_and_every_line_and_counter_is_kept() {
        let root = std::env::temp_dir().join(format!("fgos-compact-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join(".fgos/observe/records");
        fs::create_dir_all(dir.join("health")).unwrap();
        let old = SystemTime::now() - Duration::from_secs(3 * 86_400);
        let write = |name: &str, text: &str, at: SystemTime| {
            fs::write(dir.join(name), text).unwrap();
            fs::File::options()
                .write(true)
                .open(dir.join(name))
                .unwrap()
                .set_modified(at)
                .unwrap();
        };
        write("pid-1.jsonl", "{\"n\":1}\n", old);
        write("pid-2.jsonl", "{\"n\":2}\n", old);
        write("pid-3.jsonl", "{\"n\":3}\n", SystemTime::now());
        write("session-a.jsonl", "{\"n\":4}\n", old);
        write("health/pid-1.json", "{\"written\":2}", old);
        write("health/pid-2.json", "{\"written\":3}", old);
        let day = day_stem(old);
        // A run that stopped after replacing the day file left a source behind.
        write(&format!("{day}.jsonl"), "{\"n\":1}\n", old);

        assert_eq!(compact(&root, false).unwrap().shards, 2);
        assert!(dir.join("pid-1.jsonl").exists());
        let report = compact(&root, true).unwrap();
        assert_eq!((report.shards, report.health_files, report.days), (2, 2, 1));
        assert_eq!(
            fs::read_to_string(dir.join(format!("{day}.jsonl"))).unwrap(),
            "{\"n\":1}\n{\"n\":2}\n"
        );
        assert!(!dir.join("pid-1.jsonl").exists() && !dir.join("pid-2.jsonl").exists());
        assert!(dir.join("pid-3.jsonl").exists() && dir.join("session-a.jsonl").exists());
        assert_eq!(health::read_health(&root, &day).written, 5);
        assert!(!dir.join("health/pid-1.json").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
