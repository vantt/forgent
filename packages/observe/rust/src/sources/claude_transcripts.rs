//! Claude Code transcripts observation source (Lane A2 - Phase F2).

use crate::{Observation, ObservationSource, SourceError, Subject, SubjectKind, Window};
use fgos_host_runtime::civil_time::{parse_iso_prefix_secs, parse_rfc3339_millis};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct FastLine<'a> {
    #[serde(borrow)]
    timestamp: Option<&'a str>,
    // A Windows path is written with escaped backslashes, which cannot be borrowed from the line.
    #[serde(borrow)]
    cwd: Option<std::borrow::Cow<'a, str>>,
    #[serde(borrow)]
    session_id: Option<&'a str>,
    #[serde(borrow, rename = "sessionId")]
    session_id_camel: Option<&'a str>,
    message: Option<FastMessage<'a>>,
}

#[derive(Deserialize)]
struct FastMessage<'a> {
    #[serde(borrow)]
    id: Option<&'a str>,
    #[serde(borrow)]
    model: Option<&'a str>,
    #[serde(borrow)]
    timestamp: Option<&'a str>,
    // A Windows path is written with escaped backslashes, which cannot be borrowed from the line.
    #[serde(borrow)]
    cwd: Option<std::borrow::Cow<'a, str>>,
    usage: Option<FastUsage>,
}

#[derive(Deserialize)]
struct FastUsage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
}
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// A kept session folder of one agent run (a head's or worker's transcript copy), given by the composition root:
/// Observe never reads the run-directory layout or envelopes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunTranscriptRoot {
    /// The folder holding the kept transcripts: the `.jsonl` files in it or in its subfolders.
    pub session_dir: PathBuf,
    pub assignment_id: String,
    /// The run's session persona; none for a worker's run.
    pub persona: Option<String>,
    /// The wall-clock instant the run launched, in epoch milliseconds.
    pub launched_ms: i64,
}

#[derive(Default)]
pub struct ClaudeTranscriptsSource {
    /// Claude config directories to read; none means this process's own (`CLAUDE_CONFIG_DIR`, else the home one).
    config_dirs: Option<Vec<PathBuf>>,
    run_roots: Vec<RunTranscriptRoot>,
}

impl ClaudeTranscriptsSource {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the given config directories, and the run roots' kept transcripts for first turns.
    pub fn with_roots(config_dirs: Vec<PathBuf>, run_roots: Vec<RunTranscriptRoot>) -> Self {
        Self {
            config_dirs: Some(config_dirs),
            run_roots,
        }
    }

    fn claude_dirs(&self) -> Vec<PathBuf> {
        match &self.config_dirs {
            Some(dirs) => dirs.clone(),
            None => fgos_identity::cli_dirs::claude_config_dir(
                std::env::var_os("HOME").as_deref(),
                std::env::var_os("CLAUDE_CONFIG_DIR").as_deref(),
            )
            .into_iter()
            .collect(),
        }
    }

    /// Every transcript directory of this project under the configured Claude directories.
    fn matching_dirs(&self, root: &Path) -> Result<Vec<PathBuf>, SourceError> {
        let mut dirs = Vec::new();
        for claude_dir in self.claude_dirs() {
            dirs.extend(
                project_transcript_dirs(&claude_dir, root)
                    .map_err(|err| SourceError::Io("claude-transcripts", err))?,
            );
        }
        Ok(dirs)
    }
}

/// The path as the CLI records it in a transcript and encodes it in a directory name: resolved, and on Windows
/// without the verbatim `\\?\` prefix `canonicalize` adds (a transcript's `cwd` is `C:\...`).
pub(crate) fn canonical_path(path: &Path) -> PathBuf {
    fgos_git::plain_path(&path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

/// Helper to get valid project and worktree paths from git.
fn get_valid_cwds(root: &Path) -> Vec<PathBuf> {
    let mut cwds = vec![canonical_path(root)];

    // The other worktrees of this repository, as the Git component lists them.
    for path in listed_worktrees(root) {
        let canon = canonical_path(&path);
        if !cwds.contains(&canon) {
            cwds.push(canon);
        }
    }
    cwds
}

/// Every worktree path the repository at `root` registers; empty when it is
/// not a repository or the listing is refused.
fn listed_worktrees(root: &Path) -> Vec<PathBuf> {
    let Some((driver, repo)) = crate::sources::repo::open_repository(root) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    let mut cursor = None;
    loop {
        let Ok(page) = driver.list_worktrees(&repo, cursor, 4096) else {
            return paths;
        };
        paths.extend(
            page.entries
                .into_iter()
                .map(|row| path_from_bytes(row.path)),
        );
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => return paths,
        }
    }
}

#[cfg(unix)]
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_vec(bytes))
}

#[cfg(not(unix))]
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(&bytes).into_owned())
}

/// Encodes a project dir the way the CLI names its transcript directory: `/`, `\`, `:` and `.` become `-`
/// (`C:\Users\me\p` is `C--Users-me-p`).
pub fn encode_project_dir(path: &Path) -> String {
    let s = path.to_string_lossy();
    let mut encoded = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '/' | '\\' | ':' | '.') {
            encoded.push('-');
        } else {
            encoded.push(c);
        }
    }
    encoded
}

/// The Claude config directories whose `projects/` a confined reader may scan, joined with `:`. Set by the
/// confinement grant `project-transcripts`, which binds this project's transcript directories of each of them
/// read-only; an empty value names none.
pub const TRANSCRIPT_CONFIG_DIRS_ENV: &str = "FGOS_TRANSCRIPT_CONFIG_DIRS";

/// The transcript directories of the project at `root` under `claude_dir`: its own, each registered worktree's, and
/// the `--claude-worktrees-` ones beside it. None when `claude_dir` holds no `projects` directory.
pub fn project_transcript_dirs(claude_dir: &Path, root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let projects_dir = claude_dir.join("projects");
    if !projects_dir.is_dir() {
        return Ok(Vec::new());
    }
    let root_canon = canonical_path(root);
    let worktree_prefix = format!("{}--claude-worktrees-", encode_project_dir(&root_canon));
    let valid_enc_names: HashSet<String> = get_valid_cwds(&root_canon)
        .iter()
        .map(|cwd| encode_project_dir(cwd))
        .collect();
    let mut matching = Vec::new();
    for entry in std::fs::read_dir(&projects_dir)?.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if valid_enc_names.contains(&name) || name.starts_with(&worktree_prefix) {
            matching.push(p);
        }
    }
    Ok(matching)
}

/// A file last written more than a day before the window opens holds nothing inside it (the day is a buffer for
/// timezone and clock skew).
fn file_older_than_window(entry: &std::fs::DirEntry, w: &Window) -> bool {
    let Some(since_secs) = w.since.as_deref().and_then(parse_iso_prefix_secs) else {
        return false;
    };
    let mtime_secs = entry
        .metadata()
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|mtime| mtime.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|dur| dur.as_secs() as i64);
    mtime_secs.is_some_and(|mtime| mtime < since_secs - 86400)
}

/// One deduplicated assistant message with its usage, as read from a transcript.
pub(crate) struct Message {
    pub ts: String,
    pub ms: i64,
    pub session_id: String,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read: u64,
    pub cache_creation: u64,
}

impl ClaudeTranscriptsSource {
    /// Every usage message of this project's transcripts inside the window, oldest first.
    pub(crate) fn scan(&self, root: &Path, w: &Window) -> Result<Vec<Message>, SourceError> {
        self.scan_with_activity(root, w, None)
    }

    /// Like `scan`; when `activity` is given it also receives, per session, the newest instant of every
    /// timestamped transcript line in the given activity window (prompts and tool results included, not only usage lines).
    pub(crate) fn scan_with_activity(
        &self,
        root: &Path,
        w: &Window,
        mut activity: Option<(&mut BTreeMap<String, i64>, crate::time::ParsedWindow)>,
    ) -> Result<Vec<Message>, SourceError> {
        let window =
            crate::time::ParsedWindow::parse(w).map_err(|message| SourceError::ReadFailed {
                source_id: "claude-transcripts",
                message,
            })?;
        let root_canon = canonical_path(root);
        let valid_cwds = get_valid_cwds(&root_canon);
        let matching_dirs = self.matching_dirs(root)?;

        let mut messages = Vec::new();
        let mut seen_message_ids: HashSet<String> = HashSet::new();

        for proj_dir in matching_dirs {
            let files = match std::fs::read_dir(&proj_dir) {
                Ok(f) => f,
                Err(_) => continue,
            };

            for file_entry in files {
                let file_entry = match file_entry {
                    Ok(fe) => fe,
                    Err(_) => continue,
                };
                let path = file_entry.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
                    continue;
                }

                if file_older_than_window(&file_entry, w) {
                    continue;
                }

                let file = match File::open(&path) {
                    Ok(f) => f,
                    Err(_) => continue,
                };

                let reader = BufReader::with_capacity(128 * 1024, file);
                for line in reader.lines() {
                    let line = match line {
                        Ok(l) => l,
                        Err(_) => continue,
                    };
                    let line = line.trim();
                    if line.is_empty() || (activity.is_none() && !line.contains("\"usage\"")) {
                        continue;
                    }

                    let parsed: FastLine = match serde_json::from_str(line) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };

                    // Check cwd of record
                    let record_cwd = parsed
                        .cwd
                        .or(parsed.message.as_ref().and_then(|m| m.cwd.clone()));
                    if let Some(rcwd) = record_cwd {
                        let path_rcwd = Path::new(&*rcwd);
                        if !valid_cwds.iter().any(|v| path_rcwd.starts_with(v)) {
                            continue;
                        }
                    }

                    let Some(ts_str) = parsed
                        .timestamp
                        .or(parsed.message.as_ref().and_then(|m| m.timestamp))
                    else {
                        continue;
                    };
                    let Some(ms) = parse_rfc3339_millis(ts_str) else {
                        continue;
                    };
                    if !window.contains(ms) {
                        continue;
                    }
                    let session_id = parsed.session_id_camel.or(parsed.session_id).unwrap_or("");
                    if let Some((activity, _)) =
                        activity.as_mut().filter(|(_, only)| only.contains(ms))
                    {
                        let slot = activity.entry(session_id.to_owned()).or_insert(ms);
                        *slot = (*slot).max(ms);
                    }

                    let Some(msg) = &parsed.message else { continue };
                    let Some(usage) = &msg.usage else { continue };

                    // Dedupe by message.id
                    let msg_id = match msg.id {
                        Some(id) => id,
                        None => continue,
                    };

                    if seen_message_ids.contains(msg_id) {
                        continue;
                    }
                    seen_message_ids.insert(msg_id.to_string());
                    messages.push(Message {
                        ts: ts_str.to_string(),
                        ms,
                        session_id: session_id.to_string(),
                        model: msg.model.unwrap_or("unknown").to_string(),
                        input_tokens: usage.input_tokens.unwrap_or(0),
                        output_tokens: usage.output_tokens.unwrap_or(0),
                        cache_read: usage.cache_read_input_tokens.unwrap_or(0),
                        cache_creation: usage.cache_creation_input_tokens.unwrap_or(0),
                    });
                }
            }
        }

        messages.sort_by_key(|m| m.ms);
        Ok(messages)
    }
}

/// One line of a transcript as the first-turn pass reads it.
#[derive(Deserialize)]
struct TurnLine<'a> {
    #[serde(borrow)]
    timestamp: Option<&'a str>,
    #[serde(borrow)]
    cwd: Option<std::borrow::Cow<'a, str>>,
    #[serde(borrow, rename = "sessionId")]
    session_id: Option<&'a str>,
    #[serde(borrow, rename = "type")]
    entry_type: Option<&'a str>,
    #[serde(rename = "isSidechain")]
    is_sidechain: Option<bool>,
    message: Option<TurnMessage<'a>>,
}

#[derive(Deserialize)]
struct TurnMessage<'a> {
    #[serde(borrow)]
    model: Option<&'a str>,
    usage: Option<FastUsage>,
    content: Option<Value>,
}

/// The UTF-8 length of the text a user entry carries: a plain string, or the text blocks of a block list.
fn user_text_bytes(content: &Value) -> u64 {
    match content {
        Value::String(text) => text.len() as u64,
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|b| b.get("text").and_then(Value::as_str))
            .map(|t| t.len() as u64)
            .sum(),
        _ => 0,
    }
}

/// A session's first model call: its input tokens, and where the transcript was kept.
pub(crate) struct FirstTurn {
    pub session_id: String,
    pub ms: i64,
    pub model: String,
    pub input_tokens: u64,
    pub cache_read: u64,
    pub cache_creation: u64,
    pub first_user_bytes: u64,
    /// The run root the file came from; none for a config-directory file.
    pub run: Option<RunTranscriptRoot>,
}

/// Reads one transcript up to its first non-sidechain usage line. `valid_cwds` filters lines by their `cwd`;
/// a run's kept transcript belongs to the project by its location and is not filtered.
fn first_turn_of(path: &Path, valid_cwds: Option<&[PathBuf]>) -> Option<FirstTurn> {
    let reader = BufReader::with_capacity(128 * 1024, File::open(path).ok()?);
    let mut first_user_bytes = None;
    for line in reader.lines() {
        let Ok(line) = line else { continue };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(parsed) = serde_json::from_str::<TurnLine>(line) else {
            continue;
        };
        if let (Some(valid), Some(cwd)) = (valid_cwds, parsed.cwd.as_deref()) {
            if !valid.iter().any(|v| Path::new(cwd).starts_with(v)) {
                continue;
            }
        }
        if parsed.is_sidechain == Some(true) {
            continue;
        }
        let Some(message) = &parsed.message else {
            continue;
        };
        if parsed.entry_type == Some("user") && first_user_bytes.is_none() {
            first_user_bytes = Some(message.content.as_ref().map_or(0, user_text_bytes));
        }
        let Some(usage) = &message.usage else {
            continue;
        };
        let ts = parsed.timestamp?;
        return Some(FirstTurn {
            session_id: parsed
                .session_id
                .map(str::to_owned)
                .or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()))?,
            ms: parse_rfc3339_millis(ts)?,
            model: message.model.unwrap_or("unknown").to_owned(),
            input_tokens: usage.input_tokens.unwrap_or(0),
            cache_read: usage.cache_read_input_tokens.unwrap_or(0),
            cache_creation: usage.cache_creation_input_tokens.unwrap_or(0),
            first_user_bytes: first_user_bytes.unwrap_or(0),
            run: None,
        });
    }
    None
}

/// The `.jsonl` files of a run's session folder: directly in it or one subfolder down.
fn kept_transcripts(session_dir: &Path) -> Vec<std::fs::DirEntry> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(session_dir) else {
        return files;
    };
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            if let Ok(inner) = std::fs::read_dir(entry.path()) {
                files.extend(inner.flatten());
            }
        } else {
            files.push(entry);
        }
    }
    files.retain(|f| f.path().extension().and_then(|e| e.to_str()) == Some("jsonl"));
    files
}

impl ClaudeTranscriptsSource {
    /// One first turn per session id whose first call is inside the window, oldest first. A session kept in
    /// several run roots (a resumed head copies its file) comes from the root launched earliest; a run root's copy
    /// wins over a config-directory one. The first call is the session's own, wherever the window starts.
    pub(crate) fn first_turns(
        &self,
        root: &Path,
        w: &Window,
    ) -> Result<Vec<FirstTurn>, SourceError> {
        let window =
            crate::time::ParsedWindow::parse(w).map_err(|message| SourceError::ReadFailed {
                source_id: "claude-transcripts",
                message,
            })?;
        let valid_cwds = get_valid_cwds(&canonical_path(root));
        let mut best: BTreeMap<String, FirstTurn> = BTreeMap::new();
        let mut keep = |turn: FirstTurn| {
            let rank = |t: &FirstTurn| match &t.run {
                Some(run) => (0, run.launched_ms),
                None => (1, 0),
            };
            match best.get(&turn.session_id) {
                Some(held) if rank(held) <= rank(&turn) => {}
                _ => {
                    best.insert(turn.session_id.clone(), turn);
                }
            }
        };
        for dir in self.matching_dirs(root)? {
            let Ok(files) = std::fs::read_dir(&dir) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if path.extension().and_then(|e| e.to_str()) != Some("jsonl")
                    || file_older_than_window(&file, w)
                {
                    continue;
                }
                if let Some(turn) = first_turn_of(&path, Some(&valid_cwds)) {
                    keep(turn);
                }
            }
        }
        for run in &self.run_roots {
            for file in kept_transcripts(&run.session_dir) {
                if file_older_than_window(&file, w) {
                    continue;
                }
                if let Some(mut turn) = first_turn_of(&file.path(), None) {
                    turn.run = Some(run.clone());
                    keep(turn);
                }
            }
        }
        let mut turns: Vec<FirstTurn> = best
            .into_values()
            .filter(|t| window.contains(t.ms))
            .collect();
        turns.sort_by_key(|t| t.ms);
        Ok(turns)
    }
}

impl ObservationSource for ClaudeTranscriptsSource {
    fn source_id(&self) -> &'static str {
        "claude-transcripts"
    }

    fn observations(&self, root: &Path, w: &Window) -> Result<Vec<Observation>, SourceError> {
        Ok(self
            .scan(root, w)?
            .into_iter()
            .map(|m| {
                let mut attrs = serde_json::Map::new();
                attrs.insert("sessionId".to_string(), Value::String(m.session_id));
                attrs.insert("model".to_string(), Value::String(m.model));
                attrs.insert("input_tokens".to_string(), Value::from(m.input_tokens));
                attrs.insert("output_tokens".to_string(), Value::from(m.output_tokens));
                attrs.insert("cache_read".to_string(), Value::from(m.cache_read));
                attrs.insert("cache_creation".to_string(), Value::from(m.cache_creation));
                Observation {
                    ts: m.ts,
                    subject: Subject {
                        kind: SubjectKind::Case,
                        // Assigned later from the time window.
                        id: String::new(),
                    },
                    kind: "llm.usage".to_string(),
                    attrs,
                    source: "claude-transcripts",
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    /// A path as a transcript records it inside JSON text: resolved, plain, with `\` escaped.
    fn json_path(path: &Path) -> String {
        canonical_path(path).to_str().unwrap().replace('\\', "\\\\")
    }

    #[test]
    fn test_encode_project_dir() {
        let p = Path::new("/home/vantt/projects/forgentX");
        assert_eq!(encode_project_dir(p), "-home-vantt-projects-forgentX");
        let p2 = Path::new("/var/data.test/repo");
        assert_eq!(encode_project_dir(p2), "-var-data-test-repo");
    }

    #[test]
    fn test_claude_transcripts_dedupe_and_filter() {
        let temp_dir =
            std::env::temp_dir().join(format!("test_claude_transcripts_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        let home_dir = temp_dir.join("home");
        let project_root = temp_dir.join("project");
        fs::create_dir_all(&project_root).unwrap();
        let project_root = canonical_path(&project_root);

        let enc = encode_project_dir(&project_root);
        let projects_dir = home_dir.join("projects").join(&enc);
        fs::create_dir_all(&projects_dir).unwrap();

        std::env::set_var("CLAUDE_CONFIG_DIR", home_dir.to_str().unwrap());

        let file_path = projects_dir.join("test-session.jsonl");
        let content = format!(
            r#"{{"sessionId":"s1","cwd":"{cwd}","timestamp":"2026-09-29T10:00:00Z","message":{{"id":"msg_1","model":"claude-3-5-sonnet","usage":{{"input_tokens":100,"output_tokens":50,"cache_read_input_tokens":10,"cache_creation_input_tokens":5}}}}}}
{{"sessionId":"s1","cwd":"{cwd}","timestamp":"2026-09-29T10:01:00Z","message":{{"id":"msg_1","model":"claude-3-5-sonnet","usage":{{"input_tokens":100,"output_tokens":50,"cache_read_input_tokens":10,"cache_creation_input_tokens":5}}}}}}
{{"sessionId":"s1","cwd":"{cwd}","timestamp":"2026-09-29T10:02:00Z","message":{{"id":"msg_2","model":"claude-3-5-sonnet","usage":{{"input_tokens":200,"output_tokens":80,"cache_read_input_tokens":20,"cache_creation_input_tokens":0}}}}}}
{{"sessionId":"s1","cwd":"/different/path","timestamp":"2026-09-29T10:03:00Z","message":{{"id":"msg_3","model":"claude-3-5-sonnet","usage":{{"input_tokens":50,"output_tokens":20,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}}}}
"#,
            cwd = json_path(&project_root)
        );
        fs::write(file_path, content).unwrap();

        let source = ClaudeTranscriptsSource::new();
        let obs = source
            .observations(&project_root, &Window::default())
            .unwrap();

        let _ = fs::remove_dir_all(&temp_dir);

        // msg_1 was duplicated (should be deduplicated to 1)
        // msg_3 was from /different/path (should be filtered out)
        // Total should be 2 observations: msg_1 and msg_2
        assert_eq!(obs.len(), 2);
        assert_eq!(obs[0].attrs.get("input_tokens").unwrap(), 100);
        assert_eq!(obs[0].attrs.get("output_tokens").unwrap(), 50);
        assert_eq!(obs[0].attrs.get("cache_read").unwrap(), 10);
        assert_eq!(obs[0].attrs.get("cache_creation").unwrap(), 5);

        assert_eq!(obs[1].attrs.get("input_tokens").unwrap(), 200);
        assert_eq!(obs[1].attrs.get("output_tokens").unwrap(), 80);
    }

    #[test]
    fn test_claude_transcripts_external_worktree_included_and_unrelated_prefix_rejected() {
        let temp_dir = std::env::temp_dir().join(format!("test_claude_wt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let home_dir = temp_dir.join("home");
        let project_root = temp_dir.join("project");
        fs::create_dir_all(&project_root).unwrap();

        // Init real git repo in project_root and add a real external worktree
        let _ = Command::new("git").arg("init").arg(&project_root).output();
        let _ = Command::new("git")
            .arg("-C")
            .arg(&project_root)
            .args(["config", "user.email", "test@test.com"])
            .output();
        let _ = Command::new("git")
            .arg("-C")
            .arg(&project_root)
            .args(["config", "user.name", "Test"])
            .output();
        fs::write(project_root.join("README.md"), "# Project").unwrap();
        let _ = Command::new("git")
            .arg("-C")
            .arg(&project_root)
            .args(["add", "."])
            .output();
        let _ = Command::new("git")
            .arg("-C")
            .arg(&project_root)
            .args(["commit", "-m", "init"])
            .output();

        let external_wt = temp_dir.join("project-phase00-docs");
        let wt_output = Command::new("git")
            .arg("-C")
            .arg(&project_root)
            .args([
                "worktree",
                "add",
                external_wt.to_str().unwrap(),
                "-b",
                "docs-branch",
            ])
            .output()
            .expect("git worktree add");
        assert!(wt_output.status.success(), "worktree add must succeed");

        let enc_root = encode_project_dir(&canonical_path(&project_root));
        let enc_external_wt = encode_project_dir(&canonical_path(&external_wt));
        let enc_fake_unrelated = format!("{}-worker-isolation", enc_root);

        let projects_base = home_dir.join("projects");
        let root_dir = projects_base.join(&enc_root);
        let wt_dir = projects_base.join(&enc_external_wt);
        let fake_dir = projects_base.join(&enc_fake_unrelated);

        fs::create_dir_all(&root_dir).unwrap();
        fs::create_dir_all(&wt_dir).unwrap();
        fs::create_dir_all(&fake_dir).unwrap();

        std::env::set_var("CLAUDE_CONFIG_DIR", home_dir.to_str().unwrap());

        // 1. Root transcript with msg_1
        let root_content = format!(
            r#"{{"sessionId":"s1","cwd":"{cwd}","timestamp":"2026-09-29T10:00:00Z","message":{{"id":"msg_1","model":"claude-3-5-sonnet","usage":{{"input_tokens":100,"output_tokens":50,"cache_read_input_tokens":10,"cache_creation_input_tokens":5}}}}}}"#,
            cwd = json_path(&project_root)
        );
        fs::write(root_dir.join("root-session.jsonl"), root_content).unwrap();

        // 2. External worktree transcript with msg_2 and duplicate msg_1
        let wt_content = format!(
            r#"{{"sessionId":"s2","cwd":"{cwd}","timestamp":"2026-09-29T10:05:00Z","message":{{"id":"msg_1","model":"claude-3-5-sonnet","usage":{{"input_tokens":100,"output_tokens":50,"cache_read_input_tokens":10,"cache_creation_input_tokens":5}}}}}}
{{"sessionId":"s2","cwd":"{cwd}","timestamp":"2026-09-29T10:06:00Z","message":{{"id":"msg_2","model":"claude-3-5-sonnet","usage":{{"input_tokens":150,"output_tokens":75,"cache_read_input_tokens":15,"cache_creation_input_tokens":0}}}}}}"#,
            cwd = json_path(&external_wt)
        );
        fs::write(wt_dir.join("wt-session.jsonl"), wt_content).unwrap();

        // 3. Fake unrelated directory transcript with msg_3 (should be ignored by directory selection and cwd filter)
        let fake_content = r#"{"sessionId":"s3","cwd":"/unrelated","timestamp":"2026-09-29T10:10:00Z","message":{"id":"msg_3","model":"claude-3-5-sonnet","usage":{"input_tokens":500,"output_tokens":500,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}"#.to_string();
        fs::write(fake_dir.join("fake-session.jsonl"), fake_content).unwrap();

        let source = ClaudeTranscriptsSource::new();
        let obs = source
            .observations(&project_root, &Window::default())
            .unwrap();

        let _ = fs::remove_dir_all(&temp_dir);

        // Verified:
        // 1. External worktree msg_2 is included.
        // 2. Duplicate msg_1 across root and worktree is deduplicated (only 1 occurrence).
        // 3. Unrelated prefix fake_dir msg_3 is excluded.
        assert_eq!(
            obs.len(),
            2,
            "Expected exactly 2 observations (msg_1 and msg_2)"
        );
        assert_eq!(obs[0].attrs.get("input_tokens").unwrap(), 100);
        assert_eq!(obs[1].attrs.get("input_tokens").unwrap(), 150);
    }
}
