//! `fgos.discussion.status`: one record each time a discussion's `discussion: <state>` marker flips on the trunk.
//!
//! The trunk's history is read through the Git component door (`DiscussionHistory`, satisfied by
//! `GitDiscussionHistory`); nothing is stored, every query walks the history again. The trunk is the one the Git
//! door's `resolve_trunk` names; a trunk it found only as the main checkout's attached branch is not trusted, and then
//! nothing is emitted. Of the trunk branch and its remote-tracking twin, the one ahead is read (the watcher fetches
//! before a full tick). A branch that has not landed has no discussion state.
//!
//! The trunk is followed along first parents through `GitDriver::walk_changes`, the one history read door, so a merge
//! shows the flips it brought in, at the merge, and a root commit is read like any other: a discussion first committed
//! there goes from `none` to its state.
//!
//! A discussion is read under the convention rule's root, `plans/discussions/ds-<id>-<topic>/` (its `status:`
//! frontmatter, or the marker); the topic names it.
//!
//! Per discussion the state starts as `none`. A commit that changes the path and carries a readable marker whose value
//! differs from the state emits one record and moves the state. A commit that leaves the marker alone, drops it, or
//! cannot be read keeps the state: no flip is invented. A deleted file emits nothing. A rename emits nothing either:
//! the file is the same discussion under a new name, so its state moves with it (taking the marker the renamed file
//! carries, so a later edit is compared with what the file said when it moved).

use fgos_git::{
    GitDriver, Inspect, Oid, PathRead, PathValue, RefName, RefValue, RepoHandle, ResolveRepo,
    TrunkFact, TrunkSource, WalkChanges,
};
use fgos_observe::record::types::{AttrValue, Basis, Origin, Record, SubjectRef, RECORD_VERSION};
use fgos_observe::time::ParsedWindow;
use fgos_observe::{RecordSource, SourceError, Window};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

pub const DISCUSSION_STATUS_KIND: &str = "fgos.discussion.status";

const SOURCE_ID: &str = "discussion-history";
const ATTR_FROM: &str = "fgos.discussion.from";
const ATTR_TO: &str = "fgos.discussion.to";
const ATTR_PATH: &str = "fgos.discussion.path";
const NONE_STATE: &str = "none";
const SETTLED_STATE: &str = "settled";
const DISCUSSION_FILE: &str = "DISCUSSION.md";
const MARKER_LINES: usize = 12;
const WALK_COMMITS: usize = 1_000_000;
const WALK_BYTES: usize = 64 * 1024 * 1024;
const FILE_BYTES: usize = 256 * 1024;

/// A path a trunk commit changed (not deleted). `from` is the old path when the change is a rename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChange {
    pub path: String,
    pub from: Option<String>,
}

/// One trunk commit: its committer time in milliseconds and the changed paths that match the asked globs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryCommit {
    pub sha: String,
    pub ts_ms: i64,
    pub changes: Vec<PathChange>,
}

/// The one history the source reads.
pub trait DiscussionHistory {
    /// Trunk commits, oldest first, root included, each with the paths under one of the literal `prefixes` that
    /// changed. A commit that changes none of them may be left out.
    fn commits(&self, prefixes: &[&str]) -> Result<Vec<HistoryCommit>, String>;
    /// Whether a trunk tip can be found at all. `settled` refuses to answer without one: an empty list there
    /// would read as "nothing is settled" rather than "the history is unavailable".
    fn has_trunk(&self) -> Result<bool, String> {
        Ok(true)
    }
    /// The text of `path` at `commit`; `None` when the file is absent, not a blob, or not readable text.
    fn blob(&self, commit: &str, path: &str) -> Result<Option<String>, String>;
    /// Reads the `(commit, path)` files a walk is about to ask for in one go, so `blob` answers them without a read
    /// each. A history that cannot group its reads ignores it.
    fn prefetch(&self, _reads: &[(&str, &str)]) -> Result<(), String> {
        Ok(())
    }
}

/// Reads the discussion states of one history.
pub struct DiscussionSource<H: DiscussionHistory> {
    history: H,
}

impl<H: DiscussionHistory> DiscussionSource<H> {
    pub fn new(history: H) -> Self {
        Self { history }
    }

    /// Every flip whose commit time lies in the window, oldest first. The whole history is walked: a flip's `from`
    /// is the state before it, so the window only filters what is returned.
    pub fn records(&self, window: &Window) -> Result<Vec<Record>, String> {
        let window = ParsedWindow::parse(window)?;
        Ok(self.walk(&window)?.0)
    }

    /// The directory names (`ds-<id>-<topic>`) of the discussions whose state on the trunk now is `settled`: the
    /// standing fact the flips lead to, so a flip nobody consumed is still found. A discussion whose file is gone
    /// from the newest commit read is not listed.
    pub fn settled(&self) -> Result<Vec<String>, String> {
        self.settled_on_record(|_| None)
    }

    /// [`Self::settled`] judged by the state the work-item record holds of a discussion, where `recorded` answers one
    /// for its directory: the record is the authority, and the trunk's marker counts only for a discussion it does
    /// not know. A discussion the record calls settled is listed whether or not its file ever had a marker.
    pub fn settled_on_record(
        &self,
        recorded: impl Fn(&str) -> Option<String>,
    ) -> Result<Vec<String>, String> {
        if !self.history.has_trunk()? {
            return Err("discussion-trunk-unavailable".to_owned());
        }
        let (_, states, files) = self.walk(&ParsedWindow::parse(&Window::default())?)?;
        let mut dirs: Vec<String> = files
            .iter()
            .filter_map(|(path, subject)| {
                let dir = dir_of(path)?;
                let marked = || {
                    states
                        .get(subject)
                        .filter(|(_, marked_at)| marked_at == path)
                        .map(|(state, _)| state.clone())
                };
                (recorded(dir).or_else(marked)? == SETTLED_STATE).then(|| dir.to_owned())
            })
            .collect();
        dirs.sort();
        dirs.dedup();
        Ok(dirs)
    }

    /// The flips inside `window`; the last marked state of each subject with the path that stated it; and every
    /// discussion file the newest commit read still holds, by path, marked or not.
    #[allow(clippy::type_complexity)]
    fn walk(
        &self,
        window: &ParsedWindow,
    ) -> Result<
        (
            Vec<Record>,
            HashMap<String, (String, String)>,
            HashMap<String, String>,
        ),
        String,
    > {
        let prefixes = [
            fgos_convention::discussion_root(),
            PRE_MIGRATION_DISCUSSION_ROOT,
            "plans/reports",
        ];
        let commits = self.history.commits(&prefixes)?;
        let changed: Vec<(&str, &str)> = commits
            .iter()
            .flat_map(|c| {
                c.changes
                    .iter()
                    .filter(|change| subject_of(&change.path).is_some())
                    .map(|change| (c.sha.as_str(), change.path.as_str()))
            })
            .collect();
        self.history.prefetch(&changed)?;
        let mut states: HashMap<String, (String, String)> = HashMap::new();
        let mut files: HashMap<String, String> = HashMap::new();
        let mut out = Vec::new();
        for commit in &commits {
            for change in &commit.changes {
                let Some(subject) = subject_of(&change.path) else {
                    continue;
                };
                let text = self.history.blob(&commit.sha, &change.path)?;
                if text.is_some() {
                    files.insert(change.path.clone(), subject.to_owned());
                }
                let marker = text.and_then(|text| marker_of(&text));
                if let Some(source) = &change.from {
                    // A rename is the same discussion under a new name: no flip, the state moves with it.
                    let carried =
                        subject_of(source).and_then(|old| states.get(old).map(|s| s.0.clone()));
                    if let Some(state) = marker.or(carried) {
                        states.insert(subject.to_owned(), (state, change.path.clone()));
                    }
                    continue;
                }
                let previous = states.get(subject).map(|s| s.0.clone());
                let Some(state) = marker else {
                    continue; // Absent or unreadable marker: the previous state stands.
                };
                let from = previous.unwrap_or_else(|| NONE_STATE.to_owned());
                states.insert(subject.to_owned(), (state.clone(), change.path.clone()));
                if from == state || !window.contains(commit.ts_ms) {
                    continue;
                }
                let Some(ts) = rfc3339_utc(commit.ts_ms) else {
                    continue;
                };
                out.push(record(&commit.sha, &change.path, subject, ts, &from, state));
            }
        }
        // A discussion the newest commit read no longer holds is not standing.
        if let Some(tip) = commits.last() {
            let mut gone = Vec::new();
            let standing: Vec<(&str, &str)> = files
                .keys()
                .map(|path| (tip.sha.as_str(), path.as_str()))
                .collect();
            self.history.prefetch(&standing)?;
            for path in files.keys() {
                if self.history.blob(&tip.sha, path)?.is_none() {
                    gone.push(path.clone());
                }
            }
            for path in gone {
                files.remove(&path);
            }
        }
        Ok((out, states, files))
    }
}

impl<H: DiscussionHistory + Send + Sync> RecordSource for DiscussionSource<H> {
    fn source_id(&self) -> &'static str {
        SOURCE_ID
    }

    fn kinds(&self) -> &[&str] {
        &[DISCUSSION_STATUS_KIND]
    }

    fn records(&self, _root: &Path, w: &Window) -> Result<Vec<Record>, SourceError> {
        DiscussionSource::records(self, w).map_err(|message| SourceError::ReadFailed {
            source_id: SOURCE_ID,
            message,
        })
    }
}

fn record(sha: &str, path: &str, subject: &str, ts: String, from: &str, to: String) -> Record {
    Record {
        v: RECORD_VERSION,
        id: format!("{path}@{sha}"),
        kind: DISCUSSION_STATUS_KIND.to_owned(),
        ts,
        end_ts: None,
        subject: SubjectRef {
            kind: "discussion".to_owned(),
            id: subject.to_owned(),
        },
        refs: Vec::new(),
        attrs: BTreeMap::from([
            (ATTR_FROM.to_owned(), AttrValue::Str(from.to_owned())),
            (ATTR_TO.to_owned(), AttrValue::Str(to)),
            (ATTR_PATH.to_owned(), AttrValue::Str(path.to_owned())),
        ]),
        measures: BTreeMap::new(),
        basis: Basis::Derived,
        origin: Origin {
            source: SOURCE_ID.to_owned(),
            component: Some("host".to_owned()),
            ..Origin::default()
        },
        detail: None,
        redaction: None,
    }
}

/// History-only: git history keeps the pre-migration discussion paths for good, so the walk must still read them.
const PRE_MIGRATION_DISCUSSION_ROOT: &str = "docs/discussions";

/// The topic of a discussion directory: the name after its `ds-<10 characters>-` id, or the whole name for a
/// directory that has none.
pub fn topic_of_dir(name: &str) -> &str {
    match name.strip_prefix("ds-") {
        Some(rest) if rest.len() > 11 && rest.as_bytes()[10] == b'-' => &rest[11..],
        _ => name,
    }
}

/// Whether a plan of `plans` names the discussion in directory `dir` in its `source`: by its directory, or by its
/// topic under any root. A named discussion is planned; it needs no planner.
pub fn named_by_plan(dir: &str, plans: &[crate::portfolio::Plan]) -> bool {
    let topic = topic_of_dir(dir);
    plans.iter().any(|p| {
        p.source
            .iter()
            .any(|s| discussion_dir(s) == Some(dir) || source_topic(s) == Some(topic))
    })
}

/// The discussion directory a plan's `source` entry names (`plans/discussions/<dir>/...`).
pub fn discussion_dir(source: &str) -> Option<&str> {
    let mut parts = source.split('/');
    parts.by_ref().find(|p| *p == "discussions")?;
    parts.next().filter(|d| !d.is_empty())
}

/// The topic of the discussion a plan's `source` entry names, whichever root its `DISCUSSION.md` sits under
/// (`plans/discussions/`, `docs/discussions/` or `docs/history/`): older plans name it by an old path.
pub fn source_topic(source: &str) -> Option<&str> {
    let (dir_path, file) = source.rsplit_once('/')?;
    if file != DISCUSSION_FILE {
        return None;
    }
    let (root, dir) = dir_path.rsplit_once('/')?;
    let known = [
        fgos_convention::discussion_root(),
        PRE_MIGRATION_DISCUSSION_ROOT,
        "docs/history",
    ];
    let under_root = known
        .iter()
        .any(|r| root == *r || root.ends_with(&format!("/{r}")));
    (under_root && !dir.is_empty()).then(|| topic_of_dir(dir))
}

/// The discussion directory name of a `DISCUSSION.md` path under a discussion root.
fn dir_of(path: &str) -> Option<&str> {
    let rest = [
        fgos_convention::discussion_root(),
        PRE_MIGRATION_DISCUSSION_ROOT,
    ]
    .into_iter()
    .find_map(|root| path.strip_prefix(root)?.strip_prefix('/'))?;
    rest.split_once('/').map(|(dir, _)| dir)
}

/// The discussion a path belongs to: the topic of its directory under a discussion root, or the stem of a shaping
/// report.
fn subject_of(path: &str) -> Option<&str> {
    let under_root = [
        fgos_convention::discussion_root(),
        PRE_MIGRATION_DISCUSSION_ROOT,
    ]
    .into_iter()
    .find_map(|root| path.strip_prefix(root)?.strip_prefix('/'));
    if let Some(rest) = under_root {
        let (dir, file) = rest.split_once('/')?;
        return (file == DISCUSSION_FILE && !dir.is_empty()).then(|| topic_of_dir(dir));
    }
    let rest = path.strip_prefix("plans/reports/")?;
    let stem = rest.strip_suffix(".md")?;
    (rest.starts_with("shaping-") && !stem.contains('/')).then_some(stem)
}

/// The `status:` of a leading frontmatter block, when the value is one word.
fn frontmatter_status(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    for line in lines {
        if line.trim_end() == "---" {
            return None;
        }
        if let Some(value) = line.strip_prefix("status:") {
            let value = value.trim().trim_matches('"');
            let word = !value.is_empty()
                && value
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '-');
            return word.then(|| value.to_owned());
        }
    }
    None
}

/// The state of a discussion: its frontmatter `status:`, else `discussion: <state>` alone on one of the first lines.
fn marker_of(text: &str) -> Option<String> {
    if let Some(status) = frontmatter_status(text) {
        return Some(status);
    }
    text.lines().take(MARKER_LINES).find_map(|line| {
        let value = line.strip_prefix("discussion:")?.trim();
        let word = !value.is_empty() && value.chars().all(|c| c.is_alphanumeric() || c == '_');
        word.then(|| value.to_owned())
    })
}

fn rfc3339_utc(ms: i64) -> Option<String> {
    // Pre-epoch commit times have no record instant; the civil date comes from the identity crate's one helper.
    let secs = u64::try_from(ms.div_euclid(1000)).ok()?;
    let millis = u32::try_from(ms.rem_euclid(1000)).ok()?;
    Some(fgos_identity::text::iso_utc(secs, millis))
}

/// The trunk history of the repository holding the project root, read through the Git component door.
/// `state_root` is the Git door's state directory; `None` is this process's own state root, the production choice.
pub struct GitDiscussionHistory {
    driver: GitDriver,
    repo: RepoHandle,
    /// The files already read, by `(commit, path)`; a commit's file never changes.
    held: Mutex<HashMap<(String, String), Option<String>>>,
}

impl GitDiscussionHistory {
    /// `None` outside a repository.
    pub fn open(root: &Path, state_root: Option<PathBuf>) -> Result<Option<Self>, String> {
        let Some(state_root) = state_root else {
            return Ok(GitDriver::open_at(root)
                .map_err(|e| e.cause)?
                .map(|(driver, repo)| Self {
                    driver,
                    repo,
                    held: Mutex::default(),
                }));
        };
        let driver = GitDriver::new(&state_root).map_err(|e| e.cause)?;
        Ok(
            match driver.resolve_repo(root, root).map_err(|e| e.cause)? {
                ResolveRepo::Repository(repo) => Some(Self {
                    driver,
                    repo,
                    held: Mutex::default(),
                }),
                ResolveRepo::NotARepository => None,
            },
        )
    }

    fn resolve(&self, name: &str) -> Result<Option<Oid>, String> {
        let Ok(name) = RefName::parse(name) else {
            return Ok(None);
        };
        Ok(
            match self
                .driver
                .resolve_ref(&self.repo, &name)
                .map_err(|e| e.cause)?
            {
                RefValue::Direct(oid) => Some(oid),
                _ => None,
            },
        )
    }

    /// The trunk read through the Git door, with its local and remote-tracking twins in preference order. A trunk
    /// the door found only as the main checkout's attached branch is not trusted (it can be a side branch): no tips.
    fn trunk_candidates(&self) -> Result<Vec<Oid>, String> {
        let trunk = match self
            .driver
            .resolve_trunk(&self.repo, None)
            .map_err(|e| e.cause)?
        {
            TrunkFact::Known { trunk, source } if source != TrunkSource::AttachedHead => trunk,
            _ => return Ok(Vec::new()),
        };
        let trunk = trunk.as_str();
        let names = match trunk.strip_prefix("refs/remotes/") {
            Some(rest) => match rest.split_once('/') {
                Some((_, branch)) => vec![format!("refs/heads/{branch}"), trunk.to_owned()],
                None => vec![trunk.to_owned()],
            },
            None => vec![trunk.to_owned()],
        };
        let mut tips: Vec<Oid> = Vec::new();
        for name in names {
            if let Some(oid) = self.resolve(&name)? {
                if !tips.iter().any(|t| t.as_str() == oid.as_str()) {
                    tips.push(oid);
                }
            }
        }
        Ok(tips)
    }

    /// The trunk tip: the local trunk branch unless a later candidate carries it (is ahead of it).
    fn trunk_tip(&self) -> Result<Option<Oid>, String> {
        let tips = self.trunk_candidates()?;
        let Some((first, rest)) = tips.split_first() else {
            return Ok(None);
        };
        let mut best = first.clone();
        for tip in rest {
            let ahead = |a: &Oid, b: &Oid| -> Result<bool, String> {
                Ok(self
                    .driver
                    .count_commits(&self.repo, a, Some(b))
                    .map_err(|e| e.cause)?
                    > 0)
            };
            if ahead(tip, &best)? && !ahead(&best, tip)? {
                best = tip.clone();
            }
        }
        Ok(Some(best))
    }
}

impl DiscussionHistory for GitDiscussionHistory {
    fn has_trunk(&self) -> Result<bool, String> {
        Ok(self.trunk_tip()?.is_some())
    }

    fn commits(&self, prefixes: &[&str]) -> Result<Vec<HistoryCommit>, String> {
        let Some(tip) = self.trunk_tip()? else {
            return Ok(Vec::new());
        };
        let walked = self
            .driver
            .walk_changes(
                &self.repo,
                &WalkChanges {
                    tips: &[tip],
                    first_parent: true,
                    since: None,
                    paths: prefixes,
                    renames: true,
                    max_commits: WALK_COMMITS,
                    max_bytes: WALK_BYTES,
                },
            )
            .map_err(|e| e.cause)?;
        if walked.truncated {
            return Err("discussion-history-truncated".to_owned());
        }
        Ok(walked
            .commits
            .iter()
            .rev()
            .map(|commit| HistoryCommit {
                sha: commit.oid.as_str().to_owned(),
                ts_ms: commit.commit_time * 1000,
                changes: commit
                    .changes
                    .iter()
                    .filter(|change| change.status != b'D')
                    .filter_map(|change| {
                        Some(PathChange {
                            path: String::from_utf8(change.path.clone()).ok()?,
                            from: change
                                .from
                                .as_ref()
                                .and_then(|from| String::from_utf8(from.clone()).ok()),
                        })
                    })
                    .collect(),
            })
            .collect())
    }
    fn prefetch(&self, reads: &[(&str, &str)]) -> Result<(), String> {
        let asked = reads
            .iter()
            .map(|(commit, path)| {
                let oid =
                    Oid::parse(commit, self.repo.object_format()).map_err(|_| "invalid-oid")?;
                Ok((oid, vec![path.as_bytes().to_vec()]))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let answers = self
            .driver
            .read_paths_at_many(&self.repo, &asked, FILE_BYTES)
            .map_err(|e| e.cause)?;
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        for ((commit, path), answer) in reads.iter().zip(answers) {
            held.insert(((*commit).to_owned(), (*path).to_owned()), text_of(answer));
        }
        Ok(())
    }

    fn blob(&self, commit: &str, path: &str) -> Result<Option<String>, String> {
        let key = (commit.to_owned(), path.to_owned());
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(text) = held.get(&key) {
            return Ok(text.clone());
        }
        drop(held);
        let oid = Oid::parse(commit, self.repo.object_format()).map_err(|_| "invalid-oid")?;
        let reads: Vec<PathRead> = self
            .driver
            .read_paths_at(&self.repo, &oid, &[path.as_bytes().to_vec()], FILE_BYTES)
            .map_err(|e| e.cause)?;
        Ok(text_of(reads))
    }
}

/// The text of the first answered path; `None` when it is absent, not a blob, or not readable text.
fn text_of(reads: Vec<PathRead>) -> Option<String> {
    match reads.into_iter().next().map(|r| r.value) {
        Some(PathValue::Blob(bytes)) => String::from_utf8(bytes).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_is_read_from_the_first_lines_only() {
        assert_eq!(
            marker_of("# t\n\ndiscussion: settled\n"),
            Some("settled".into())
        );
        assert_eq!(marker_of("discussion: settled extra\n"), None);
        let late = format!("{}discussion: draft\n", "x\n".repeat(MARKER_LINES));
        assert_eq!(marker_of(&late), None);
    }

    #[test]
    fn subject_is_the_discussion_dir_or_the_report_stem() {
        assert_eq!(subject_of("plans/reports/shaping-x.md"), Some("shaping-x"));
        assert_eq!(
            subject_of("plans/discussions/ds-abcdefghij-a/b/DISCUSSION.md"),
            None
        );
        assert_eq!(subject_of("docs/discussions/a/DISCUSSION.md"), Some("a"));
        assert_eq!(
            subject_of("plans/discussions/ds-abcdefghij-a/DISCUSSION.md"),
            Some("a")
        );
        assert_eq!(
            subject_of("plans/discussions/ds-abcdefghij-a/QUESTIONS.md"),
            None
        );
        assert_eq!(subject_of("plans/discussionsx/a/DISCUSSION.md"), None);
        assert_eq!(
            frontmatter_status("---\nid: ds-abcdefghij\nstatus: settled\n---\n\nbody\n"),
            Some("settled".into())
        );
        assert_eq!(
            marker_of("---\nstatus: open\n---\ndiscussion: settled\n"),
            Some("open".into())
        );
        assert_eq!(subject_of("plans/reports/other.md"), None);
    }

    /// One trunk commit that holds one discussion file.
    struct OneFile(&'static str);

    impl DiscussionHistory for OneFile {
        fn commits(&self, _: &[&str]) -> Result<Vec<HistoryCommit>, String> {
            Ok(vec![HistoryCommit {
                sha: "c1".to_owned(),
                ts_ms: 1,
                changes: vec![PathChange {
                    path: "plans/discussions/ds-abcdefghij-a/DISCUSSION.md".to_owned(),
                    from: None,
                }],
            }])
        }
        fn blob(&self, _: &str, _: &str) -> Result<Option<String>, String> {
            Ok(Some(self.0.to_owned()))
        }
    }

    // No other test reads a discussion whose marker contradicts the record.
    #[test]
    fn a_recorded_discussion_state_beats_a_wrong_marker_both_ways() {
        let settled = |marker: &'static str, recorded: &str| {
            DiscussionSource::new(OneFile(marker))
                .settled_on_record(|_| Some(recorded.to_owned()))
                .unwrap()
        };
        assert_eq!(
            settled("discussion: open\n", "settled"),
            ["ds-abcdefghij-a"]
        );
        assert!(settled("discussion: settled\n", "open").is_empty());
        assert_eq!(settled("# never marked\n", "settled"), ["ds-abcdefghij-a"]);
    }

    #[test]
    fn timestamp_formats_utc_with_millis() {
        assert_eq!(
            rfc3339_utc(1_700_000_000_123).as_deref(),
            Some("2023-11-14T22:13:20.123Z")
        );
    }
}
