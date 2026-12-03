//! The recipient's CLI version (spec §4.1): Claude Code
//! records it in its session file, keyed by the head's pid and read through
//! Identity's one reader of that file, and a head whose file the caller cannot
//! see — a confined head
//! has its own config directory and its own pid namespace — names it by the
//! executable it runs, a versioned binary under `versions/`; Codex records
//! none, so the installed `codex --version` is asked, with a bound on how
//! long it may take. Any failure is no version, never a refused send. The
//! mailbox delivery report, the mailbox typed wake and `fgos session type`
//! all read the version here.
use crate::head::record_of_head_text;
use fgos_identity::cli_dirs::read_claude_session_capped;
use fgos_mailbox_core::Cli;
use fgos_process::facts::{judge_here, view_of, ScanFilter, Verdict};
use fgos_process::spawn::{run_bounded_command, Outcome};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// How long `codex --version` may take before the version counts as
/// unknown (plan decision 12).
pub const CODEX_VERSION_TIMEOUT: Duration = Duration::from_secs(2);

/// Where the recipient's version can be read on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionSources {
    /// Claude Code's sessions directory (`<config dir>/sessions`), when a
    /// config directory is known.
    pub claude_sessions: Option<PathBuf>,
    /// The Codex program `--version` is asked of.
    pub codex_program: PathBuf,
    /// The read cap of a session file (`mailbox.hook.maxReadBytes`).
    pub max_read_bytes: u64,
}

/// The version of `cli` the head with process identity `head` runs, when it
/// can be read.
pub fn recipient_version(cli: &Cli, head: &str, sources: &VersionSources) -> Option<String> {
    match cli.as_str() {
        "claude" => claude_version(head, sources),
        "codex" => codex_installed_version(&sources.codex_program, CODEX_VERSION_TIMEOUT),
        "agy" => agy_installed_version(),
        "pi" | "omp" => process_package_version(head, sources.max_read_bytes),
        _ => None,
    }
}

/// Claude Code's version for the head `head`: what its session file records,
/// read through Identity's one reader of that file, else what the executable of
/// the head process itself names.
fn claude_version(head: &str, sources: &VersionSources) -> Option<String> {
    let recorded = sources.claude_sessions.as_deref().and_then(|sessions| {
        let pid = record_of_head_text(head).pid?.0;
        read_claude_session_capped(sessions, pid, sources.max_read_bytes)
            .ok()?
            .version
    });
    recorded.or_else(|| claude_process_version(head))
}

/// agy's installed version, bounded like Codex's; an unrecognised output stays unknown.
fn agy_installed_version() -> Option<String> {
    let mut command = Command::new("agy");
    command.arg("--version");
    let Outcome::Exited(output) =
        run_bounded_command(command, None, CODEX_VERSION_TIMEOUT, |_| ()).ok()?
    else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    let output = String::from_utf8(output.stdout).ok()?;
    let version = output.trim().strip_prefix("agy ").unwrap_or(output.trim());
    plain_version(version).then(|| version.to_string())
}

/// The version a head runs where its session file is out of the caller's
/// reach: Claude Code runs a versioned binary, so the head process's own
/// executable names its version ([`version_of_exe`]). Read only while the
/// process is still the head the record names — a pid the system has since
/// given to another process would otherwise lend its executable here.
fn claude_process_version(head: &str) -> Option<String> {
    let record = record_of_head_text(head);
    if judge_here(&record) != Verdict::Alive {
        return None;
    }
    let view = view_of(record.pid?, &ScanFilter::default())?;
    view.exe.as_deref().and_then(version_of_exe)
}

/// The version of a pi or omp head, read from the facts of its own process: pi
/// runs `node`, so the version is its script's package manifest; omp's own
/// binary may sit in a versioned directory or in a package. Read only while
/// the process is still the head the record names.
fn process_package_version(head: &str, max_read_bytes: u64) -> Option<String> {
    let record = record_of_head_text(head);
    if judge_here(&record) != Verdict::Alive {
        return None;
    }
    let view = view_of(record.pid?, &ScanFilter::default())?;
    launch_version(
        view.exe.as_deref(),
        view.cmdline.as_deref().unwrap_or(&[]),
        max_read_bytes,
    )
}

/// The version a launched process names: its executable's `versions/<X.Y.Z>`
/// directory, else the `version` of the nearest `package.json` above its
/// executable or above any absolute path it was given as an argument (the
/// script of a `node` head). A layout that names none is no version.
pub fn launch_version(
    exe: Option<&Path>,
    cmdline: &[String],
    max_read_bytes: u64,
) -> Option<String> {
    if let Some(version) = exe.and_then(version_of_exe) {
        return Some(version);
    }
    let scripts = cmdline
        .iter()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .map(Path::new)
        .filter(|path| path.is_absolute());
    exe.into_iter()
        .chain(scripts)
        .find_map(|path| package_version_above(path, max_read_bytes))
}

/// The plain version in the nearest `package.json` above `file` (symlinks
/// resolved); the first manifest found decides.
fn package_version_above(file: &Path, max_read_bytes: u64) -> Option<String> {
    let real = std::fs::canonicalize(file).ok()?;
    let manifest = real
        .ancestors()
        .skip(1)
        .map(|dir| dir.join("package.json"))
        .find(|candidate| candidate.is_file())?;
    let mut text = String::new();
    std::io::Read::read_to_string(
        &mut std::io::Read::take(std::fs::File::open(manifest).ok()?, max_read_bytes),
        &mut text,
    )
    .ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let version = json.get("version")?.as_str()?;
    plain_version(version).then(|| version.to_string())
}

/// The version an executable path names: its parent directory is `versions`
/// and its own name is that version, a plain `MAJOR.MINOR.PATCH`.
fn version_of_exe(exe: &Path) -> Option<String> {
    let in_versions = exe
        .parent()
        .and_then(Path::file_name)
        .and_then(|dir| dir.to_str())
        == Some("versions");
    let name = exe.file_name()?.to_str()?;
    (in_versions && plain_version(name)).then(|| name.to_string())
}

/// Whether `text` is `MAJOR.MINOR.PATCH` in digits only.
fn plain_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// The version `program --version` prints as `codex-cli <version>`, run
/// without a shell; `None` when it fails, prints anything else, or takes
/// longer than `timeout` (it is then killed).
pub fn codex_installed_version(program: &Path, timeout: Duration) -> Option<String> {
    let mut command = Command::new(program);
    command.arg("--version");
    let Outcome::Exited(output) = run_bounded_command(command, None, timeout, |_| ()).ok()? else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    let out = String::from_utf8(output.stdout).ok()?;
    out.trim()
        .strip_prefix("codex-cli ")
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && !v.contains(char::is_whitespace))
}
