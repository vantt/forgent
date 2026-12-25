//! The per-project OS timers older releases wrote (a systemd user timer on Linux, a launchd agent on macOS):
//! recognising them, reading what they carry, and removing them.
//!
//! No unit is written here any more: the machine daemon sends the pulse, and its one OS entry is
//! [`crate::daemon_entry`]. What is left serves the move of a project off its old timer and the sweep of units
//! nothing can turn off. A unit is recognised by its marker line, and only a marked unit is ever removed. Four
//! markers exist: the scheduler pulse and the three timers that one replaced.
//!
//! The platform is a value chosen at run time ([`Host::platform`]), so the units of both systems are read and
//! removed in tests on any host; only the `systemctl`, `launchctl` and `schtasks` calls are platform work, and
//! they go through the one bounded runner of the process door (the machine daemon's entry uses it too).

use fgos_config::machine::home_dir;
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A timer's scheduler calls are bounded: a hung service manager never holds a verb.
const SCHEDULER_TIMEOUT: Duration = Duration::from_secs(15);

/// The one schedule fgOS kept a timer for: the pulse of the project's scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    SchedulerPulse,
}

/// The fix answer for one timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub fixed: bool,
    pub message: String,
}

/// A timer a release before the one pulse wrote: its marker and unit stem prefix. Removing a project's pulse
/// timer also removes its units that carry one of these markers, and the stranded sweep lists them.
struct Retired {
    marker: &'static str,
    stem_prefix: &'static str,
}

const RETIRED: [Retired; 3] = [
    Retired {
        marker: "fgos-managed: mailbox-sync-timer",
        stem_prefix: "fgos-mailbox-sync",
    },
    Retired {
        marker: "fgos-managed: account-probe-timer",
        stem_prefix: "fgos-account-probe",
    },
    Retired {
        marker: "fgos-managed: watcher-timer",
        stem_prefix: "fgos-watcher",
    },
];

impl Schedule {
    pub const ALL: [Schedule; 1] = [Schedule::SchedulerPulse];

    /// The doctor row and fix id of this schedule's timer: the marker's name.
    pub fn id(self) -> &'static str {
        self.marker().trim_start_matches("fgos-managed: ")
    }

    fn label(self) -> &'static str {
        "scheduler pulse"
    }

    /// The marker line every unit of this schedule carries.
    pub fn marker(self) -> &'static str {
        "fgos-managed: scheduler-timer"
    }

    fn stem_prefix(self) -> &'static str {
        "fgos-scheduler"
    }

    /// The marker of the first of this schedule's markers (its own, then each retired one) that `text` carries.
    fn marker_in(self, text: &str) -> Option<&'static str> {
        std::iter::once(self.marker())
            .chain(RETIRED.iter().map(|r| r.marker))
            .find(|marker| text.contains(marker))
    }

    /// The environment a pulse starts with, the one the old unit gave it. A job reads PATH to find the provider CLIs and the head tools, starts heads
    /// that need account homes (HOME) and the runtime socket directory; nothing secret.
    pub(crate) fn service_vars(self, host: &Host) -> Vec<(String, String)> {
        let mut vars = vec![
            ("PATH".to_string(), host.wake_path()),
            ("HOME".to_string(), host.home.to_string_lossy().into_owned()),
        ];
        vars.extend(host.herdr_env.iter().cloned());
        if host.platform == "linux" {
            vars.push((
                "XDG_RUNTIME_DIR".to_string(),
                format!("/run/user/{}", host.uid),
            ));
        }
        vars
    }

    fn removed(self, kind: &str, stem: &str) -> String {
        format!("removed {kind} timer {stem}")
    }
}

/// `path` made absolute against the process directory and lexically normalised (Node's `path.resolve`). The
/// text is read by the rules of the platform it names, never the host's: a `/`-rooted path keeps `/`, a drive or
/// UNC path keeps `\`, so a unit renders and hashes the same on every host.
pub(crate) fn absolute(path: &Path) -> String {
    let text = path.to_string_lossy();
    let (root, rest, sep) = split_root(&text);
    let (root, rest, sep) = if root.is_empty() {
        let cwd = std::env::current_dir().unwrap_or_default();
        let cwd = cwd.to_string_lossy().into_owned();
        let (cwd_root, cwd_rest, cwd_sep) = split_root(&cwd);
        (
            cwd_root.to_string(),
            format!("{cwd_rest}{cwd_sep}{rest}"),
            cwd_sep,
        )
    } else {
        (root.to_string(), rest.to_string(), sep)
    };
    let mut parts: Vec<&str> = Vec::new();
    // A `/`-rooted path is POSIX text, where a backslash is an ordinary character of a name.
    let separators: &[char] = if sep == '/' { &['/'] } else { &['/', '\\'] };
    for part in rest.split(separators) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    format!("{root}{}", parts.join(&sep.to_string()))
}

/// The root of a path text (`/`, `C:\`, `\\server\share\`, or empty when relative), the rest, and the
/// separator its platform uses.
fn split_root(text: &str) -> (&str, &str, char) {
    let bytes = text.as_bytes();
    if let Some(rest) = text.strip_prefix("\\\\") {
        let end = rest
            .match_indices('\\')
            .nth(1)
            .map_or(text.len(), |(i, _)| i + 3);
        return (&text[..end], &text[end..], '\\');
    }
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let end = if matches!(bytes.get(2), Some(b'/' | b'\\')) {
            3
        } else {
            2
        };
        return (&text[..end], &text[end..], '\\');
    }
    if let Some(rest) = text.strip_prefix('/') {
        return ("/", rest, '/');
    }
    if let Some(rest) = text.strip_prefix('\\') {
        return ("\\", rest, '\\');
    }
    ("", text, if cfg!(windows) { '\\' } else { '/' })
}

/// One short stable name per project root, so two projects never share a unit.
pub fn unit_stem(project_root: &Path, schedule: Schedule) -> String {
    stem_of(project_root, schedule.stem_prefix())
}

fn stem_of(project_root: &Path, prefix: &str) -> String {
    let digest = Sha256::digest(absolute(project_root).as_bytes());
    let hex: String = digest.iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("{prefix}-{hex}")
}

/// A unit file is read by a scheduler that expands `%` (systemd specifiers) and `$` (systemd variables) and
/// ends a line at a control character, so a value holding any of them would change what the unit runs. The
/// values are refused, never escaped.
pub fn refuse_unsafe_unit_values(values: &[(&str, &str)]) -> Result<(), String> {
    for (name, value) in values {
        if value
            .chars()
            .any(|c| c == '%' || c == '$' || (c as u32) <= 0x1f || c as u32 == 0x7f)
        {
            return Err(format!(
                "the timer refuses {name}: it holds \"%\", \"$\" or a control character"
            ));
        }
    }
    Ok(())
}

pub(crate) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

pub(crate) fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Which scheduler a platform has and how it is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Systemd,
    Launchd,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Systemd => "systemd",
            Self::Launchd => "launchd",
        }
    }
}

/// Where the files go and which scheduler reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheduler {
    pub kind: Kind,
    pub dir: PathBuf,
}

/// The machine facts a timer depends on, named once so a test can state both platforms.
#[derive(Debug, Clone)]
pub struct Host {
    /// Node's `process.platform` names: `linux`, `darwin`, `win32`, or another OS name.
    pub platform: String,
    pub home: PathBuf,
    pub uid: u32,
    pub xdg_config_home: Option<String>,
    /// The state root of the installing environment (`FGOS_STATE_ROOT`, then the other overrides, then the
    /// home default). A process the scheduler starts carries none of those variables, so it can reach only the
    /// default root under `home`.
    pub state_root: PathBuf,
    /// Folders of the binaries a wake needs (node, herdr, the agent CLIs), resolved from the installing
    /// environment's PATH, in PATH order, without duplicates.
    pub tool_dirs: Vec<String>,
    /// `HERDR_SOCKET_PATH` and `HERDR_SESSION` of the installing environment, when set and non-empty.
    pub herdr_env: Vec<(String, String)>,
    /// Folders whose projects are throwaway (`/tmp`, `/var/tmp`, `$TMPDIR`): a project there installs no timer
    /// unless it also sits under `home`.
    pub scratch_roots: Vec<PathBuf>,
}

/// The binaries a pulsed job launches: the payload's Node, herdr and the agent CLIs the runner starts, and
/// cargo, which a head's land regeneration needs to build the git addon.
pub(crate) const WAKE_TOOLS: [&str; 5] = ["node", "herdr", "claude", "codex", "cargo"];

/// The directories of `tools` found on `path_var`, first match per tool, de-duplicated.
fn resolve_tool_dirs(path_var: &str, tools: &[&str]) -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    for tool in tools {
        let found = path_var
            .split(':')
            .filter(|d| Path::new(d).is_absolute())
            .find(|d| is_executable_path(&Path::new(d).join(tool)));
        if let Some(dir) = found {
            if !dirs.iter().any(|d| d == dir) {
                dirs.push(dir.to_string());
            }
        }
    }
    dirs
}

impl Host {
    /// The machine this process runs on; `None` when no home directory is known.
    pub fn system(lookup: impl Fn(&str) -> Option<String>) -> Option<Host> {
        Some(Host {
            platform: platform_name().to_string(),
            home: home_dir(&lookup)?,
            uid: current_uid(),
            xdg_config_home: lookup("XDG_CONFIG_HOME"),
            state_root: fgos_holder_lock::state_root::state_root_from(&lookup).0,
            tool_dirs: lookup("PATH")
                .map(|p| resolve_tool_dirs(&p, &WAKE_TOOLS))
                .unwrap_or_default(),
            herdr_env: ["HERDR_SOCKET_PATH", "HERDR_SESSION"]
                .iter()
                .filter_map(|k| {
                    lookup(k)
                        .filter(|v| !v.is_empty())
                        .map(|v| (k.to_string(), v))
                })
                .collect(),
            scratch_roots: ["/tmp".to_string(), "/var/tmp".to_string()]
                .into_iter()
                .chain(lookup("TMPDIR").filter(|v| !v.is_empty()))
                .map(PathBuf::from)
                .collect(),
        })
    }

    /// Whether a project lives in a throwaway folder (a scratch or benchmark checkout) and not under `home`.
    pub(crate) fn is_scratch_project(&self, project_root: &Path) -> bool {
        !project_root.starts_with(&self.home)
            && self
                .scratch_roots
                .iter()
                .any(|r| project_root.starts_with(r))
    }

    /// The folders a user-level CLI install lands in; a scheduler-started process has a bare system PATH.
    pub(crate) fn probe_path(&self) -> String {
        let mut dirs = vec![
            // The unit is a Unix file whatever host wrote it, so the folder is joined with `/`.
            format!(
                "{}/.local/bin",
                self.home.to_string_lossy().trim_end_matches('/')
            ),
            "/usr/local/bin".to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
        ];
        if self.platform == "darwin" {
            dirs.insert(1, "/opt/homebrew/bin".to_string());
        }
        dirs.join(":")
    }

    /// The pulse's PATH: the fixed folders, then the install-time tool folders not already among them.
    fn wake_path(&self) -> String {
        let mut dirs: Vec<String> = self.probe_path().split(':').map(str::to_string).collect();
        for dir in &self.tool_dirs {
            if !dirs.contains(dir) {
                dirs.push(dir.clone());
            }
        }
        dirs.join(":")
    }

    /// Where the files go and how the OS is told, or `None` on a platform without a supported scheduler.
    pub fn scheduler(&self) -> Option<Scheduler> {
        match self.platform.as_str() {
            "linux" => {
                let config = match self.xdg_config_home.as_deref().filter(|x| !x.is_empty()) {
                    Some(xdg) => PathBuf::from(xdg),
                    None => self.home.join(".config"),
                };
                Some(Scheduler {
                    kind: Kind::Systemd,
                    dir: config.join("systemd").join("user"),
                })
            }
            "darwin" => Some(Scheduler {
                kind: Kind::Launchd,
                dir: self.home.join("Library").join("LaunchAgents"),
            }),
            _ => None,
        }
    }

    pub(crate) fn domain(&self) -> String {
        format!("gui/{}", self.uid)
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(windows) {
        "win32"
    } else {
        std::env::consts::OS
    }
}

#[cfg(unix)]
fn current_uid() -> u32 {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

#[cfg(not(unix))]
fn current_uid() -> u32 {
    0
}

/// One scheduler call: a program and its arguments; the error is the message a failed call gives.
pub type Run<'a> = &'a dyn Fn(&str, &[String]) -> Result<(), String>;

/// The scheduler calls of a real run: see [`call_scheduler`]; the output is not needed here.
pub fn run_scheduler_call(program: &str, args: &[String]) -> Result<(), String> {
    call_scheduler(program, args).map(drop)
}

/// The one place that calls the OS service manager: a cleared environment plus the few variables a per-user
/// service manager needs, bounded by [`SCHEDULER_TIMEOUT`]. The only programs started are the three scheduler
/// front ends and `loginctl`, which says whether lingering is on. The answer is what the call printed.
pub(crate) fn call_scheduler(program: &str, args: &[String]) -> Result<String, String> {
    if !["systemctl", "launchctl", "schtasks", "loginctl"].contains(&program) {
        return Err(format!("a managed timer does not start {program}"));
    }
    let var = |key: &str| std::env::var(key).ok().filter(|v| !v.is_empty());
    let path = if cfg!(windows) {
        let root = var("SystemRoot").unwrap_or_else(|| "C:\\Windows".to_string());
        format!("{root}\\System32;{root}")
    } else {
        "/usr/local/bin:/usr/bin:/bin".to_string()
    };
    let mut vars = vec![("PATH".to_string(), path)];
    let kept: &[&str] = if cfg!(windows) {
        &[
            "SystemRoot",
            "USERPROFILE",
            "USERNAME",
            "USERDOMAIN",
            "TEMP",
        ]
    } else {
        &[
            "HOME",
            "USER",
            "LOGNAME",
            "XDG_RUNTIME_DIR",
            "DBUS_SESSION_BUS_ADDRESS",
        ]
    };
    for key in kept {
        if let Some(value) = var(key) {
            vars.push((key.to_string(), value));
        }
    }
    let command_line = format!("{program} {}", args.join(" "));
    match fgos_process::spawn::run_bounded(program, args, &vars, None, None, SCHEDULER_TIMEOUT) {
        Ok(fgos_process::spawn::Outcome::Exited(out)) if out.status.success() => {
            Ok(decode_output(&out.stdout))
        }
        Ok(fgos_process::spawn::Outcome::Exited(_)) => {
            Err(format!("Command failed: {command_line}"))
        }
        Ok(fgos_process::spawn::Outcome::TimedOut { .. }) => {
            Err(format!("spawnSync {program} ETIMEDOUT"))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("spawnSync {program} ENOENT"))
        }
        Err(e) => Err(format!("spawnSync {program} {e}")),
    }
}

/// `schtasks` may print UTF-16; everything else prints bytes that read as UTF-8.
fn decode_output(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
        let units: Vec<u16> = rest
            .chunks(2)
            .filter_map(|pair| pair.try_into().ok())
            .map(u16::from_le_bytes)
            .collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| (*p).to_string()).collect()
}

impl Scheduler {
    fn disable(&self, host: &Host, stem: &str, run: Run) -> Result<(), String> {
        match self.kind {
            Kind::Systemd => {
                run(
                    "systemctl",
                    &strings(&["--user", "disable", "--now", &format!("{stem}.timer")]),
                )?;
                run("systemctl", &strings(&["--user", "daemon-reload"]))
            }
            Kind::Launchd => run(
                "launchctl",
                &strings(&["bootout", &format!("{}/dev.fgos.{stem}", host.domain())]),
            ),
        }
    }

    /// Removes every unit [`Self::stale_units`] lists. Returns what was really removed and what could not be,
    /// with the error.
    fn sweep_stale(&self, host: &Host, schedule: Schedule, keep_stem: &str, run: Run) -> Sweep {
        let mut sweep = Sweep::default();
        for unit in self.stale_units(schedule, keep_stem) {
            let stem = unit.stem.clone();
            // Not loaded: the files are still removed.
            let _ = self.disable(host, &stem, run);
            let main_file = self.dir.join(match self.kind {
                Kind::Systemd => format!("{stem}.service"),
                Kind::Launchd => format!("dev.fgos.{stem}.plist"),
            });
            // A file already gone counts as removed; any other error leaves the unit in place.
            match std::fs::remove_file(&main_file) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    let reason = format!("{}: {e}", main_file.display());
                    sweep.failed.push((unit, reason));
                    continue;
                }
            }
            if self.kind == Kind::Systemd {
                let timer = self.dir.join(format!("{stem}.timer"));
                if std::fs::read_to_string(&timer).is_ok_and(|t| schedule.marker_in(&t).is_some()) {
                    if let Err(e) = std::fs::remove_file(&timer) {
                        let reason = format!("{}: {e}", timer.display());
                        sweep.failed.push((unit, reason));
                        continue;
                    }
                }
            }
            sweep.removed.push(unit);
        }
        sweep
    }

    /// The units carrying `schedule`'s marker, whatever their project, whose binary or `--dir` project no
    /// longer exists, except `keep_stem`: the one judgement the doctor row and the sweep share. Units without
    /// the marker are never listed.
    fn stale_units(&self, schedule: Schedule, keep_stem: &str) -> Vec<StrandedUnit> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        names.sort();
        let mut stale = Vec::new();
        for name in names {
            let stem = match self.kind {
                Kind::Systemd => name.strip_suffix(".service"),
                Kind::Launchd => name
                    .strip_prefix("dev.fgos.")
                    .and_then(|n| n.strip_suffix(".plist")),
            };
            let Some(stem) = stem else { continue };
            if stem == keep_stem {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(self.dir.join(&name)) else {
                continue;
            };
            let Some(marker) = schedule.marker_in(&text) else {
                continue;
            };
            let (bin, dir) = unit_targets(&text, self.kind);
            let gone = |p: &Option<String>| p.clone().filter(|p| !Path::new(p).exists());
            let missing = match (gone(&dir), gone(&bin)) {
                (Some(dir), _) => format!("project {dir}"),
                (None, Some(bin)) => format!("binary {bin}"),
                (None, None) => continue,
            };
            stale.push(StrandedUnit {
                id: marker.trim_start_matches("fgos-managed: "),
                stem: stem.to_string(),
                missing,
            });
        }
        stale
    }

    /// This project's units of the retired timers: stem and unit file names, for each one still installed.
    fn retired_units(&self, project_root: &Path) -> Vec<(String, Vec<String>)> {
        RETIRED
            .iter()
            .filter_map(|r| {
                let stem = stem_of(project_root, r.stem_prefix);
                let names = self.owned_units(&stem, r.marker);
                (!names.is_empty()).then_some((stem, names))
            })
            .collect()
    }

    /// Turns the unit `stem` off and deletes its files `names`. A unit not loaded still has its files removed.
    fn remove_owned(&self, host: &Host, stem: &str, names: &[String], run: Run) {
        let _ = self.disable(host, stem, run);
        for name in names {
            let _ = std::fs::remove_file(self.dir.join(name));
        }
    }

    /// The unit files of the timer `stem` that carry `marker`, by name.
    fn owned_units(&self, stem: &str, marker: &str) -> Vec<String> {
        let names = match self.kind {
            Kind::Systemd => vec![format!("{stem}.service"), format!("{stem}.timer")],
            Kind::Launchd => vec![format!("dev.fgos.{stem}.plist")],
        };
        names
            .into_iter()
            .filter(|name| {
                std::fs::read_to_string(self.dir.join(name))
                    .map(|text| text.contains(marker))
                    .unwrap_or(false)
            })
            .collect()
    }
}

/// What a timer call needs from outside: the machine and the scheduler call. [`TimerEnv::system`] is the real
/// one; a test replaces any part.
pub struct TimerEnv<'a> {
    pub host: Host,
    pub run: Run<'a>,
}

#[cfg(unix)]
fn has_execute_bit(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn has_execute_bit(_: &std::fs::Metadata) -> bool {
    true
}

fn is_executable_path(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) => has_execute_bit(&meta),
        Err(_) => false,
    }
}

impl TimerEnv<'static> {
    /// The real machine and its scheduler front ends. `None` when no home directory is known.
    pub fn system() -> Option<TimerEnv<'static>> {
        Some(TimerEnv {
            host: Host::system(|key| std::env::var(key).ok())?,
            run: &run_scheduler_call,
        })
    }
}

/// Whether this project has a unit of its pulse timer or of a retired one.
pub(crate) fn installed_units(host: &Host, project_root: &Path) -> bool {
    let Some(chosen) = host.scheduler() else {
        return false;
    };
    let pulse = Schedule::SchedulerPulse;
    let stem = stem_of(project_root, pulse.stem_prefix());
    !chosen.owned_units(&stem, pulse.marker()).is_empty()
        || !chosen.retired_units(project_root).is_empty()
}

/// The project directories of every scheduler pulse unit installed for this account, whatever their state.
pub(crate) fn projects_with_timer(host: &Host) -> Vec<PathBuf> {
    let Some(chosen) = host.scheduler() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&chosen.dir) else {
        return Vec::new();
    };
    let found: std::collections::BTreeSet<PathBuf> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let wanted = match chosen.kind {
                Kind::Systemd => "service",
                Kind::Launchd => "plist",
            };
            if path.extension()? != wanted {
                return None;
            }
            let text = std::fs::read_to_string(path).ok()?;
            Schedule::SchedulerPulse.marker_in(&text)?;
            unit_targets(&text, chosen.kind).1.map(PathBuf::from)
        })
        .collect();
    found.into_iter().collect()
}

/// The binary and the `--dir` project an installed unit runs, read back from its service (systemd) or plist
/// (launchd) text; `None` where the text does not name one.
fn unit_targets(text: &str, kind: Kind) -> (Option<String>, Option<String>) {
    let words: Vec<String> = match kind {
        Kind::Systemd => text
            .lines()
            .find_map(|l| l.strip_prefix("ExecStart="))
            .map(split_quoted_words)
            .unwrap_or_default(),
        Kind::Launchd => {
            let mut inside = false;
            let mut out = Vec::new();
            for line in text.lines().map(str::trim) {
                if line == "<array>" && !inside {
                    inside = true;
                } else if line == "</array>" {
                    break;
                } else if inside {
                    if let Some(v) = line
                        .strip_prefix("<string>")
                        .and_then(|l| l.strip_suffix("</string>"))
                    {
                        out.push(
                            v.replace("&lt;", "<")
                                .replace("&gt;", ">")
                                .replace("&amp;", "&"),
                        );
                    }
                }
            }
            out
        }
    };
    let dir = words
        .iter()
        .position(|w| w == "--dir")
        .and_then(|i| words.get(i + 1))
        .cloned();
    (words.first().cloned(), dir)
}

/// Splits a unit's `ExecStart` value into words: bare words, and double-quoted words with `\"` and `\\`
/// escapes (the way [`quote`] writes them).
fn split_quoted_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut chars = line.trim().chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        let mut word = String::new();
        if c == '"' {
            chars.next();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => word.extend(chars.next()),
                    '"' => break,
                    c => word.push(c),
                }
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                word.push(c);
                chars.next();
            }
        }
        words.push(word);
    }
    words
}

/// The variables of this project's installed unit of `schedule`; `None` without a unit that carries the marker.
pub(crate) fn installed_vars(
    chosen: &Scheduler,
    stem: &str,
    schedule: Schedule,
) -> Option<Vec<(String, String)>> {
    let installed = match chosen.kind {
        Kind::Systemd => {
            std::fs::read_to_string(chosen.dir.join(format!("{stem}.service"))).map(|t| (t, true))
        }
        Kind::Launchd => std::fs::read_to_string(chosen.dir.join(format!("dev.fgos.{stem}.plist")))
            .map(|t| (t, false)),
    };
    let (text, systemd) = installed.ok()?;
    if !text.contains(schedule.marker()) {
        return None;
    }
    let mut vars: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if systemd {
            if let Some(body) = line
                .strip_prefix("Environment=\"")
                .and_then(|b| b.strip_suffix('"'))
            {
                let mut plain = String::new();
                let mut chars = body.chars();
                while let Some(c) = chars.next() {
                    plain.push(if c == '\\' {
                        chars.next().unwrap_or(c)
                    } else {
                        c
                    });
                }
                if let Some((k, v)) = plain.split_once('=') {
                    vars.push((k.to_string(), v.to_string()));
                }
            }
        } else if let Some(rest) = line.strip_prefix("<key>") {
            if let Some((k, v)) = rest.split_once("</key><string>") {
                if let Some(v) = v.strip_suffix("</string>") {
                    vars.push((
                        k.to_string(),
                        v.replace("&lt;", "<")
                            .replace("&gt;", ">")
                            .replace("&amp;", "&"),
                    ));
                }
            }
        }
    }
    Some(vars)
}

/// `host` with the tool folders and herdr variables of the installed variables `vars` in place of the caller's.
/// `fixed` and `separator` are the platform's search path rules; `holds` says whether a folder holds a tool.
pub(crate) fn pin_vars(
    host: &Host,
    vars: &[(String, String)],
    fixed: &[String],
    separator: char,
    tools: &[&str],
    holds: &dyn Fn(&str, &str) -> bool,
) -> Host {
    let mut pinned = host.clone();
    pinned.tool_dirs = vars
        .iter()
        .find(|(k, _)| k == "PATH")
        .map(|(_, v)| {
            v.split(separator)
                .filter(|d| !d.is_empty() && !fixed.iter().any(|f| f == d))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    // A wake tool the installed PATH cannot reach at all (a release that starts needing one) is the one
    // thing the caller adds, so such a unit reads as drifted and the fix renders it once.
    let reaches = |dirs: &[String], tool: &str| dirs.iter().chain(fixed).any(|d| holds(d, tool));
    for tool in tools {
        if reaches(&pinned.tool_dirs, tool) {
            continue;
        }
        if let Some(dir) = host.tool_dirs.iter().find(|d| holds(d, tool)) {
            if !pinned.tool_dirs.contains(dir) {
                pinned.tool_dirs.push(dir.clone());
            }
        }
    }
    pinned.herdr_env = vars
        .iter()
        .filter(|(k, _)| k == "HERDR_SOCKET_PATH" || k == "HERDR_SESSION")
        .cloned()
        .collect();
    pinned
}

/// An owned unit whose project directory or binary no longer exists, so nothing in that project can ever
/// turn it off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrandedUnit {
    /// The marker's name (`scheduler-timer`, or a retired timer's), as a doctor row id.
    pub id: &'static str,
    pub stem: String,
    /// What is gone, as `project <path>` or `binary <path>`.
    pub missing: String,
}

/// Every owned unit of any schedule whose project or binary is gone: what the sweep inside
/// [`remove_managed_timer`] removes, listed for the doctor row without sparing any project's own unit.
pub fn stranded_units(env: &TimerEnv) -> Vec<StrandedUnit> {
    let Some(chosen) = env.host.scheduler() else {
        return Vec::new();
    };
    Schedule::ALL
        .into_iter()
        .flat_map(|schedule| chosen.stale_units(schedule, ""))
        .collect()
}

/// What a sweep of stale units did: the units really removed, and the ones it could not remove with why.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Sweep {
    pub removed: Vec<StrandedUnit>,
    pub failed: Vec<(StrandedUnit, String)>,
}

impl Sweep {
    /// One clause naming only what was really removed and each failure; empty when the sweep found nothing.
    pub fn describe(&self, what: &str) -> String {
        let mut parts = Vec::new();
        if !self.removed.is_empty() {
            let stems: Vec<&str> = self.removed.iter().map(|u| u.stem.as_str()).collect();
            parts.push(format!(
                "removed {} stale {what} unit(s) whose project or binary is gone: {}",
                stems.len(),
                stems.join(", ")
            ));
        }
        if !self.failed.is_empty() {
            let each: Vec<String> = self
                .failed
                .iter()
                .map(|(u, why)| format!("{} ({why})", u.stem))
                .collect();
            parts.push(format!(
                "could not remove {} stale {what} unit(s): {}",
                each.len(),
                each.join(", ")
            ));
        }
        parts.join("; ")
    }
}

/// Removes every unit [`stranded_units`] lists, through the sweep [`remove_managed_timer`] runs. Returns what
/// the sweep really removed and what failed.
pub fn remove_stranded_units(env: &TimerEnv) -> Sweep {
    let Some(chosen) = env.host.scheduler() else {
        return Sweep::default();
    };
    let mut all = Sweep::default();
    for schedule in Schedule::ALL {
        let one = chosen.sweep_stale(&env.host, schedule, "", env.run);
        all.removed.extend(one.removed);
        all.failed.extend(one.failed);
    }
    all
}

/// Removes this project's timer of `schedule` and of the retired timers, where they carry their markers
/// (`uninstall` and the move to the machine daemon). Stranded units of other projects go with them. `fixed`
/// says whether the pulse timer itself was there.
pub fn remove_managed_timer(schedule: Schedule, project_root: &Path, env: &TimerEnv) -> Fix {
    let Some(chosen) = env.host.scheduler() else {
        return Fix {
            fixed: false,
            message: format!("skipped: no supported scheduler on {}", env.host.platform),
        };
    };
    let stem = unit_stem(project_root, schedule);
    let swept = chosen.sweep_stale(&env.host, schedule, &stem, env.run);
    let owned = chosen.owned_units(&stem, schedule.marker());
    let mut fix = if owned.is_empty() {
        Fix {
            fixed: false,
            message: "skipped: this project has no timer".to_string(),
        }
    } else {
        chosen.remove_owned(&env.host, &stem, &owned, env.run);
        Fix {
            fixed: true,
            message: schedule.removed(chosen.kind.name(), &stem),
        }
    };
    let retired = chosen.retired_units(project_root);
    for (stem, names) in &retired {
        chosen.remove_owned(&env.host, stem, names, env.run);
    }
    if !retired.is_empty() {
        let stems: Vec<&str> = retired.iter().map(|(s, _)| s.as_str()).collect();
        fix.message = format!(
            "{}; removed retired timer unit(s): {}",
            fix.message,
            stems.join(", ")
        );
    }
    let swept = swept.describe(schedule.label());
    if !swept.is_empty() {
        fix.message = format!("{}; {swept}", fix.message);
    }
    fix
}

/// The unit files an older release wrote, so a test can set up what the removal half finds.
#[cfg(test)]
pub(crate) mod old_unit {
    use super::*;

    /// Writes `project`'s pulse units under `host`'s scheduler directory, carrying `vars`.
    pub(crate) fn write(host: &Host, project: &Path, vars: &BTreeMap<String, String>) {
        let chosen = host.scheduler().unwrap();
        std::fs::create_dir_all(&chosen.dir).unwrap();
        let stem = unit_stem(project, Schedule::SchedulerPulse);
        let marker = Schedule::SchedulerPulse.marker();
        let directory = absolute(project);
        match chosen.kind {
            Kind::Systemd => {
                let mut service = format!("# {marker}\n[Service]\n");
                for (name, value) in vars {
                    service += &format!("Environment={}\n", quote(&format!("{name}={value}")));
                }
                service += &format!(
                    "ExecStart=\"/r/bin/fgos\" scheduler pulse --dir {}\n",
                    quote(&directory)
                );
                std::fs::write(chosen.dir.join(format!("{stem}.service")), service).unwrap();
                std::fs::write(
                    chosen.dir.join(format!("{stem}.timer")),
                    format!("# {marker}\n[Timer]\n"),
                )
                .unwrap();
            }
            Kind::Launchd => {
                let mut plist = format!(
                    "<!-- {marker} -->\n  <array>\n    <string>/r/bin/fgos</string>\n    <string>scheduler</string>\n    <string>pulse</string>\n    <string>--dir</string>\n    <string>{}</string>\n  </array>\n",
                    xml(&directory)
                );
                for (name, value) in vars {
                    plist += &format!(
                        "    <key>{}</key><string>{}</string>\n",
                        xml(name),
                        xml(value)
                    );
                }
                std::fs::write(chosen.dir.join(format!("dev.fgos.{stem}.plist")), plist).unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_scratch::{scratch, Scratch};
    use serde_json::Value;
    use std::cell::RefCell;

    fn host(platform: &str, home: &Path) -> Host {
        Host {
            platform: platform.to_string(),
            home: home.to_path_buf(),
            uid: 501,
            xdg_config_home: Some(home.join("cfg").to_string_lossy().into_owned()),
            state_root: home.join(".local").join("state").join("fgos"),
            tool_dirs: Vec::new(),
            herdr_env: Vec::new(),
            scratch_roots: Vec::new(),
        }
    }

    struct World {
        home: Scratch,
        calls: RefCell<Vec<String>>,
    }

    impl World {
        fn new() -> Self {
            Self {
                home: scratch("home"),
                calls: RefCell::new(Vec::new()),
            }
        }
        fn units(&self) -> PathBuf {
            self.home.join("cfg").join("systemd").join("user")
        }
        fn with<T>(&self, platform: &str, body: impl FnOnce(&TimerEnv) -> T) -> T {
            let run = |program: &str, args: &[String]| -> Result<(), String> {
                self.calls
                    .borrow_mut()
                    .push(format!("{program} {}", args.join(" ")));
                Ok(())
            };
            body(&TimerEnv {
                host: host(platform, &self.home),
                run: &run,
            })
        }
        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
        /// A marked `.service` and `.timer` under `stem`, running `bin` for `project`.
        fn put(&self, stem: &str, marker: &str, bin: &Path, project: &Path) {
            std::fs::create_dir_all(self.units()).unwrap();
            let service = format!(
                "# {marker}\n[Service]\nExecStart={} hook mailbox-sync --dir {} --remote \"origin\"\n",
                quote(&bin.to_string_lossy()),
                quote(&project.to_string_lossy())
            );
            std::fs::write(self.units().join(format!("{stem}.service")), service).unwrap();
            std::fs::write(
                self.units().join(format!("{stem}.timer")),
                format!("# {marker}\n[Timer]\n"),
            )
            .unwrap();
        }
        fn has(&self, stem: &str) -> [bool; 2] {
            ["service", "timer"].map(|ext| self.units().join(format!("{stem}.{ext}")).exists())
        }
    }

    const PULSE: Schedule = Schedule::SchedulerPulse;

    #[test]
    fn the_units_older_releases_wrote_are_recognised_and_read_on_both_platforms() {
        let vectors: Vec<Value> =
            serde_json::from_str(include_str!("../tests/goldens/managed-timer-units.json"))
                .unwrap();
        assert_eq!(vectors.len(), 2);
        for v in vectors {
            let root = PathBuf::from(v["projectRoot"].as_str().unwrap());
            let stem = unit_stem(&root, PULSE);
            assert_eq!(stem, v["stem"].as_str().unwrap());
            for (platform, key) in [("linux", "systemd"), ("darwin", "launchd")] {
                let w = World::new();
                let chosen = host(platform, &w.home).scheduler().unwrap();
                std::fs::create_dir_all(&chosen.dir).unwrap();
                for (name, text) in v[key].as_object().unwrap() {
                    std::fs::write(chosen.dir.join(name), text.as_str().unwrap()).unwrap();
                }
                let at = host(platform, &w.home);
                assert!(installed_units(&at, &root), "{key}");
                assert_eq!(projects_with_timer(&at), vec![root.clone()], "{key}");
                let vars = installed_vars(&chosen, &stem, PULSE).unwrap();
                assert!(
                    vars.iter()
                        .any(|(k, val)| k == "HOME" && val == v["home"].as_str().unwrap()),
                    "{key}: {vars:?}"
                );
                w.with(platform, |env| {
                    assert!(remove_managed_timer(PULSE, &root, env).fixed, "{key}");
                });
                assert_eq!(std::fs::read_dir(&chosen.dir).unwrap().count(), 0, "{key}");
            }
        }
    }

    #[test]
    fn the_doctor_row_lists_gone_project_units_of_the_pulse_and_of_a_retired_timer_and_its_fix_removes_them_while_a_live_project_keeps_its_unit(
    ) {
        let w = World::new();
        let live = scratch("live-project");
        let gone = PathBuf::from("/fgos-test-no-such-project/we \"ird");
        // The sweep also judges the binary, so this one has to exist.
        let bin = w.home.join("fgos");
        std::fs::write(&bin, "").unwrap();
        w.put(&unit_stem(&live, PULSE), PULSE.marker(), &bin, &live);
        w.put(&unit_stem(&gone, PULSE), PULSE.marker(), &bin, &gone);
        let retired = stem_of(&gone, "fgos-watcher");
        w.put(&retired, "fgos-managed: watcher-timer", &bin, &gone);
        w.with("linux", |env| {
            let mut stranded: Vec<_> = stranded_units(env)
                .into_iter()
                .map(|u| (u.id, u.stem, u.missing))
                .collect();
            stranded.sort();
            let missing = format!("project {}", gone.display());
            assert_eq!(
                stranded,
                vec![
                    ("scheduler-timer", unit_stem(&gone, PULSE), missing.clone()),
                    ("watcher-timer", retired.clone(), missing),
                ]
            );
            let swept = remove_stranded_units(env);
            assert_eq!(swept.removed.len(), 2);
            assert!(swept.failed.is_empty(), "{:?}", swept.failed);
            assert!(stranded_units(env).is_empty());
        });
        assert_eq!(w.has(&unit_stem(&live, PULSE)), [true, true]);
    }

    #[test]
    fn removing_a_projects_timer_takes_its_pulse_and_three_retired_units_and_nothing_else() {
        let w = World::new();
        let root = w.home.join("p");
        let other = w.home.join("q");
        let bin = w.home.join("fgos");
        std::fs::write(&bin, "").unwrap();
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let mut mine = vec![unit_stem(&root, PULSE)];
        w.put(&mine[0], PULSE.marker(), &bin, &root);
        for r in &RETIRED {
            let stem = stem_of(&root, r.stem_prefix);
            w.put(&stem, r.marker, &bin, &root);
            mine.push(stem);
        }
        let others = stem_of(&other, "fgos-watcher");
        w.put(&others, "fgos-managed: watcher-timer", &bin, &other);
        let fix = w.with("linux", |env| remove_managed_timer(PULSE, &root, env));
        assert!(fix.fixed, "{}", fix.message);
        for stem in &mine {
            assert_eq!(w.has(stem), [false, false], "{stem}");
            assert!(fix.message.contains(stem.as_str()), "{}", fix.message);
            assert!(w
                .calls()
                .contains(&format!("systemctl --user disable --now {stem}.timer")));
        }
        assert_eq!(w.has(&others), [true, true]);
    }

    #[test]
    fn removing_a_launchd_timer_boots_it_out_of_the_user_domain() {
        let w = World::new();
        let root = w.home.join("p");
        old_unit::write(&host("darwin", &w.home), &root, &BTreeMap::new());
        let stem = unit_stem(&root, PULSE);
        assert!(
            w.with("darwin", |env| remove_managed_timer(PULSE, &root, env))
                .fixed
        );
        assert_eq!(
            w.calls(),
            vec![format!("launchctl bootout gui/501/dev.fgos.{stem}")]
        );
    }

    #[test]
    fn removing_a_timer_also_sweeps_marked_units_whose_project_or_binary_is_gone_and_keeps_live_and_unmarked_ones(
    ) {
        let w = World::new();
        let live_bin = w.home.join("live-fgos");
        let live_dir = w.home.join("live-project");
        std::fs::write(&live_bin, "").unwrap();
        std::fs::create_dir_all(&live_dir).unwrap();
        let gone = w.home.join("gone");
        let marker = PULSE.marker();
        let stem = |n: u8| format!("fgos-mailbox-sync-aaaa000{n}");
        w.put(&stem(1), marker, &live_bin, &gone); // project gone
        w.put(&stem(2), marker, &gone, &live_dir); // binary gone
        w.put(&stem(3), marker, &live_bin, &live_dir); // live
        w.put(&stem(4), "unrelated", &gone, &gone); // not ours
        let fix = w.with("linux", |env| {
            remove_managed_timer(PULSE, Path::new("/p"), env)
        });
        assert!(!fix.fixed, "{}", fix.message);
        assert!(
            fix.message
                .contains("removed 2 stale scheduler pulse unit(s)")
                && fix.message.contains(&format!("{}, {}", stem(1), stem(2)))
                && !fix.message.contains("could not remove"),
            "the message names only the units really removed: {}",
            fix.message
        );
        for n in [1, 2] {
            assert_eq!(w.has(&stem(n)), [false, false], "{n}");
        }
        for n in [3, 4] {
            assert_eq!(w.has(&stem(n)), [true, true], "{n}");
        }
        assert!(
            !w.calls()
                .iter()
                .any(|c| c.contains("aaaa0003") || c.contains("aaaa0004")),
            "{:?}",
            w.calls()
        );
    }

    #[test]
    fn a_unit_without_the_marker_is_never_removed_even_under_this_projects_name() {
        let w = World::new();
        let root = Path::new("/p");
        std::fs::create_dir_all(w.units()).unwrap();
        let unmarked = w.units().join(format!("{}.timer", unit_stem(root, PULSE)));
        std::fs::write(&unmarked, "[Timer]\nOnBootSec=1\n").unwrap();
        let fix = w.with("linux", |env| remove_managed_timer(PULSE, root, env));
        assert!(!fix.fixed);
        assert!(unmarked.exists());
        assert!(w.calls().is_empty());
    }

    #[test]
    fn the_probe_path_adds_the_homebrew_folder_only_on_darwin() {
        let home = Path::new("/home/u");
        assert_eq!(
            host("linux", home).probe_path(),
            "/home/u/.local/bin:/usr/local/bin:/usr/bin:/bin"
        );
        assert_eq!(
            host("darwin", home).probe_path(),
            "/home/u/.local/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_pulse_environment_carries_the_wake_tool_folders_and_herdr_variables_of_the_caller() {
        use std::os::unix::fs::PermissionsExt;
        let tools = scratch("tools");
        let dirs: Vec<String> = [("nvm/bin", "node"), ("cargo/bin", "cargo")]
            .map(|(dir, tool)| {
                let dir = tools.join(dir);
                std::fs::create_dir_all(&dir).unwrap();
                let file = dir.join(tool);
                std::fs::write(&file, "#!/bin/sh\n").unwrap();
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
                dir.to_string_lossy().into_owned()
            })
            .to_vec();
        let path = format!("{}:{}:/usr/bin:relative", dirs[0], dirs[1]);
        assert_eq!(resolve_tool_dirs(&path, &WAKE_TOOLS), dirs);
        for (platform, names) in [
            (
                "linux",
                vec!["PATH", "HOME", "HERDR_SOCKET_PATH", "XDG_RUNTIME_DIR"],
            ),
            ("darwin", vec!["PATH", "HOME", "HERDR_SOCKET_PATH"]),
        ] {
            let mut at = host(platform, Path::new("/home/u"));
            at.tool_dirs = dirs.clone();
            at.herdr_env = vec![("HERDR_SOCKET_PATH".to_string(), "/run/h.sock".to_string())];
            let vars = PULSE.service_vars(&at);
            let got: Vec<&str> = vars.iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(got, names, "{platform}");
            assert_eq!(
                vars[0].1,
                format!("{}:{}:{}", at.probe_path(), dirs[0], dirs[1])
            );
        }
    }

    #[test]
    fn each_platform_has_its_scheduler_directory_and_others_have_none() {
        let home = Path::new("/h");
        let mut linux = host("linux", home);
        linux.xdg_config_home = None;
        assert_eq!(
            linux.scheduler(),
            Some(Scheduler {
                kind: Kind::Systemd,
                dir: PathBuf::from("/h/.config/systemd/user")
            })
        );
        assert_eq!(
            host("darwin", home).scheduler().unwrap().dir,
            PathBuf::from("/h/Library/LaunchAgents")
        );
        assert_eq!(host("win32", home).scheduler(), None);
    }

    #[test]
    fn a_value_with_percent_dollar_or_a_control_character_is_refused() {
        assert_eq!(refuse_unsafe_unit_values(&[("bin", "/b/fgos")]), Ok(()));
        for bad in [
            "/x%h",
            "/x$HOME",
            "/x${PATH}",
            "/x\nExecStartPost=/bin/sh",
            "/x\u{7}",
            "/x\u{7f}",
        ] {
            let err = refuse_unsafe_unit_values(&[("ok", "/a"), ("PATH", bad)]).unwrap_err();
            assert!(err.contains("refuses PATH"), "{bad:?}: {err}");
        }
    }

    #[test]
    fn the_real_scheduler_call_starts_only_the_two_front_ends() {
        let err = run_scheduler_call("sh", &["-c".to_string(), "true".to_string()]).unwrap_err();
        assert_eq!(err, "a managed timer does not start sh");
    }
}
