//! Where an agent CLI keeps its own state on this machine, as the CLI
//! itself resolves it. One resolver per directory, shared by every reader
//! (Observe's transcripts, the mailbox's head finder), so the rule exists
//! once. Pure functions over the variables' values: the caller reads the
//! environment once.
use serde_json::Value;
use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};

/// The most of a Claude Code session file [`read_claude_session`] reads; the file is a few hundred bytes.
const MAX_SESSION_FILE_BYTES: u64 = 64 * 1024;

/// Claude Code's config directory: `CLAUDE_CONFIG_DIR` when it is set,
/// else `$HOME/.claude`; `None` when neither variable is set.
pub fn claude_config_dir(
    home: Option<&OsStr>,
    claude_config_dir: Option<&OsStr>,
) -> Option<PathBuf> {
    match claude_config_dir {
        Some(dir) => Some(PathBuf::from(dir)),
        None => home.map(|home| PathBuf::from(home).join(".claude")),
    }
}

/// What Claude Code keeps about one of its own processes in
/// `<config dir>/sessions/<pid>.json` while it runs: the process, its session,
/// the session's name, the messaging socket it listens on (a new one on every
/// restart) and the CLI version that runs it. Every field is optional: a reader
/// checks what it relies on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClaudeSession {
    pub pid: Option<u32>,
    pub session_id: Option<String>,
    /// The process start time text, as process facts read it (`procStart`, a string or a number in the file).
    pub proc_start: Option<String>,
    pub name: Option<String>,
    /// Where the name came from (`derived` by the CLI, or given by `/rename`).
    pub name_source: Option<String>,
    pub socket: Option<String>,
    /// The CLI version the session runs (`version`), the one fact the mailbox reports a head by.
    pub version: Option<String>,
}

/// Why a Claude Code session file named no session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoSessionFile {
    /// Nothing is at the session file's path.
    Missing,
    /// The path is not a regular file (a symlink, a FIFO, a directory), the file
    /// is larger than the read cap, or what it holds is not a JSON object.
    Unreadable,
    /// The file is a session file of another pid: the pid was reused after it was written.
    OtherProcess,
}

/// The fields of one parsed session file; `None` when the document is not an
/// object. The one reader of the file's shape, shared by the mailbox's head
/// finder and the supervisor's bind.
pub fn claude_session(doc: &Value) -> Option<ClaudeSession> {
    let doc = doc.as_object()?;
    let text = |key: &str| {
        doc.get(key)
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
            .map(String::from)
    };
    Some(ClaudeSession {
        pid: doc
            .get("pid")
            .and_then(Value::as_u64)
            .and_then(|pid| u32::try_from(pid).ok()),
        session_id: text("sessionId"),
        proc_start: match doc.get("procStart") {
            Some(Value::String(text)) => Some(text.clone()),
            Some(Value::Number(n)) => Some(n.to_string()),
            _ => None,
        },
        name: text("name"),
        name_source: text("nameSource"),
        socket: text("messagingSocketPath"),
        version: text("version"),
    })
}

/// The session file of process `pid` under `sessions_dir`, read once (a
/// regular file, at most 64 KiB) and parsed by [`claude_session`]; `None` when
/// it is missing, unreadable or names another pid. The shorthand of
/// [`read_claude_session_capped`] for a reader that reads a session, not why it
/// has none.
pub fn read_claude_session(sessions_dir: &Path, pid: u32) -> Option<ClaudeSession> {
    read_claude_session_capped(sessions_dir, pid, MAX_SESSION_FILE_BYTES).ok()
}

/// Opens the session file once, without following a link (`O_NOFOLLOW`) and without blocking on a FIFO
/// swapped in (`O_NONBLOCK`), then judges the open handle: only a regular file passes. Nothing at the path
/// is `Missing`; anything else refused is `Unreadable`. No shared read-only no-follow open exists in a crate
/// Identity may depend on (Observe's and the mailbox's are above it).
fn open_regular(path: &Path) -> Result<std::fs::File, NoSessionFile> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            NoSessionFile::Missing
        } else {
            NoSessionFile::Unreadable
        }
    })?;
    match file.metadata() {
        Ok(meta) if meta.file_type().is_file() => Ok(file),
        _ => Err(NoSessionFile::Unreadable),
    }
}

/// The session file of process `pid` under `sessions_dir`, read once (a
/// regular file, at most `cap` bytes) and parsed by [`claude_session`], or why it
/// names no session. The one reader of the file's bytes: a caller that must tell
/// a missing file from an unreadable one (the mailbox's head finder: only a
/// missing file falls back to a head whose session file cannot exist) reads it
/// here. It answers no question about a process's place: whether the highest
/// ancestor holding a terminal is the head, and whether a caller runs under a
/// head, are Identity's own judgements, not this read's.
pub fn read_claude_session_capped(
    sessions_dir: &Path,
    pid: u32,
    cap: u64,
) -> Result<ClaudeSession, NoSessionFile> {
    let path = sessions_dir.join(format!("{pid}.json"));
    let file = open_regular(&path)?;
    let mut bytes = Vec::new();
    file.take(cap.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| NoSessionFile::Unreadable)?;
    if bytes.len() as u64 > cap {
        return Err(NoSessionFile::Unreadable);
    }
    let doc: Value = serde_json::from_slice(&bytes).map_err(|_| NoSessionFile::Unreadable)?;
    let session = claude_session(&doc).ok_or(NoSessionFile::Unreadable)?;
    if session.pid != Some(pid) {
        return Err(NoSessionFile::OtherProcess);
    }
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_config_dir_prefers_its_variable_then_home_and_is_none_without_either() {
        let home = OsStr::new("/home/u");
        let custom = OsStr::new("/srv/claude");
        assert_eq!(
            claude_config_dir(Some(home), Some(custom)),
            Some(PathBuf::from("/srv/claude"))
        );
        assert_eq!(
            claude_config_dir(None, Some(custom)),
            Some(PathBuf::from("/srv/claude"))
        );
        assert_eq!(
            claude_config_dir(Some(home), None),
            Some(PathBuf::from("/home/u/.claude"))
        );
        assert_eq!(claude_config_dir(None, None), None);
    }

    #[test]
    fn a_session_file_is_read_with_its_name_socket_start_time_and_version_and_only_for_its_own_pid()
    {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-cli-dirs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("42.json"),
            r#"{"pid":42,"sessionId":"uuid-1","procStart":"123","name":"lead-ab","nameSource":"derived","messagingSocketPath":"/tmp/s.sock","version":"2.1.308"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("43.json"), r#"{"pid":42,"procStart":7}"#).unwrap();
        let read = read_claude_session(&dir, 42).unwrap();
        assert_eq!(
            read,
            ClaudeSession {
                pid: Some(42),
                session_id: Some("uuid-1".into()),
                proc_start: Some("123".into()),
                name: Some("lead-ab".into()),
                name_source: Some("derived".into()),
                socket: Some("/tmp/s.sock".into()),
                version: Some("2.1.308".into()),
            }
        );
        // A file under another pid's name, a missing file and a document that is not an object answer nothing.
        assert_eq!(read_claude_session(&dir, 43), None);
        assert_eq!(read_claude_session(&dir, 44), None);
        assert_eq!(claude_session(&serde_json::json!([1])), None);
        assert_eq!(
            claude_session(&serde_json::json!({"procStart": 7}))
                .unwrap()
                .proc_start
                .as_deref(),
            Some("7")
        );
        // The reader that must tell why there is no session: nothing at the path, a file of another pid, a path
        // that is not a regular file, and a file over the caller's own cap.
        assert_eq!(
            read_claude_session_capped(&dir, 44, 64 * 1024),
            Err(NoSessionFile::Missing)
        );
        assert_eq!(
            read_claude_session_capped(&dir, 43, 64 * 1024),
            Err(NoSessionFile::OtherProcess)
        );
        assert_eq!(
            read_claude_session_capped(&dir, 42, 16),
            Err(NoSessionFile::Unreadable)
        );
        std::fs::create_dir_all(dir.join("45.json")).unwrap();
        assert_eq!(
            read_claude_session_capped(&dir, 45, 64 * 1024),
            Err(NoSessionFile::Unreadable)
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_or_fifo_session_file_is_refused_without_blocking() {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-cli-dirs-nf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("real.json"), r#"{"pid":50}"#).unwrap();
        std::os::unix::fs::symlink(dir.join("real.json"), dir.join("50.json")).unwrap();
        assert_eq!(
            read_claude_session_capped(&dir, 50, 64 * 1024),
            Err(NoSessionFile::Unreadable)
        );
        let fifo = CString::new(dir.join("51.json").as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        assert_eq!(
            read_claude_session_capped(&dir, 51, 64 * 1024),
            Err(NoSessionFile::Unreadable)
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
