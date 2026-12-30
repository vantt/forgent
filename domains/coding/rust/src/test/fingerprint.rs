//! The fingerprint of a test result: the state of every entry of its input list (content, names of directories,
//! paths that are not there), the command, the tools, the fgOS build and the system. A file is told by the id git
//! gives the content that is on disk (never by the index, which can be told to overlook an edit) and by whether it
//! may be executed. What cannot be read has no state, so the list has no digest and proves nothing.
//!
//! An entry is a project-relative path; with a trailing `/` a directory with everything below it; `./` the names of
//! the whole checkout; a glob with `*`, or `**/`, the files it matches.

use super::adapter::RunIdentity;
use super::changes::status_clean;
use crate::authority::git::Checkout;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

/// What holds no input of any project: the history, and what a run fills. Each adapter adds the output of its own
/// builds ([`super::adapter::Adapter::build_output`]).
const SKIP: [&str; 3] = ["**/.git", ".fgos/runtime", ".fgos/logs"];

/// Whether the directory or file at `path` is left out: `**/<name>` names it wherever it stands, else it is a path
/// from the root of the checkout.
fn skipped(path: &str, name: &str, skip: &[&str]) -> bool {
    skip.iter().any(|entry| match entry.strip_prefix("**/") {
        Some(anywhere) => anywhere == name,
        None => *entry == path,
    })
}

pub(crate) fn digest_of(bytes: &[u8]) -> String {
    sha(bytes)
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The sha256 of the file at `path`.
pub fn file_sha(path: &Path) -> Option<String> {
    use std::io::Read;
    if !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        match file.read(&mut buffer).ok()? {
            0 => return Some(format!("{:x}", hasher.finalize())),
            n => hasher.update(&buffer[..n]),
        }
    }
}

/// Whether `path` is in `globs`. Paths of the store directory count like any other: the shared matcher leaves out
/// those that start with its name, so the path and every glob get one more first segment. A glob that cannot be judged
/// matches.
pub(crate) fn matches(path: &str, globs: &[String]) -> bool {
    let below = |text: &str| format!("x/{text}");
    let globs: Vec<String> = globs.iter().map(|glob| below(glob)).collect();
    fgos_write_scope::matches(below(path).as_bytes(), &globs).unwrap_or(true)
}

/// Whether the change of `path` can change the state of `entry`.
pub(crate) fn covers(entry: &str, path: &str) -> bool {
    if entry == "./" || entry == "**/" {
        return true;
    }
    if entry.contains('*') {
        return matches(path, &[entry.to_owned()]);
    }
    let entry = entry.trim_end_matches('/');
    path == entry
        || path
            .strip_prefix(entry)
            .is_some_and(|below| below.starts_with('/'))
}

/// The id git gives the content of the file at `path`.
fn blob_id(path: &Path, long: bool) -> Option<String> {
    let bytes = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)
        .and_then(|_| std::fs::read(path).ok())?;
    let header = format!("blob {}\0", bytes.len());
    Some(match long {
        true => {
            let mut hasher = Sha256::new();
            hasher.update(header.as_bytes());
            hasher.update(&bytes);
            format!("{:x}", hasher.finalize())
        }
        false => {
            let mut hasher = sha1_smol::Sha1::new();
            hasher.update(header.as_bytes());
            hasher.update(&bytes);
            hasher.digest().to_string()
        }
    })
}

/// When a file last changed. The change time cannot be set back by whoever writes.
pub(crate) fn changed_at(meta: &std::fs::Metadata) -> Option<SystemTime> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let since_epoch = Duration::new(
            u64::try_from(meta.ctime()).ok()?,
            u32::try_from(meta.ctime_nsec()).ok()?,
        );
        Some(SystemTime::UNIX_EPOCH + since_epoch)
    }
    #[cfg(not(unix))]
    {
        meta.modified().ok()
    }
}

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// Where a checkout stands: its commit and the state of each path that differs from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stand {
    pub commit: String,
    pub dirty: BTreeMap<String, String>,
}

impl Stand {
    pub fn read(root: &Path) -> Option<Stand> {
        let checkout = Checkout::open(root).ok().flatten()?;
        let commit = checkout.resolve("HEAD").ok()?;
        let dirty = status_clean(root)
            .ok()?
            .into_iter()
            .filter(|path| !SKIP.iter().any(|skip| covers(skip, path)))
            .map(|path| {
                let state = file_sha(&root.join(&path)).unwrap_or_default();
                (path, state)
            })
            .collect();
        Some(Stand {
            commit: commit.as_str().to_owned(),
            dirty,
        })
    }

    pub fn digest(&self) -> String {
        sha(json!([self.commit, self.dirty]).to_string().as_bytes())
    }

    /// The paths that stand differently in `later`; `None` when the commit moved, so any may.
    pub fn changed(&self, later: &Stand) -> Option<BTreeSet<String>> {
        (self.commit == later.commit).then(|| {
            self.dirty
                .keys()
                .chain(later.dirty.keys())
                .filter(|path| self.dirty.get(*path) != later.dirty.get(*path))
                .cloned()
                .collect()
        })
    }
}

/// `(path, is a directory)` of everything below a directory, sorted.
type Below = Option<Rc<Vec<(String, bool)>>>;

/// The working tree of a checkout, its states read once.
pub struct WorkTree {
    root: PathBuf,
    files: RefCell<BTreeMap<String, Option<String>>>,
    /// The digest of each entry's state: many lists name the same entry, and a whole tree is one of them.
    entries: RefCell<BTreeMap<String, Option<String>>>,
    below: RefCell<BTreeMap<String, Below>>,
    canonical: OnceCell<PathBuf>,
    skip: Vec<&'static str>,
    /// The repository names its objects with sha256.
    long_ids: bool,
    /// Whether an entry holds a file written since the run began that git does not answer for.
    written: RefCell<BTreeMap<String, bool>>,
}

impl WorkTree {
    /// The tree of `root` standing at `stand`, `build_output` left out of every directory read.
    pub fn read(root: &Path, stand: &Stand, build_output: &[&'static str]) -> Option<WorkTree> {
        Some(WorkTree {
            root: root.to_path_buf(),
            files: RefCell::default(),
            entries: RefCell::default(),
            below: RefCell::default(),
            canonical: OnceCell::new(),
            skip: SKIP.iter().chain(build_output).copied().collect(),
            long_ids: stand.commit.len() == 64,
            written: RefCell::default(),
        })
    }

    /// The state of the file at `path`, which is there.
    fn file(&self, path: &str) -> Option<String> {
        if let Some(known) = self.files.borrow().get(path) {
            return known.clone();
        }
        let full = self.root.join(path);
        let mode = match executable(&full) {
            true => ":x",
            false => "",
        };
        let state = match std::fs::read_link(&full) {
            // A link is its target's name and what that holds.
            Ok(target) => {
                file_sha(&full).map(|sha| format!("link:{}:{sha}{mode}", target.to_string_lossy()))
            }
            Err(_) => blob_id(&full, self.long_ids).map(|id| format!("git:{id}{mode}")),
        };
        self.files
            .borrow_mut()
            .insert(path.to_owned(), state.clone());
        state
    }

    fn below(&self, dir: &str) -> Below {
        if let Some(known) = self.below.borrow().get(dir) {
            return known.clone();
        }
        let mut out = Vec::new();
        let whole = self
            .walk(dir, &mut BTreeSet::new(), &mut out)
            .map(|()| out)
            .map(|mut out| {
                out.sort();
                Rc::new(out)
            });
        self.below
            .borrow_mut()
            .insert(dir.to_owned(), whole.clone());
        whole
    }

    /// Adds what is below `dir`, links to directories followed; `inside` holds the directories on the way, so a link
    /// back to one of them ends there.
    fn walk(
        &self,
        dir: &str,
        inside: &mut BTreeSet<PathBuf>,
        out: &mut Vec<(String, bool)>,
    ) -> Option<()> {
        let full = self.root.join(dir);
        let real = std::fs::canonicalize(&full).ok()?;
        if !inside.insert(real.clone()) {
            return Some(());
        }
        for entry in std::fs::read_dir(&full).ok()? {
            let name = entry.ok()?.file_name().into_string().ok()?;
            let path = match dir {
                "" => name.clone(),
                _ => format!("{dir}/{name}"),
            };
            if skipped(&path, &name, &self.skip) {
                continue;
            }
            let is_dir = std::fs::metadata(self.root.join(&path)).is_ok_and(|m| m.is_dir());
            out.push((path.clone(), is_dir));
            if is_dir {
                self.walk(&path, inside, out)?;
            }
        }
        inside.remove(&real);
        Some(())
    }

    /// Whether `entry` holds a file written since `since`, whatever git says of it. Where only names count, a file
    /// made since then does.
    pub(crate) fn written_since(&self, entry: &str, since: SystemTime) -> bool {
        if let Some(known) = self.written.borrow().get(entry) {
            return *known;
        }
        // File times come from a coarser clock than `since`.
        let since = since - Duration::from_millis(10);
        let new = |path: &str, names_only: bool| {
            let Ok(meta) = std::fs::metadata(self.root.join(path)) else {
                return false;
            };
            let at = match names_only {
                true => meta.created().ok().or_else(|| changed_at(&meta)),
                false => changed_at(&meta),
            };
            meta.is_file() && at.is_some_and(|at| at >= since)
        };
        let any = |dir: &str, names_only: bool, holds: &dyn Fn(&str) -> bool| {
            self.below(dir).is_some_and(|below| {
                below
                    .iter()
                    .any(|(path, is_dir)| !is_dir && holds(path) && new(path, names_only))
            })
        };
        let path = entry.trim_end_matches('/');
        let found = if entry == "./" {
            any("", true, &|_| true)
        } else if entry.contains('*') {
            let glob = if entry == "**/" { "**" } else { entry };
            let start = fgos_write_scope::prefix(glob)
                .trim_end_matches('/')
                .to_owned();
            let globs = [glob.to_owned()];
            (start.is_empty() || self.root.join(&start).is_dir())
                && any(&start, false, &|path| matches(path, &globs))
        } else if self.root.join(path).is_dir() {
            let direct = |child: &str| !child[path.len() + 1..].contains('/');
            match entry.ends_with('/') {
                true => any(path, false, &|_| true),
                false => any(path, true, &direct),
            }
        } else {
            new(path, false)
        };
        self.written.borrow_mut().insert(entry.to_owned(), found);
        found
    }

    /// Whether `path` stays inside the project.
    fn names_inside(&self, path: &str) -> bool {
        Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    }

    fn contents(&self, paths: impl Iterator<Item = (String, bool)>) -> Option<serde_json::Value> {
        let mut out = Vec::new();
        for (path, is_dir) in paths {
            let state = match is_dir {
                true => "dir".to_owned(),
                // A link that leads nowhere, or a pipe, is its name alone.
                false if std::fs::metadata(self.root.join(&path)).is_ok_and(|m| m.is_file()) => {
                    self.file(&path)?
                }
                false => "other".to_owned(),
            };
            out.push(json!([path, state]));
        }
        Some(json!(out))
    }

    /// The state of one entry; `None` when it cannot be read.
    fn state(&self, entry: &str) -> Option<serde_json::Value> {
        if entry == "./" {
            return Some(json!(*self.below("")?));
        }
        if entry.contains('*') {
            let glob = match entry {
                "**/" => "**".to_owned(),
                other => other.to_owned(),
            };
            if !self.names_inside(&glob) {
                return None;
            }
            let start = fgos_write_scope::prefix(&glob);
            let start = start.trim_end_matches('/');
            if !start.is_empty() && !self.root.join(start).is_dir() {
                return Some(json!("absent"));
            }
            let globs = [glob];
            let below = self.below(start)?;
            let found = below
                .iter()
                .filter(|(path, is_dir)| !is_dir && matches(path, &globs))
                .cloned();
            return self.contents(found);
        }
        let path = entry.trim_end_matches('/');
        if path.is_empty() || !self.names_inside(path) {
            return None;
        }
        let meta = match std::fs::metadata(self.root.join(path)) {
            Ok(meta) => meta,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                return Some(match std::fs::read_link(self.root.join(path)) {
                    Ok(target) => json!(["dangling", target.to_string_lossy()]),
                    Err(_) => json!("absent"),
                });
            }
            Err(_) => return None,
        };
        let everything = entry.ends_with('/');
        if meta.is_dir() {
            if everything {
                return self.contents(self.below(path)?.iter().cloned());
            }
            let below = self.below(path)?;
            let names: Vec<&(String, bool)> = below
                .iter()
                .filter(|(child, _)| !child[path.len() + 1..].contains('/'))
                .collect();
            return Some(json!(["names", names]));
        }
        if everything {
            return Some(json!("not a directory"));
        }
        match meta.is_file() {
            true => self.file(path).map(|state| json!(state)),
            false => Some(json!("other")),
        }
    }

    fn entry(&self, entry: &str) -> Option<String> {
        if let Some(known) = self.entries.borrow().get(entry) {
            return known.clone();
        }
        let digest = self
            .state(entry)
            .map(|state| sha(state.to_string().as_bytes()));
        self.entries
            .borrow_mut()
            .insert(entry.to_owned(), digest.clone());
        digest
    }

    /// The digest of the states of `entries`; `None` when one of them has no state.
    pub fn digest(&self, entries: &[String]) -> Option<String> {
        let mut states = Vec::new();
        for entry in entries.iter().collect::<BTreeSet<_>>() {
            states.push(json!([entry, self.entry(entry)?]));
        }
        Some(sha(json!(states).to_string().as_bytes()))
    }
}

/// A file's size and time of change: what tells one build of a program from another without reading it.
pub(crate) fn stamp(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let at = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!("{}:{}", meta.len(), at.as_nanos()))
}

/// The stamp of the program `word` starts, looked for the way a child run in `root` finds it. It is not run. A
/// program of the checkout named by its path is told by its content ([`context`]), not by a stamp.
pub(crate) fn program_stamp(root: &Path, word: &str) -> Option<String> {
    let found = match word.contains(std::path::is_separator) {
        true => Some(root.join(word)),
        false => fgos_process::spawn::resolve_program_in(
            word,
            &std::env::var("PATH").unwrap_or_default(),
            &std::env::var("PATHEXT").unwrap_or_default(),
            cfg!(windows),
            true,
        ),
    };
    let found = found?;
    if word.contains(std::path::is_separator) {
        let inside = |path: &Path| std::fs::canonicalize(path).ok();
        let (program, root) = (inside(&found)?, inside(root)?);
        if program.starts_with(root) {
            return Some("checkout".to_owned());
        }
    }
    stamp(&found)
}

/// The fgOS build that runs, by the size and time of its executable.
fn release() -> Option<String> {
    stamp(&std::env::current_exe().ok()?)
}

fn system() -> [String; 3] {
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    [
        std::env::consts::OS.to_owned(),
        std::env::consts::ARCH.to_owned(),
        kernel.trim().to_owned(),
    ]
}

/// The words of the command that name a file: those of the checkout, by a relative or a full path, and the stamps
/// of those outside it.
fn command_words(tree: &WorkTree, identity: &RunIdentity) -> (Vec<String>, Vec<Option<String>>) {
    let canonical = tree
        .canonical
        .get_or_init(|| std::fs::canonicalize(&tree.root).unwrap_or_else(|_| tree.root.clone()));
    let mut files = Vec::new();
    let mut programs = Vec::new();
    for word in &identity.command {
        let path = Path::new(word);
        let below = path
            .strip_prefix(canonical)
            .or_else(|_| path.strip_prefix(&tree.root));
        match below {
            Ok(below) => files.extend(below.to_str().map(str::to_owned)),
            Err(_) if path.is_absolute() => programs.push(stamp(path)),
            Err(_) => files.push(word.clone()),
        }
    }
    files.retain(|file| tree.names_inside(file) && tree.root.join(file).is_file());
    (files, programs)
}

/// The files of the checkout the command names: they are part of what ran.
pub(crate) fn command_files(tree: &WorkTree, identity: &RunIdentity) -> Vec<String> {
    command_words(tree, identity).0
}

/// The digest of everything a result depends on beside its input list: `identity`, the files its command words name,
/// the fgOS build and the system.
pub fn context(tree: &WorkTree, identity: &RunIdentity) -> Option<String> {
    let (files, programs) = command_words(tree, identity);
    let text = json!({
        "identity": identity,
        "files": tree.digest(&files)?,
        "programs": programs,
        "release": release()?,
        "system": system(),
    });
    Some(sha(text.to_string().as_bytes()))
}

/// The fingerprint of a result: its context and the digest of its input list.
pub fn fingerprint(context: &str, inputs: &str) -> String {
    sha(json!([context, inputs]).to_string().as_bytes())
}
