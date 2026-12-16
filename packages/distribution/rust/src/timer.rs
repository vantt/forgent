//! The OS timers fgOS writes per project: a systemd user timer on Linux, a launchd agent on macOS.
//!
//! A schedule is data (what it runs, how often, how doctor words it); render, scheduler lookup, the owned-unit
//! check and the fix are shared by every schedule. Three exist: `mailbox-sync` takes mail on a machine nobody is
//! typing on, `account-probe` sweeps every provider account between runs, `watcher-tick` wakes the project
//! supervisor's watcher. Every unit carries its schedule's
//! marker line and only a unit with that marker is ever removed, so `fix` removes the timer of a project that
//! turned its schedule off and never touches a unit it did not write.
//!
//! The platform is a value chosen at run time ([`Host::platform`]), so the units and plists of both systems are
//! rendered and tested on any host; only the `systemctl` and `launchctl` calls are platform work, and they go
//! through the one bounded runner of the process door.

use fgos_config::machine::{home_dir, project_snapshot};
use fgos_config::snapshot::SnapshotError;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A timer's scheduler calls are bounded: a hung service manager never holds a verb.
const SCHEDULER_TIMEOUT: Duration = Duration::from_secs(15);

/// Config refusals that say the door failed, not that a config file is unusable.
const DOOR_FAILURE_IDS: [&str; 4] = [
    "config-request-invalid",
    "config-io",
    "config-trusted-root-unresolved",
    "config-internal-error",
];

/// One schedule fgOS keeps a timer for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    MailboxSync,
    AccountProbe,
    WatcherTick,
}

/// What a project's config asks of a schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub interval_sec: u64,
    /// The Event Store remote; only the mailbox sync names one.
    pub remote: Option<String>,
}

/// A command word is written as is, or is a path or name the unit syntax may need to quote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    Plain(&'static str),
    Named { name: &'static str, value: String },
}

/// The doctor answer for one timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub passed: bool,
    pub message: String,
}

/// The fix answer for one timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub fixed: bool,
    pub message: String,
}

impl Schedule {
    pub const ALL: [Schedule; 3] = [
        Schedule::MailboxSync,
        Schedule::AccountProbe,
        Schedule::WatcherTick,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::MailboxSync => "mailbox-sync",
            Self::AccountProbe => "account-probe",
            Self::WatcherTick => "watcher-tick",
        }
    }

    /// The doctor row and fix id of this schedule's timer: the marker's name.
    pub fn id(self) -> &'static str {
        self.marker().trim_start_matches("fgos-managed: ")
    }

    fn label(self) -> &'static str {
        match self {
            Self::MailboxSync => "mailbox sync",
            Self::AccountProbe => "account probe",
            Self::WatcherTick => "watcher tick",
        }
    }

    /// The marker line every unit of this schedule carries.
    pub fn marker(self) -> &'static str {
        match self {
            Self::MailboxSync => "fgos-managed: mailbox-sync-timer",
            Self::AccountProbe => "fgos-managed: account-probe-timer",
            Self::WatcherTick => "fgos-managed: watcher-timer",
        }
    }

    fn stem_prefix(self) -> &'static str {
        match self {
            Self::MailboxSync => "fgos-mailbox-sync",
            Self::AccountProbe => "fgos-account-probe",
            Self::WatcherTick => "fgos-watcher",
        }
    }

    fn service_description(self) -> &'static str {
        match self {
            Self::MailboxSync => "fgOS mailbox sync (takes mail from other machines)",
            Self::AccountProbe => {
                "fgOS account probe (calls each provider account directly and records what it found)"
            }
            Self::WatcherTick => {
                "fgOS watcher tick (wakes the project supervisor's watcher, which decides nothing itself)"
            }
        }
    }

    fn timer_description(self) -> &'static str {
        match self {
            Self::MailboxSync => "fgOS mailbox sync timer",
            Self::AccountProbe => "fgOS account probe timer",
            Self::WatcherTick => "fgOS watcher tick timer",
        }
    }

    /// What the project's config asks of this schedule; `None` while it is off. `config` is the project's
    /// effective config value (`None` when its file is unusable, which reads as off).
    pub fn schedule_of(self, config: Option<&Value>) -> Option<Found> {
        let config = config?;
        match self {
            Self::MailboxSync => {
                if config.pointer("/mailbox/crossMachine/enabled") != Some(&Value::Bool(true)) {
                    return None;
                }
                let interval_sec = integer(config.pointer("/eventStore/sync/intervalSec")?)?;
                let remote = config.pointer("/eventStore/remote")?.as_str()?;
                if remote.is_empty() {
                    return None;
                }
                Some(Found {
                    interval_sec,
                    remote: Some(remote.to_string()),
                })
            }
            Self::AccountProbe => Some(Found {
                interval_sec: integer(config.pointer("/dispatch/probeAccount/intervalSec")?)?,
                remote: None,
            }),
            // The tick skips its own work while idle, so the unit only ever uses the active interval.
            Self::WatcherTick => {
                if config.pointer("/watcher/enabled") != Some(&Value::Bool(true)) {
                    return None;
                }
                Some(Found {
                    interval_sec: integer(config.pointer("/watcher/activeIntervalSec")?)?,
                    remote: None,
                })
            }
        }
    }

    fn command(self, found: &Found, project_root: &Path) -> Vec<Word> {
        let dir = Word::Named {
            name: "projectRoot",
            value: absolute(project_root),
        };
        match self {
            Self::MailboxSync => vec![
                Word::Plain("hook"),
                Word::Plain("mailbox-sync"),
                Word::Plain("--dir"),
                dir,
                Word::Plain("--remote"),
                Word::Named {
                    name: "remote",
                    value: found.remote.clone().unwrap_or_default(),
                },
            ],
            // The direct leg only: a timer has no herdr session, so the harness leg would open no pane.
            Self::AccountProbe => vec![
                Word::Plain("dispatch"),
                Word::Plain("probe-account"),
                Word::Plain("--all"),
                Word::Plain("--record"),
                Word::Plain("--leg"),
                Word::Plain("direct"),
                Word::Plain("--dir"),
                dir,
            ],
            Self::WatcherTick => vec![
                Word::Plain("watcher"),
                Word::Plain("tick"),
                Word::Plain("--dir"),
                dir,
            ],
        }
    }

    /// Whether processes the service starts must outlive its run. The watcher starts a supervisor head from
    /// a oneshot unit; the scheduler's default would kill that head when the unit exits.
    fn leaves_started_processes_running(self) -> bool {
        matches!(self, Self::WatcherTick)
    }

    /// The service's environment. The probe reads PATH to find the provider CLIs; nothing secret. The watcher
    /// also starts a head, which needs account homes (HOME) and the runtime socket directory.
    fn service_vars(self, host: &Host) -> Vec<(String, String)> {
        match self {
            Self::MailboxSync => Vec::new(),
            Self::AccountProbe => vec![("PATH".to_string(), host.probe_path())],
            Self::WatcherTick => {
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
        }
    }

    fn off(self) -> &'static str {
        match self {
            Self::MailboxSync => "cross-machine mail is not enabled here (or eventStore.sync.intervalSec is 0), so no timer is needed",
            Self::AccountProbe => "the account probe is not scheduled here (dispatch.probeAccount.intervalSec is 0), so no timer is needed",
            Self::WatcherTick => "the watcher is not enabled here (watcher.enabled is false), so no timer is needed",
        }
    }

    fn no_scheduler(self) -> &'static str {
        match self {
            Self::MailboxSync => "mail is taken when a session runs a tool",
            Self::AccountProbe => "run fgos dispatch probe-account --all --record by hand",
            Self::WatcherTick => "supervision does not run on this platform (no timer scheduler)",
        }
    }

    fn orphan(self, kind: &str, stem: &str) -> String {
        match self {
            Self::MailboxSync => {
                format!("{kind} timer {stem} is still installed but cross-machine mail is off here")
            }
            Self::AccountProbe => format!(
                "{kind} timer {stem} is still installed but dispatch.probeAccount.intervalSec is 0 here"
            ),
            Self::WatcherTick => {
                format!("{kind} timer {stem} is still installed but watcher.enabled is false here")
            }
        }
    }

    fn active(self, kind: &str, stem: &str, found: &Found) -> String {
        match self {
            Self::MailboxSync => format!(
                "{kind} timer {stem} takes mail every {} s, even when no session is running a tool",
                found.interval_sec
            ),
            Self::AccountProbe => format!(
                "{kind} timer {stem} probes every account every {} s",
                found.interval_sec
            ),
            Self::WatcherTick => format!(
                "{kind} timer {stem} wakes the watcher every {} s",
                found.interval_sec
            ),
        }
    }

    fn broken(self, kind: &str, state: &str, stem: &str) -> String {
        match self {
            Self::MailboxSync => format!("no working {kind} timer ({state}) for {stem}: mail from another machine waits until a session there runs a tool"),
            Self::AccountProbe => format!(
                "no working {kind} timer ({state}) for {stem}: no account is probed between runs"
            ),
            Self::WatcherTick => format!(
                "no working {kind} timer ({state}) for {stem}: nothing wakes the watcher, so supervision waits until a session wakes it"
            ),
        }
    }

    fn removed(self, kind: &str, stem: &str) -> String {
        match self {
            Self::MailboxSync => {
                format!("removed {kind} timer {stem}: cross-machine mail is off here")
            }
            Self::AccountProbe => {
                format!("removed {kind} timer {stem}: the account probe is off here")
            }
            Self::WatcherTick => {
                format!("removed {kind} timer {stem}: the watcher is off here")
            }
        }
    }
}

fn integer(value: &Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| {
            value
                .as_f64()
                .filter(|n| n.fract() == 0.0 && *n >= 0.0)
                .map(|n| n as u64)
        })
        .filter(|n| *n > 0)
}

/// `path` made absolute against the process directory and lexically normalised (Node's `path.resolve`). The
/// text is read by the rules of the platform it names, never the host's: a `/`-rooted path keeps `/`, a drive or
/// UNC path keeps `\`, so a unit renders and hashes the same on every host.
fn absolute(path: &Path) -> String {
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
    let digest = Sha256::digest(absolute(project_root).as_bytes());
    let hex: String = digest.iter().take(4).map(|b| format!("{b:02x}")).collect();
    format!("{}-{hex}", schedule.stem_prefix())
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

/// Every value a unit would carry that a person or a path decides: the binary, the named words, the variables.
fn unit_values<'a>(
    bin: &'a str,
    words: &'a [Word],
    vars: &'a [(String, String)],
) -> Vec<(&'a str, &'a str)> {
    let mut values = vec![("bin", bin)];
    for word in words {
        if let Word::Named { name, value } = word {
            values.push((name, value));
        }
    }
    values.extend(vars.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    values
}

fn quote(text: &str) -> String {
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

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// What a unit renders from.
pub struct UnitSpec<'a> {
    pub stem: &'a str,
    pub bin: &'a str,
    pub words: &'a [Word],
    pub vars: &'a [(String, String)],
    pub interval_sec: u64,
    pub schedule: Schedule,
}

/// The two systemd user units: the service runs the child once; the timer repeats it. Name and text, in order.
pub fn render_systemd(spec: &UnitSpec) -> Result<Vec<(String, String)>, String> {
    refuse_unsafe_unit_values(&unit_values(spec.bin, spec.words, spec.vars))?;
    let words = spec
        .words
        .iter()
        .map(|w| match w {
            Word::Plain(text) => (*text).to_string(),
            Word::Named { value, .. } => quote(value),
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut service = vec![
        format!("# {}", spec.schedule.marker()),
        "[Unit]".to_string(),
        format!("Description={}", spec.schedule.service_description()),
        String::new(),
        "[Service]".to_string(),
        "Type=oneshot".to_string(),
    ];
    if spec.schedule.leaves_started_processes_running() {
        service.push("KillMode=process".to_string());
    }
    service.extend(
        spec.vars
            .iter()
            .map(|(name, value)| format!("Environment={}", quote(&format!("{name}={value}")))),
    );
    service.push(format!("ExecStart={} {words}", quote(spec.bin)));
    service.push(String::new());
    let timer = [
        format!("# {}", spec.schedule.marker()),
        "[Unit]".to_string(),
        format!("Description={}", spec.schedule.timer_description()),
        String::new(),
        "[Timer]".to_string(),
        "OnBootSec=60".to_string(),
        format!("OnUnitActiveSec={}", spec.interval_sec),
        // systemd's default accuracy is one minute: a 60 s timer would then fire about every 120 s.
        "AccuracySec=1s".to_string(),
        String::new(),
        "[Install]".to_string(),
        "WantedBy=timers.target".to_string(),
        String::new(),
    ];
    Ok(vec![
        (format!("{}.service", spec.stem), service.join("\n")),
        (format!("{}.timer", spec.stem), timer.join("\n")),
    ])
}

/// The launchd agent: the same child on a fixed interval.
pub fn render_launchd(spec: &UnitSpec) -> Result<Vec<(String, String)>, String> {
    refuse_unsafe_unit_values(&unit_values(spec.bin, spec.words, spec.vars))?;
    let mut lines = vec![
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_string(),
        format!("<!-- {} -->", spec.schedule.marker()),
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">".to_string(),
        "<plist version=\"1.0\">".to_string(),
        "<dict>".to_string(),
        format!("  <key>Label</key><string>dev.fgos.{}</string>", spec.stem),
        "  <key>ProgramArguments</key>".to_string(),
        "  <array>".to_string(),
    ];
    lines.push(format!("    <string>{}</string>", xml(spec.bin)));
    for word in spec.words {
        let text = match word {
            Word::Plain(text) => (*text).to_string(),
            Word::Named { value, .. } => value.clone(),
        };
        lines.push(format!("    <string>{}</string>", xml(&text)));
    }
    lines.push("  </array>".to_string());
    if !spec.vars.is_empty() {
        lines.push("  <key>EnvironmentVariables</key>".to_string());
        lines.push("  <dict>".to_string());
        lines.extend(
            spec.vars
                .iter()
                .map(|(k, v)| format!("    <key>{}</key><string>{}</string>", xml(k), xml(v))),
        );
        lines.push("  </dict>".to_string());
    }
    if spec.schedule.leaves_started_processes_running() {
        lines.push("  <key>AbandonProcessGroup</key><true/>".to_string());
    }
    lines.push(format!(
        "  <key>StartInterval</key><integer>{}</integer>",
        spec.interval_sec
    ));
    lines.push("  <key>RunAtLoad</key><true/>".to_string());
    lines.push("</dict>".to_string());
    lines.push("</plist>".to_string());
    lines.push(String::new());
    Ok(vec![(
        format!("dev.fgos.{}.plist", spec.stem),
        lines.join("\n"),
    )])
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
    /// home default). A unit started by the scheduler carries none of those variables, so it can reach only
    /// the default root under `home`.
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

/// The binaries a watcher wake launches: the payload's Node, herdr and the agent CLIs the runner starts, and
/// cargo, which a head's land regeneration needs to build the git addon.
const WAKE_TOOLS: [&str; 5] = ["node", "herdr", "claude", "codex", "cargo"];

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
    fn is_scratch_project(&self, project_root: &Path) -> bool {
        !project_root.starts_with(&self.home)
            && self
                .scratch_roots
                .iter()
                .any(|r| project_root.starts_with(r))
    }

    /// The state root a scheduler-started unit resolves: `<home>/.local/state/fgos`.
    fn unit_state_root(&self) -> PathBuf {
        self.home.join(".local").join("state").join("fgos")
    }

    /// The folders a user-level CLI install lands in; a timer's service starts with a bare system PATH.
    fn probe_path(&self) -> String {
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

    /// The watcher's PATH: the fixed folders, then the install-time tool folders not already among them.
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

    fn domain(&self) -> String {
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

/// The scheduler calls of a real run: a cleared environment plus the few variables a per-user service
/// manager needs to find its bus, bounded by [`SCHEDULER_TIMEOUT`]. The only programs started are the two
/// scheduler front ends.
pub fn run_scheduler_call(program: &str, args: &[String]) -> Result<(), String> {
    if program != "systemctl" && program != "launchctl" {
        return Err(format!("a managed timer does not start {program}"));
    }
    let mut env = vec![(
        "PATH".to_string(),
        "/usr/local/bin:/usr/bin:/bin".to_string(),
    )];
    for key in [
        "HOME",
        "USER",
        "LOGNAME",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
    ] {
        if let Some(value) = std::env::var(key).ok().filter(|v| !v.is_empty()) {
            env.push((key.to_string(), value));
        }
    }
    let command_line = format!("{program} {}", args.join(" "));
    match fgos_process::spawn::run_bounded(program, args, &env, None, None, SCHEDULER_TIMEOUT) {
        Ok(fgos_process::spawn::Outcome::Exited(out)) if out.status.success() => Ok(()),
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

fn strings(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|p| (*p).to_string()).collect()
}

impl Scheduler {
    fn render(&self, spec: &UnitSpec) -> Result<Vec<(String, String)>, String> {
        match self.kind {
            Kind::Systemd => render_systemd(spec),
            Kind::Launchd => render_launchd(spec),
        }
    }

    fn enabled(&self, host: &Host, stem: &str, run: Run) -> Result<(), String> {
        match self.kind {
            Kind::Systemd => run(
                "systemctl",
                &strings(&["--user", "is-enabled", &format!("{stem}.timer")]),
            ),
            Kind::Launchd => run(
                "launchctl",
                &strings(&["print", &format!("{}/dev.fgos.{stem}", host.domain())]),
            ),
        }
    }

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

    fn enable(&self, host: &Host, stem: &str, run: Run) -> Result<(), String> {
        match self.kind {
            Kind::Systemd => {
                run("systemctl", &strings(&["--user", "daemon-reload"]))?;
                run(
                    "systemctl",
                    &strings(&["--user", "enable", "--now", &format!("{stem}.timer")]),
                )
            }
            Kind::Launchd => {
                let file = self.dir.join(format!("dev.fgos.{stem}.plist"));
                let domain = host.domain();
                // Not loaded yet is fine.
                let _ = run(
                    "launchctl",
                    &strings(&["bootout", &format!("{domain}/dev.fgos.{stem}")]),
                );
                run(
                    "launchctl",
                    &strings(&["bootstrap", &domain, &file.to_string_lossy()]),
                )
            }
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
                if std::fs::read_to_string(&timer).is_ok_and(|t| t.contains(schedule.marker())) {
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
            if !text.contains(schedule.marker()) {
                continue;
            }
            let (bin, dir) = unit_targets(&text, self.kind);
            let gone = |p: &Option<String>| p.clone().filter(|p| !Path::new(p).exists());
            let missing = match (gone(&dir), gone(&bin)) {
                (Some(dir), _) => format!("project {dir}"),
                (None, Some(bin)) => format!("binary {bin}"),
                (None, None) => continue,
            };
            stale.push(StrandedUnit {
                schedule,
                stem: stem.to_string(),
                missing,
            });
        }
        stale
    }

    /// The unit files of this project's timer that carry the schedule's marker, by name.
    fn owned_units(&self, stem: &str, schedule: Schedule) -> Vec<String> {
        let spec = UnitSpec {
            stem,
            bin: "x",
            words: &[],
            vars: &[],
            interval_sec: 1,
            schedule,
        };
        let Ok(names) = self.render(&spec) else {
            return Vec::new();
        };
        names
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| {
                std::fs::read_to_string(self.dir.join(name))
                    .map(|text| text.contains(schedule.marker()))
                    .unwrap_or(false)
            })
            .collect()
    }
}

/// What a timer call needs from outside: the machine, the config read, the host binary lookup and the
/// scheduler call. [`TimerEnv::system`] is the real one; a test replaces any part.
pub struct TimerEnv<'a> {
    pub host: Host,
    /// The project's effective config value; `Ok(None)` when its file is unusable, `Err` when the door failed.
    pub config: &'a dyn Fn(&Path) -> Result<Option<Value>, String>,
    pub host_bin: &'a dyn Fn(&Path) -> Option<PathBuf>,
    pub run: Run<'a>,
}

/// The project's effective config value through the config crate, with Node's reading of a failure: an
/// unusable file reads as off, a failure of the door is an error.
pub fn read_project_config(root: &Path) -> Result<Option<Value>, String> {
    match project_snapshot(root, |key| std::env::var(key).ok()) {
        Ok(snapshot) => Ok(Some(snapshot.value)),
        Err(SnapshotError::Refused(refusals)) => {
            match refusals.iter().find(|r| DOOR_FAILURE_IDS.contains(&r.code)) {
                Some(failure) => Err(failure.to_string()),
                None => Ok(None),
            }
        }
        Err(SnapshotError::Io(e)) => Err(e.to_string()),
    }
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
    /// The real machine: the config crate, the activation record, the scheduler front ends. `None` when no
    /// home directory is known.
    pub fn system() -> Option<TimerEnv<'static>> {
        Some(TimerEnv {
            host: Host::system(|key| std::env::var(key).ok())?,
            config: &read_project_config,
            host_bin: &crate::activated_host_bin,
            run: &run_scheduler_call,
        })
    }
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

enum Plan {
    Orphan {
        chosen: Scheduler,
        stem: String,
        owned: Vec<String>,
    },
    Skip(String),
    Refused(String),
    Ready {
        chosen: Scheduler,
        stem: String,
        files: Vec<(String, String)>,
        found: Found,
    },
}

/// What to do for one schedule: `found` is what the config asks (`None` removes an owned timer).
fn plan(schedule: Schedule, project_root: &Path, found: Option<Found>, env: &TimerEnv) -> Plan {
    let chosen = env.host.scheduler();
    let Some(found) = found else {
        let stem = unit_stem(project_root, schedule);
        let owned = chosen
            .as_ref()
            .map(|c| c.owned_units(&stem, schedule))
            .unwrap_or_default();
        return match chosen {
            Some(chosen) if !owned.is_empty() => Plan::Orphan {
                chosen,
                stem,
                owned,
            },
            _ => Plan::Skip(schedule.off().to_string()),
        };
    };
    let Some(chosen) = chosen else {
        return Plan::Skip(format!(
            "no supported scheduler on {}; {}",
            env.host.platform,
            schedule.no_scheduler()
        ));
    };
    // A unit cannot carry a private state root, so on one it would look in the default store and fail on every
    // tick (a scratch or benchmark project).
    if env.host.state_root != env.host.unit_state_root() {
        return Plan::Skip(format!(
            "this project's state root {} is not the default {} a scheduled unit can reach, so the timer would always fail",
            env.host.state_root.display(),
            env.host.unit_state_root().display()
        ));
    }
    // A project in a scratch folder is throwaway, so a timer for it would outlive it and fail on every tick.
    if env.host.is_scratch_project(project_root) {
        return Plan::Skip(format!(
            "this project {} is in a scratch folder (/tmp, /var/tmp or $TMPDIR), so no timer is installed for it",
            project_root.display()
        ));
    }
    // The activated release for this project, chosen by the launcher's rule: `<state root>/releases/
    // <artifactDigest>`, with a disagreeing `releasePath` refused, so the timer runs the release plain `fgos`
    // runs; never the project's tier-0 shim.
    let Some(bin) = (env.host_bin)(project_root) else {
        return Plan::Skip(
            "no activated fgos host resolves here, so the timer cannot name one".to_string(),
        );
    };
    let stem = unit_stem(project_root, schedule);
    let words = schedule.command(&found, project_root);
    let host = match schedule {
        Schedule::WatcherTick => pin_installed_caller_env(&env.host, &chosen, &stem, schedule),
        _ => env.host.clone(),
    };
    let vars = schedule.service_vars(&host);
    let spec = UnitSpec {
        stem: &stem,
        bin: &bin.to_string_lossy(),
        words: &words,
        vars: &vars,
        interval_sec: found.interval_sec,
        schedule,
    };
    match chosen.render(&spec) {
        Ok(files) => Plan::Ready {
            chosen,
            stem,
            files,
            found,
        },
        Err(message) => Plan::Refused(message),
    }
}

/// The values the installing environment decided, as an installed unit carries them: the PATH folders beyond
/// the fixed ones and the herdr variables. A unit's content must not depend on who reads or rewrites it, so
/// once a unit with this schedule's marker is installed these lines are its own, never the caller's.
fn pin_installed_caller_env(
    host: &Host,
    chosen: &Scheduler,
    stem: &str,
    schedule: Schedule,
) -> Host {
    let installed = match chosen.kind {
        Kind::Systemd => {
            std::fs::read_to_string(chosen.dir.join(format!("{stem}.service"))).map(|t| (t, true))
        }
        Kind::Launchd => std::fs::read_to_string(chosen.dir.join(format!("dev.fgos.{stem}.plist")))
            .map(|t| (t, false)),
    };
    let Ok((text, systemd)) = installed else {
        return host.clone();
    };
    if !text.contains(schedule.marker()) {
        return host.clone();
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
    let fixed: Vec<String> = host.probe_path().split(':').map(str::to_string).collect();
    let mut pinned = host.clone();
    pinned.tool_dirs = vars
        .iter()
        .find(|(k, _)| k == "PATH")
        .map(|(_, v)| {
            v.split(':')
                .filter(|d| !d.is_empty() && !fixed.iter().any(|f| f == d))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    // A wake tool the installed PATH cannot reach at all (a release that starts needing one) is the one
    // thing the caller adds, so such a unit reads as drifted and the fix renders it once.
    let reaches = |dirs: &[String], tool: &str| {
        dirs.iter()
            .chain(fixed.iter())
            .any(|d| is_executable_path(&Path::new(d).join(tool)))
    };
    for tool in WAKE_TOOLS {
        if reaches(&pinned.tool_dirs, tool) {
            continue;
        }
        if let Some(dir) = host
            .tool_dirs
            .iter()
            .find(|d| is_executable_path(&Path::new(d).join(tool)))
        {
            if !pinned.tool_dirs.contains(dir) {
                pinned.tool_dirs.push(dir.clone());
            }
        }
    }
    pinned.herdr_env = vars
        .into_iter()
        .filter(|(k, _)| k == "HERDR_SOCKET_PATH" || k == "HERDR_SESSION")
        .collect();
    pinned
}

fn found_of(
    schedule: Schedule,
    project_root: &Path,
    env: &TimerEnv,
) -> Result<Option<Found>, String> {
    Ok(schedule.schedule_of((env.config)(project_root)?.as_ref()))
}

fn state_of(
    env: &TimerEnv,
    chosen: &Scheduler,
    files: &[(String, String)],
    stem: &str,
) -> &'static str {
    for (name, text) in files {
        match std::fs::read_to_string(chosen.dir.join(name)) {
            Err(_) => return "missing",
            Ok(have) if have != *text => return "stale",
            Ok(_) => {}
        }
    }
    if chosen.enabled(&env.host, stem, env.run).is_err() {
        return "disabled";
    }
    "ok"
}

/// Doctor's reading of one schedule's timer for this project. An `Err` is a failed config door.
pub fn check_managed_timer(
    schedule: Schedule,
    project_root: &Path,
    env: &TimerEnv,
) -> Result<Check, String> {
    check_with(
        schedule,
        project_root,
        found_of(schedule, project_root, env)?,
        env,
    )
}

/// [`check_managed_timer`] with the config reading replaced by `found`.
pub fn check_with(
    schedule: Schedule,
    project_root: &Path,
    found: Option<Found>,
    env: &TimerEnv,
) -> Result<Check, String> {
    Ok(match plan(schedule, project_root, found, env) {
        Plan::Orphan { chosen, stem, .. } => Check {
            passed: false,
            message: format!(
                "{} (fgos doctor --fix removes it; only files with the {} marker are touched)",
                schedule.orphan(chosen.kind.name(), &stem),
                schedule.marker()
            ),
        },
        Plan::Skip(message) => Check {
            passed: true,
            message,
        },
        Plan::Refused(message) => Check {
            passed: true,
            message: format!("warning: no {} timer: {message}", schedule.label()),
        },
        Plan::Ready {
            chosen,
            stem,
            files,
            found,
        } => {
            let state = state_of(env, &chosen, &files, &stem);
            if state == "ok" {
                Check {
                    passed: true,
                    message: schedule.active(chosen.kind.name(), &stem, &found),
                }
            } else {
                Check {
                    passed: false,
                    message: format!(
                        "{} (fgos doctor --fix writes it under {})",
                        schedule.broken(chosen.kind.name(), state, &stem),
                        chosen.dir.display()
                    ),
                }
            }
        }
    })
}

/// Writes the unit files and enables them; leaves any other unit as it was. An `Err` is a failed config door.
pub fn fix_managed_timer(
    schedule: Schedule,
    project_root: &Path,
    env: &TimerEnv,
) -> Result<Fix, String> {
    Ok(fix_with(
        schedule,
        project_root,
        found_of(schedule, project_root, env)?,
        env,
    ))
}

/// Removes this project's timer of `schedule` when it carries the marker, whatever the config says
/// (`uninstall` and a project that turned the schedule off).
pub fn remove_managed_timer(schedule: Schedule, project_root: &Path, env: &TimerEnv) -> Fix {
    fix_with(schedule, project_root, None, env)
}

/// An owned unit whose project directory or binary no longer exists, so nothing in that project can ever
/// turn it off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrandedUnit {
    pub schedule: Schedule,
    pub stem: String,
    /// What is gone, as `project <path>` or `binary <path>`.
    pub missing: String,
}

/// Every owned unit of any schedule whose project or binary is gone: what the sweep inside [`fix_with`]
/// removes, listed for the doctor row without sparing any project's own unit.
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

/// Removes every unit [`stranded_units`] lists, through the sweep [`fix_with`] runs. Returns what the sweep
/// really removed and what failed.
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

/// [`fix_managed_timer`] with the config reading replaced by `found`.
pub fn fix_with(
    schedule: Schedule,
    project_root: &Path,
    found: Option<Found>,
    env: &TimerEnv,
) -> Fix {
    let swept = env
        .host
        .scheduler()
        .map(|chosen| {
            chosen.sweep_stale(
                &env.host,
                schedule,
                &unit_stem(project_root, schedule),
                env.run,
            )
        })
        .unwrap_or_default();
    let mut fix = fix_planned(schedule, project_root, found, env);
    let swept = swept.describe(schedule.label());
    if !swept.is_empty() {
        fix.message = format!("{}; {swept}", fix.message);
    }
    fix
}

fn fix_planned(
    schedule: Schedule,
    project_root: &Path,
    found: Option<Found>,
    env: &TimerEnv,
) -> Fix {
    match plan(schedule, project_root, found, env) {
        Plan::Orphan {
            chosen,
            stem,
            owned,
        } => {
            // Not loaded: the files are still removed.
            let _ = chosen.disable(&env.host, &stem, env.run);
            for name in owned {
                let _ = std::fs::remove_file(chosen.dir.join(name));
            }
            Fix {
                fixed: true,
                message: schedule.removed(chosen.kind.name(), &stem),
            }
        }
        Plan::Skip(message) | Plan::Refused(message) => Fix {
            fixed: false,
            message: format!("skipped: {message}"),
        },
        Plan::Ready {
            chosen,
            stem,
            files,
            found,
        } => {
            if let Err(e) = std::fs::create_dir_all(&chosen.dir) {
                return Fix {
                    fixed: false,
                    message: format!("could not create {}: {e}", chosen.dir.display()),
                };
            }
            for (name, text) in &files {
                if let Err(e) = fgos_durable_file::replace_durably_with_mode(
                    &chosen.dir,
                    name,
                    text.as_bytes(),
                    0o644,
                ) {
                    // Installed but not made durable still leaves the unit in place.
                    if e.installed.is_none() {
                        return Fix {
                            fixed: false,
                            message: format!(
                                "could not write {name} under {}: {}",
                                chosen.dir.display(),
                                e.source
                            ),
                        };
                    }
                }
            }
            if let Err(message) = chosen.enable(&env.host, &stem, env.run) {
                let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
                return Fix {
                    fixed: false,
                    message: format!(
                        "wrote {} under {}, but enabling failed: {}",
                        names.join(", "),
                        chosen.dir.display(),
                        message.lines().next().unwrap_or_default()
                    ),
                };
            }
            Fix {
                fixed: true,
                message: format!(
                    "enabled {} timer {stem} (every {} s); remove the files under {} to undo",
                    chosen.kind.name(),
                    found.interval_sec,
                    chosen.dir.display()
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_scratch::{scratch, Scratch};
    use serde_json::json;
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

    const BIN: &str = "/opt/fgos/bin/fgos";

    struct World {
        home: Scratch,
        calls: RefCell<Vec<String>>,
        fail_enable: bool,
    }

    impl World {
        fn new() -> Self {
            Self {
                home: scratch("home"),
                calls: RefCell::new(Vec::new()),
                fail_enable: false,
            }
        }
        fn units(&self) -> PathBuf {
            self.home.join("cfg").join("systemd").join("user")
        }
        fn with<T>(&self, host_bin: Option<PathBuf>, body: impl FnOnce(&TimerEnv) -> T) -> T {
            let run = |program: &str, args: &[String]| -> Result<(), String> {
                let line = format!("{program} {}", args.join(" "));
                self.calls.borrow_mut().push(line.clone());
                if self.fail_enable && args.iter().any(|a| a == "enable") {
                    return Err("Failed to connect to bus\nmore".to_string());
                }
                Ok(())
            };
            let host_bin_fn = move |_: &Path| host_bin.clone();
            let env = TimerEnv {
                host: host("linux", &self.home),
                config: &|_| Ok(None),
                host_bin: &host_bin_fn,
                run: &run,
            };
            body(&env)
        }
        fn calls(&self) -> Vec<String> {
            self.calls.borrow().clone()
        }
    }

    fn on(schedule: Schedule) -> Option<Found> {
        Some(match schedule {
            Schedule::MailboxSync => Found {
                interval_sec: 300,
                remote: Some("origin".into()),
            },
            Schedule::AccountProbe | Schedule::WatcherTick => Found {
                interval_sec: 300,
                remote: None,
            },
        })
    }

    fn with_bin<T>(w: &World, body: impl FnOnce(&TimerEnv) -> T) -> T {
        w.with(Some(PathBuf::from(BIN)), body)
    }

    fn schedule_by_name(name: &str) -> Schedule {
        Schedule::ALL
            .into_iter()
            .find(|s| s.name() == name)
            .unwrap()
    }

    #[test]
    fn units_and_plists_have_the_bytes_node_wrote_on_both_platforms() {
        let vectors: Vec<Value> =
            serde_json::from_str(include_str!("../tests/goldens/managed-timer-units.json"))
                .unwrap();
        assert_eq!(vectors.len(), 4);
        for v in vectors {
            let schedule = schedule_by_name(v["schedule"].as_str().unwrap());
            let root = PathBuf::from(v["projectRoot"].as_str().unwrap());
            let found = Found {
                interval_sec: v["intervalSec"].as_u64().unwrap(),
                remote: v["remote"].as_str().map(str::to_string),
            };
            let stem = unit_stem(&root, schedule);
            assert_eq!(stem, v["stem"].as_str().unwrap());
            let words = schedule.command(&found, &root);
            let vars =
                schedule.service_vars(&host("linux", Path::new(v["home"].as_str().unwrap())));
            let spec = UnitSpec {
                stem: &stem,
                bin: v["bin"].as_str().unwrap(),
                words: &words,
                vars: &vars,
                interval_sec: found.interval_sec,
                schedule,
            };
            for (render, key) in [
                (render_systemd(&spec).unwrap(), "systemd"),
                (render_launchd(&spec).unwrap(), "launchd"),
            ] {
                let want = v[key].as_object().unwrap();
                assert_eq!(render.len(), want.len(), "{key} file count");
                for (name, text) in render {
                    assert_eq!(Some(text.as_str()), want[&name].as_str(), "{key} {name}");
                }
            }
        }
    }

    #[test]
    fn the_doctor_row_lists_every_schedules_gone_project_units_and_its_fix_removes_them_while_a_live_project_keeps_its_unit(
    ) {
        let w = World::new();
        let live = scratch("live-project");
        let gone = PathBuf::from("/fgos-test-no-such-project/we \"ird");
        // The sweep also judges the binary, so this one has to exist.
        let bin = w.home.join("fgos");
        std::fs::write(&bin, "").unwrap();
        w.with(Some(bin), |env| {
            for (root, schedule) in [
                (&*live, Schedule::WatcherTick),
                (&gone, Schedule::WatcherTick),
                (&gone, Schedule::MailboxSync),
            ] {
                assert!(fix_with(schedule, root, on(schedule), env).fixed);
            }
            let mut stranded: Vec<_> = stranded_units(env)
                .into_iter()
                .map(|u| (u.schedule, u.stem, u.missing))
                .collect();
            stranded.sort_by_key(|u| u.0.id());
            let missing = format!("project {}", gone.display());
            assert_eq!(
                stranded,
                vec![
                    (
                        Schedule::MailboxSync,
                        unit_stem(&gone, Schedule::MailboxSync),
                        missing.clone()
                    ),
                    (
                        Schedule::WatcherTick,
                        unit_stem(&gone, Schedule::WatcherTick),
                        missing
                    ),
                ]
            );
            let swept = remove_stranded_units(env);
            assert_eq!(swept.removed.len(), 2);
            assert!(swept.failed.is_empty(), "{:?}", swept.failed);
            assert!(stranded_units(env).is_empty());
            let stem = unit_stem(&live, Schedule::WatcherTick);
            assert!(w.units().join(format!("{stem}.service")).exists());
        });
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

    #[test]
    fn the_watcher_unit_does_not_change_with_whoever_reads_or_rewrites_it() {
        for platform in ["linux", "darwin"] {
            watcher_unit_is_caller_independent(platform);
        }
    }

    fn watcher_unit_is_caller_independent(platform: &str) {
        let w = World::new();
        let root = PathBuf::from("/p");
        let run = |_: &str, _: &[String]| -> Result<(), String> { Ok(()) };
        let bin = move |_: &Path| Some(PathBuf::from(BIN));
        let caller = |tool_dirs: &[&str], herdr: &[(&str, &str)]| {
            let mut h = host(platform, &w.home);
            h.tool_dirs = tool_dirs.iter().map(|d| d.to_string()).collect();
            h.herdr_env = herdr
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            h
        };
        let env = |host: Host| TimerEnv {
            host,
            config: &|_| Ok(None),
            host_bin: &bin,
            run: &run,
        };
        let installer = env(caller(
            &["/nvm/bin"],
            &[
                ("HERDR_SOCKET_PATH", "/run/h.sock"),
                ("HERDR_SESSION", "s1"),
            ],
        ));
        let bare = env(caller(&[], &[]));
        let other = env(caller(&["/else/bin"], &[("HERDR_SESSION", "s2")]));
        let schedule = Schedule::WatcherTick;
        let stem = unit_stem(&root, schedule);
        let (dir, service) = if platform == "linux" {
            (w.units(), format!("{stem}.service"))
        } else {
            (
                w.home.join("Library").join("LaunchAgents"),
                format!("dev.fgos.{stem}.plist"),
            )
        };
        let unit = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();

        assert!(fix_with(schedule, &root, on(schedule), &installer).fixed);
        let installed = unit(&service);
        assert!(installed.contains("/nvm/bin") && installed.contains("HERDR_SOCKET_PATH"));
        for caller_env in [&installer, &bare, &other] {
            let check = check_with(schedule, &root, on(schedule), caller_env).unwrap();
            assert!(check.passed, "{}", check.message);
        }
        assert!(fix_with(schedule, &root, on(schedule), &bare).fixed);
        assert_eq!(unit(&service), installed);
        assert!(fix_with(schedule, &root, on(schedule), &other).fixed);
        assert_eq!(unit(&service), installed);
    }

    #[cfg(unix)]
    #[test]
    fn a_watcher_unit_whose_path_misses_a_wake_tool_reads_drifted_and_the_fix_rerenders_it_once() {
        let w = World::new();
        let root = PathBuf::from("/p");
        let schedule = Schedule::WatcherTick;
        let tools = scratch("drift-tools");
        let node_dir = tools.join("nvm/bin");
        let cargo_dir = tools.join("cargo/bin");
        for (dir, tool) in [(&node_dir, "node"), (&cargo_dir, "cargo")] {
            std::fs::create_dir_all(dir).unwrap();
            let file = dir.join(tool);
            std::fs::write(&file, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&file, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
        }
        let run = |_: &str, _: &[String]| -> Result<(), String> { Ok(()) };
        let bin = move |_: &Path| Some(PathBuf::from(BIN));
        let env = |dirs: &[&Path]| {
            let mut h = host("linux", &w.home);
            h.tool_dirs = dirs
                .iter()
                .map(|d| d.to_string_lossy().into_owned())
                .collect();
            TimerEnv {
                host: h,
                config: &|_| Ok(None),
                host_bin: &bin,
                run: &run,
            }
        };
        let before = env(&[&node_dir]);
        let after = env(&[&node_dir, &cargo_dir]);
        let unit = || {
            std::fs::read_to_string(
                w.units()
                    .join(format!("{}.service", unit_stem(&root, schedule))),
            )
            .unwrap()
        };

        assert!(fix_with(schedule, &root, on(schedule), &before).fixed);
        assert!(!unit().contains("cargo/bin"));
        assert!(
            check_with(schedule, &root, on(schedule), &before)
                .unwrap()
                .passed
        );

        let drifted = check_with(schedule, &root, on(schedule), &after).unwrap();
        assert!(
            !drifted.passed && drifted.message.contains("stale"),
            "{}",
            drifted.message
        );
        assert!(fix_with(schedule, &root, on(schedule), &after).fixed);
        let rendered = unit();
        assert!(rendered.contains("cargo/bin"));
        assert!(
            check_with(schedule, &root, on(schedule), &after)
                .unwrap()
                .passed
        );
        assert!(fix_with(schedule, &root, on(schedule), &after).fixed);
        assert_eq!(unit(), rendered, "the fix is idempotent");
    }

    #[cfg(unix)]
    #[test]
    fn the_watcher_unit_carries_the_install_time_tool_dirs_and_herdr_variables_when_present() {
        let schedule = Schedule::WatcherTick;
        let found = Found {
            interval_sec: 45,
            remote: None,
        };
        let root = PathBuf::from("/p");
        let words = schedule.command(&found, &root);
        let stem = unit_stem(&root, schedule);
        let bin = scratch("tools");
        let nvm = bin.join("nvm/bin");
        std::fs::create_dir_all(&nvm).unwrap();
        let node = nvm.join("node");
        std::fs::write(&node, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&node, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        let cargo_bin = bin.join("cargo/bin");
        std::fs::create_dir_all(&cargo_bin).unwrap();
        let cargo = cargo_bin.join("cargo");
        std::fs::write(&cargo, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        let path_var = format!(
            "{}:{}:/usr/bin:relative",
            nvm.display(),
            cargo_bin.display()
        );
        let dirs = resolve_tool_dirs(&path_var, &WAKE_TOOLS);
        assert_eq!(
            dirs,
            vec![
                nvm.to_string_lossy().into_owned(),
                cargo_bin.to_string_lossy().into_owned()
            ],
            "the node dir and the cargo dir are both carried"
        );
        assert_eq!(
            resolve_tool_dirs(&format!("{}:/usr/bin", nvm.display()), &WAKE_TOOLS),
            vec![nvm.to_string_lossy().into_owned()],
            "no cargo on the installing PATH leaves the PATH without one"
        );

        for (platform, with) in [
            ("linux", true),
            ("darwin", true),
            ("linux", false),
            ("darwin", false),
        ] {
            let mut h = host(platform, Path::new("/home/u"));
            if with {
                h.tool_dirs = dirs.clone();
                h.herdr_env = vec![("HERDR_SOCKET_PATH".to_string(), "/run/h.sock".to_string())];
            }
            let vars = schedule.service_vars(&h);
            let path = &vars.iter().find(|(k, _)| k == "PATH").unwrap().1;
            assert_eq!(path.contains(&dirs[0]), with, "{platform}");
            assert_eq!(path.contains(&dirs[1]), with, "{platform}");
            assert!(path.starts_with(&h.probe_path()));
            let spec = UnitSpec {
                stem: &stem,
                bin: BIN,
                words: &words,
                vars: &vars,
                interval_sec: 45,
                schedule,
            };
            let files = if platform == "linux" {
                render_systemd(&spec).unwrap()
            } else {
                render_launchd(&spec).unwrap()
            };
            let text: String = files.iter().map(|(_, c)| c.as_str()).collect();
            assert_eq!(text.contains(&dirs[0]), with, "{platform}");
            assert_eq!(text.contains("HERDR_SOCKET_PATH"), with, "{platform}");
            assert_eq!(text.contains("/run/h.sock"), with, "{platform}");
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
    fn a_unit_is_never_written_with_percent_dollar_or_a_control_character() {
        let words = |root: &str, remote: &str| {
            Schedule::MailboxSync.command(
                &Found {
                    interval_sec: 60,
                    remote: Some(remote.into()),
                },
                Path::new(root),
            )
        };
        let spec = |bin: &'static str,
                    words: &'static [Word],
                    vars: &'static [(String, String)]| UnitSpec {
            stem: "s",
            bin,
            words,
            vars,
            interval_sec: 60,
            schedule: Schedule::MailboxSync,
        };
        let ok: &'static [Word] = Box::leak(words("/p", "origin").into_boxed_slice());
        assert!(render_systemd(&spec("/b/fgos", ok, &[])).is_ok());
        for bad in [
            "/x%h",
            "/x$HOME",
            "/x${PATH}",
            "/x\nExecStartPost=/bin/sh",
            "/x\u{7}",
            "/x\u{7f}",
        ] {
            let leaked = |w: Vec<Word>| -> &'static [Word] { Box::leak(w.into_boxed_slice()) };
            let cases = [
                (
                    "bin",
                    spec(Box::leak(bad.to_string().into_boxed_str()), ok, &[]),
                ),
                (
                    "projectRoot",
                    spec("/b/fgos", leaked(words(bad, "origin")), &[]),
                ),
                ("remote", spec("/b/fgos", leaked(words("/p", bad)), &[])),
            ];
            for (field, unit) in cases {
                for result in [render_systemd(&unit), render_launchd(&unit)] {
                    let err = result.unwrap_err();
                    assert!(
                        err.contains(&format!("refuses {field}")),
                        "{field} {bad:?}: {err}"
                    );
                }
            }
        }
        let vars: &'static [(String, String)] =
            Box::leak(vec![("PATH".to_string(), "/a%h".to_string())].into_boxed_slice());
        assert!(render_systemd(&spec("/b/fgos", ok, vars))
            .unwrap_err()
            .contains("refuses PATH"));
    }

    #[test]
    fn the_watcher_unit_runs_the_tick_with_the_head_start_environment_and_keeps_a_started_head_alive(
    ) {
        let schedule = Schedule::WatcherTick;
        let config = json!({"watcher": {"enabled": true, "activeIntervalSec": 45}});
        let found = schedule.schedule_of(Some(&config)).unwrap();
        assert_eq!(found.interval_sec, 45);
        for off in [
            json!({"watcher": {"enabled": false, "activeIntervalSec": 45}}),
            json!({"watcher": {"enabled": true, "activeIntervalSec": 0}}),
            json!({"watcher": {"activeIntervalSec": 45}}),
        ] {
            assert_eq!(schedule.schedule_of(Some(&off)), None, "{off}");
        }
        let root = PathBuf::from("/p");
        let words = schedule.command(&found, &root);
        let stem = unit_stem(&root, schedule);
        assert!(stem.starts_with("fgos-watcher-"));
        for (platform, home) in [("linux", "/home/u"), ("darwin", "/Users/u")] {
            let h = host(platform, Path::new(home));
            let vars = schedule.service_vars(&h);
            let names: Vec<&str> = vars.iter().map(|(k, _)| k.as_str()).collect();
            let want: &[&str] = if platform == "linux" {
                &["PATH", "HOME", "XDG_RUNTIME_DIR"]
            } else {
                &["PATH", "HOME"]
            };
            assert_eq!(names, want, "{platform}");
            assert_eq!(vars[0].1, h.probe_path());
            assert_eq!(vars[0].1, h.wake_path());
            assert_eq!(vars[1].1, home);
            let spec = UnitSpec {
                stem: &stem,
                bin: BIN,
                words: &words,
                vars: &vars,
                interval_sec: found.interval_sec,
                schedule,
            };
            let files = if platform == "linux" {
                render_systemd(&spec).unwrap()
            } else {
                render_launchd(&spec).unwrap()
            };
            let text = files
                .iter()
                .map(|(_, t)| t.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains("fgos-managed: watcher-timer"), "{text}");
            if platform == "linux" {
                assert!(
                    text.contains(&format!("ExecStart=\"{BIN}\" watcher tick --dir \"/p\"")),
                    "{text}"
                );
                assert!(text.contains("KillMode=process"), "{text}");
                assert!(
                    text.contains("Environment=\"XDG_RUNTIME_DIR=/run/user/501\""),
                    "{text}"
                );
                assert!(text.contains("OnUnitActiveSec=45"), "{text}");
                assert!(text.contains("AccuracySec=1s"), "{text}");
            } else {
                assert!(text.contains("<string>watcher</string>"), "{text}");
                assert!(text.contains("<string>tick</string>"), "{text}");
                assert!(
                    text.contains("<key>AbandonProcessGroup</key><true/>"),
                    "{text}"
                );
                assert!(!text.contains("KillMode"), "{text}");
                assert!(text.contains("<integer>45</integer>"), "{text}");
            }
        }
        // The other two schedules keep the default scheduler behaviour.
        for other in [Schedule::MailboxSync, Schedule::AccountProbe] {
            assert!(!other.leaves_started_processes_running());
        }
    }

    #[test]
    fn config_turns_a_schedule_on_only_with_a_positive_integer_interval() {
        let mail = |enabled: Value, interval: Value, remote: Value| json!({"mailbox": {"crossMachine": {"enabled": enabled}}, "eventStore": {"sync": {"intervalSec": interval}, "remote": remote}});
        let schedule = Schedule::MailboxSync;
        assert_eq!(
            schedule.schedule_of(Some(&mail(json!(true), json!(120), json!("origin")))),
            Some(Found {
                interval_sec: 120,
                remote: Some("origin".into())
            })
        );
        for off in [
            mail(json!(false), json!(120), json!("origin")),
            mail(json!(true), json!(0), json!("origin")),
            mail(json!(true), json!(1.5), json!("origin")),
            mail(json!(true), json!(120), json!("")),
            mail(json!(true), json!(120), json!(null)),
            json!({}),
        ] {
            assert_eq!(schedule.schedule_of(Some(&off)), None, "{off}");
        }
        assert_eq!(schedule.schedule_of(None), None);
        let probe = |n: Value| json!({"dispatch": {"probeAccount": {"intervalSec": n}}});
        assert_eq!(
            Schedule::AccountProbe.schedule_of(Some(&probe(json!(600)))),
            Some(Found {
                interval_sec: 600,
                remote: None
            })
        );
        assert_eq!(
            Schedule::AccountProbe.schedule_of(Some(&probe(json!(0)))),
            None
        );
        assert_eq!(Schedule::AccountProbe.schedule_of(Some(&json!({}))), None);
    }

    #[test]
    fn a_project_that_does_not_use_a_schedule_needs_no_timer_and_a_platform_without_a_scheduler_says_so(
    ) {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project_root = Path::new("/p");
            with_bin(&w, |env| {
                assert!(
                    check_with(schedule, project_root, None, env)
                        .unwrap()
                        .passed
                );
                assert!(!fix_with(schedule, project_root, None, env).fixed);
            });
            let none = World::new();
            let run = |_: &str, _: &[String]| Ok(());
            let bin = |_: &Path| Some(PathBuf::from(BIN));
            let env = TimerEnv {
                host: host("win32", &none.home),
                config: &|_| Ok(None),
                host_bin: &bin,
                run: &run,
            };
            let check = check_with(schedule, project_root, on(schedule), &env).unwrap();
            assert!(check.passed);
            assert!(
                check
                    .message
                    .starts_with("no supported scheduler on win32; "),
                "{}",
                check.message
            );
        }
    }

    #[test]
    fn doctor_fails_while_units_are_missing_the_fix_writes_and_enables_and_a_changed_interval_is_stale(
    ) {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project_root = Path::new("/p");
            let stem = unit_stem(project_root, schedule);
            with_bin(&w, |env| {
                let before = check_with(schedule, project_root, on(schedule), env).unwrap();
                assert!(!before.passed);
                assert!(before.message.contains("(missing)"), "{}", before.message);
                assert!(before.message.contains("fgos doctor --fix writes it under"));
                let fixed = fix_with(schedule, project_root, on(schedule), env);
                assert!(fixed.fixed, "{}", fixed.message);
                assert!(fixed
                    .message
                    .starts_with(&format!("enabled systemd timer {stem} (every 300 s)")));
                assert!(
                    check_with(schedule, project_root, on(schedule), env)
                        .unwrap()
                        .passed
                );
                let mut other = on(schedule).unwrap();
                other.interval_sec = 60;
                let changed = check_with(schedule, project_root, Some(other), env).unwrap();
                assert!(!changed.passed);
                assert!(changed.message.contains("(stale)"));
            });
            let calls = w.calls();
            assert!(
                calls
                    .iter()
                    .any(|c| c == &format!("systemctl --user enable --now {stem}.timer")),
                "{calls:?}"
            );
            assert!(calls.iter().any(|c| c == "systemctl --user daemon-reload"));
        }
    }

    #[test]
    fn a_timer_written_but_refused_by_the_os_is_reported_not_claimed_fixed() {
        let mut w = World::new();
        w.fail_enable = true;
        let fix = with_bin(&w, |env| {
            fix_with(
                Schedule::MailboxSync,
                Path::new("/p"),
                on(Schedule::MailboxSync),
                env,
            )
        });
        assert!(!fix.fixed);
        assert!(
            fix.message
                .contains("enabling failed: Failed to connect to bus"),
            "{}",
            fix.message
        );
        assert!(!fix.message.contains("more"));
    }

    #[test]
    fn a_project_on_a_private_state_root_installs_no_timer_because_a_scheduled_unit_cannot_reach_it(
    ) {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project_root = Path::new("/p");
            let run = |_: &str, _: &[String]| -> Result<(), String> {
                panic!("a skipped timer must not call the scheduler")
            };
            let bin = |_: &Path| Some(PathBuf::from(BIN));
            let mut private = host("linux", &w.home);
            private.state_root = w.home.join("private-state");
            let env = TimerEnv {
                host: private,
                config: &|_| Ok(None),
                host_bin: &bin,
                run: &run,
            };
            let fix = fix_with(schedule, project_root, on(schedule), &env);
            assert!(!fix.fixed);
            assert!(
                fix.message
                    .starts_with("skipped: this project's state root "),
                "{}",
                fix.message
            );
            let check = check_with(schedule, project_root, on(schedule), &env).unwrap();
            assert!(check.passed, "{}", check.message);
            assert!(
                check.message.contains("is not the default"),
                "{}",
                check.message
            );
            assert!(!w.units().exists(), "no unit folder is created");
        }
    }

    #[test]
    fn a_project_in_a_scratch_folder_installs_no_timer_but_one_under_home_does() {
        for schedule in Schedule::ALL {
            let w = World::new();
            let scratch_project = Path::new("/var/tmp/r/cli-bench-2");
            let home_project = w.home.join("work").join("proj");
            w.with(Some(PathBuf::from(BIN)), |env| {
                let mut host = env.host.clone();
                host.scratch_roots = vec![PathBuf::from("/tmp"), PathBuf::from("/var/tmp")];
                let env = &TimerEnv {
                    host,
                    config: env.config,
                    host_bin: env.host_bin,
                    run: env.run,
                };
                let skipped = fix_with(schedule, scratch_project, on(schedule), env);
                assert!(!skipped.fixed);
                assert!(
                    skipped.message.starts_with(
                        "skipped: this project /var/tmp/r/cli-bench-2 is in a scratch folder"
                    ),
                    "{}",
                    skipped.message
                );
                assert!(!w.units().exists(), "no unit folder is created");
                let installed = fix_with(schedule, &home_project, on(schedule), env);
                assert!(installed.fixed, "{}", installed.message);
            });
        }
    }

    #[test]
    fn a_fix_removes_marked_units_whose_project_or_binary_is_gone_and_keeps_live_and_unmarked_ones()
    {
        let schedule = Schedule::MailboxSync;
        let w = World::new();
        let live_bin = w.home.join("live-fgos");
        let live_dir = w.home.join("live-project");
        std::fs::write(&live_bin, "").unwrap();
        std::fs::create_dir_all(&live_dir).unwrap();
        std::fs::create_dir_all(w.units()).unwrap();
        let unit = |marker: &str, bin: &Path, dir: &Path| {
            format!(
                "# {marker}\n[Service]\nExecStart={} hook mailbox-sync --dir {} --remote \"origin\"\n",
                quote(&bin.to_string_lossy()),
                quote(&dir.to_string_lossy())
            )
        };
        let marker = schedule.marker();
        let gone = w.home.join("gone");
        let write = |stem: &str, text: String| {
            std::fs::write(w.units().join(format!("{stem}.service")), text).unwrap();
            std::fs::write(
                w.units().join(format!("{stem}.timer")),
                format!("# {marker}\n[Timer]\n"),
            )
            .unwrap();
        };
        write("fgos-mailbox-sync-aaaa0001", unit(marker, &live_bin, &gone)); // project gone
        write("fgos-mailbox-sync-aaaa0002", unit(marker, &gone, &live_dir)); // binary gone
        write(
            "fgos-mailbox-sync-aaaa0003",
            unit(marker, &live_bin, &live_dir),
        ); // live
        write(
            "fgos-mailbox-sync-aaaa0004",
            unit("unrelated", &gone, &gone),
        ); // not ours
        let fix = with_bin(&w, |env| {
            fix_with(schedule, Path::new("/p"), on(schedule), env)
        });
        assert!(fix.fixed, "{}", fix.message);
        assert!(
            fix.message.contains("removed 2 stale mailbox sync unit(s)")
                && fix
                    .message
                    .contains("fgos-mailbox-sync-aaaa0001, fgos-mailbox-sync-aaaa0002")
                && !fix.message.contains("could not remove"),
            "the message names only the units really removed: {}",
            fix.message
        );
        let has = |stem: &str, ext: &str| w.units().join(format!("{stem}.{ext}")).exists();
        for stem in ["fgos-mailbox-sync-aaaa0001", "fgos-mailbox-sync-aaaa0002"] {
            assert!(!has(stem, "service") && !has(stem, "timer"), "{stem}");
        }
        for stem in ["fgos-mailbox-sync-aaaa0003", "fgos-mailbox-sync-aaaa0004"] {
            assert!(has(stem, "service") && has(stem, "timer"), "{stem}");
        }
        let calls = w.calls();
        assert!(
            calls
                .iter()
                .any(|c| c == "systemctl --user disable --now fgos-mailbox-sync-aaaa0001.timer"),
            "{calls:?}"
        );
        assert!(
            !calls
                .iter()
                .any(|c| c.contains("aaaa0003") || c.contains("aaaa0004")),
            "{calls:?}"
        );
    }

    #[test]
    fn an_installed_unit_names_its_binary_and_project_in_both_scheduler_formats() {
        let spec_words = [
            Word::Plain("watcher"),
            Word::Plain("tick"),
            Word::Plain("--dir"),
            Word::Named {
                name: "projectRoot",
                value: "/my \"p\"/x&y".into(),
            },
        ];
        let spec = |schedule| UnitSpec {
            stem: "fgos-watcher-1",
            bin: "/b in/fgos",
            words: &spec_words,
            vars: &[],
            interval_sec: 5,
            schedule,
        };
        let systemd = render_systemd(&spec(Schedule::WatcherTick)).unwrap();
        assert_eq!(
            unit_targets(&systemd[0].1, Kind::Systemd),
            (
                Some("/b in/fgos".to_string()),
                Some("/my \"p\"/x&y".to_string())
            )
        );
        let launchd = render_launchd(&spec(Schedule::WatcherTick)).unwrap();
        assert_eq!(
            unit_targets(&launchd[0].1, Kind::Launchd),
            (
                Some("/b in/fgos".to_string()),
                Some("/my \"p\"/x&y".to_string())
            )
        );
    }

    #[test]
    fn a_timer_that_is_disabled_by_the_scheduler_reads_as_disabled() {
        let w = World::new();
        let schedule = Schedule::AccountProbe;
        let project_root = Path::new("/p");
        with_bin(&w, |env| {
            assert!(fix_with(schedule, project_root, on(schedule), env).fixed);
        });
        let run = |_: &str, _: &[String]| Err("inactive".to_string());
        let bin = |_: &Path| Some(PathBuf::from(BIN));
        let env = TimerEnv {
            host: host("linux", &w.home),
            config: &|_| Ok(None),
            host_bin: &bin,
            run: &run,
        };
        let check = check_with(schedule, project_root, on(schedule), &env).unwrap();
        assert!(!check.passed);
        assert!(check.message.contains("(disabled)"));
    }

    #[test]
    fn the_timer_names_the_activated_release_and_never_the_project_shim() {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project = scratch("project");
            let shim = project
                .join(".fgos")
                .join("installation")
                .join("bin")
                .join("fgos");
            std::fs::create_dir_all(shim.parent().unwrap()).unwrap();
            std::fs::write(&shim, "#!/bin/sh\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            let release = PathBuf::from("/store/releases/abc123/bin/fgos");
            let fix = w.with(Some(release.clone()), |env| {
                fix_with(schedule, &project, on(schedule), env)
            });
            assert!(fix.fixed, "{}", fix.message);
            let service = std::fs::read_dir(w.units())
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().is_some_and(|e| e == "service"))
                .unwrap();
            let text = std::fs::read_to_string(service).unwrap();
            assert!(text.contains(release.to_str().unwrap()));
            assert!(!text.contains(shim.to_str().unwrap()));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_project_shim_without_an_activated_release_writes_no_timer() {
        let w = World::new();
        let project = scratch("shimonly");
        let shim = project
            .join(".fgos")
            .join("installation")
            .join("bin")
            .join("fgos");
        std::fs::create_dir_all(shim.parent().unwrap()).unwrap();
        std::fs::write(&shim, "#!/bin/sh\n").unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let fix = w.with(None, |env| {
            fix_with(
                Schedule::MailboxSync,
                &project,
                on(Schedule::MailboxSync),
                env,
            )
        });
        assert!(!fix.fixed, "{}", fix.message);
        assert!(!w.units().exists());
    }

    #[test]
    fn without_an_activated_host_no_timer_is_written() {
        let w = World::new();
        let project = scratch("noproj");
        std::fs::create_dir_all(project.join("bin")).unwrap();
        std::fs::write(project.join("bin").join("fgos.mjs"), "").unwrap();
        let check = w.with(None, |env| {
            check_with(
                Schedule::MailboxSync,
                &project,
                on(Schedule::MailboxSync),
                env,
            )
            .unwrap()
        });
        assert!(check.passed);
        assert!(check
            .message
            .contains("no activated fgos host resolves here"));
        assert!(!w.units().exists());
    }

    #[test]
    fn turning_a_schedule_off_names_the_leftover_and_the_fix_removes_only_marked_units() {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project_root = Path::new("/p");
            let stem = unit_stem(project_root, schedule);
            let units = w.units();
            with_bin(&w, |env| {
                assert!(fix_with(schedule, project_root, on(schedule), env).fixed)
            });
            let foreign = units.join("someone-elses.timer");
            std::fs::write(&foreign, "[Timer]\n").unwrap();
            with_bin(&w, |env| {
                let found = check_with(schedule, project_root, None, env).unwrap();
                assert!(!found.passed);
                assert!(
                    found.message.contains("still installed"),
                    "{}",
                    found.message
                );
                let removed = fix_with(schedule, project_root, None, env);
                assert!(removed.fixed, "{}", removed.message);
                assert!(
                    check_with(schedule, project_root, None, env)
                        .unwrap()
                        .passed
                );
            });
            assert!(w
                .calls()
                .iter()
                .any(|c| c == &format!("systemctl --user disable --now {stem}.timer")));
            let left: Vec<_> = std::fs::read_dir(&units)
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            assert_eq!(left, vec![std::ffi::OsString::from("someone-elses.timer")]);
        }
    }

    #[test]
    fn a_unit_without_the_marker_is_never_removed_even_under_this_projects_name() {
        for schedule in Schedule::ALL {
            let w = World::new();
            let project_root = Path::new("/p");
            std::fs::create_dir_all(w.units()).unwrap();
            let unmarked = w
                .units()
                .join(format!("{}.timer", unit_stem(project_root, schedule)));
            std::fs::write(&unmarked, "[Timer]\nOnBootSec=1\n").unwrap();
            let fix = with_bin(&w, |env| fix_with(schedule, project_root, None, env));
            assert!(!fix.fixed);
            assert!(unmarked.exists());
        }
    }

    #[test]
    fn one_schedule_never_removes_the_units_of_the_other_for_the_same_project() {
        let w = World::new();
        let project_root = Path::new("/p");
        with_bin(&w, |env| {
            assert!(
                fix_with(
                    Schedule::MailboxSync,
                    project_root,
                    on(Schedule::MailboxSync),
                    env
                )
                .fixed
            );
            assert!(!fix_with(Schedule::AccountProbe, project_root, None, env).fixed);
        });
        assert_eq!(std::fs::read_dir(w.units()).unwrap().count(), 2);
    }

    #[test]
    fn an_unsafe_project_path_leaves_the_timer_unwritten_and_doctor_says_why_as_a_warning() {
        let w = World::new();
        let dir = w.home.join("proj%x");
        let schedule = Schedule::MailboxSync;
        with_bin(&w, |env| {
            let check = check_with(schedule, &dir, on(schedule), env).unwrap();
            assert!(check.passed);
            assert!(
                check
                    .message
                    .starts_with("warning: no mailbox sync timer: "),
                "{}",
                check.message
            );
            assert!(check.message.contains("projectRoot"));
            let fix = fix_with(schedule, &dir, on(schedule), env);
            assert!(!fix.fixed);
        });
        assert!(!w.units().exists(), "nothing was written");
    }

    #[test]
    fn the_launchd_enable_boots_out_then_bootstraps_the_plist_in_the_user_domain() {
        let w = World::new();
        let calls = RefCell::new(Vec::new());
        let run = |program: &str, args: &[String]| -> Result<(), String> {
            calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            Ok(())
        };
        let bin = |_: &Path| Some(PathBuf::from(BIN));
        let env = TimerEnv {
            host: host("darwin", &w.home),
            config: &|_| Ok(None),
            host_bin: &bin,
            run: &run,
        };
        let project_root = Path::new("/p");
        let stem = unit_stem(project_root, Schedule::AccountProbe);
        let fix = fix_with(
            Schedule::AccountProbe,
            project_root,
            on(Schedule::AccountProbe),
            &env,
        );
        assert!(fix.fixed, "{}", fix.message);
        let plist = w
            .home
            .join("Library")
            .join("LaunchAgents")
            .join(format!("dev.fgos.{stem}.plist"));
        assert!(plist.exists());
        let calls = calls.borrow();
        assert_eq!(
            calls[0],
            format!("launchctl bootout gui/501/dev.fgos.{stem}")
        );
        assert_eq!(
            calls[1],
            format!("launchctl bootstrap gui/501 {}", plist.display())
        );
    }

    // The config door refuses Windows by name; a timer then reads as off.
    #[cfg(not(unix))]
    #[test]
    fn on_a_platform_the_config_door_refuses_a_project_config_reads_as_no_schedule() {
        let project = scratch("config-refused");
        let fgos = project.join(".fgos");
        std::fs::create_dir_all(&fgos).unwrap();
        std::fs::write(
            fgos.join("config.yaml"),
            "dispatch:\n  probeAccount:\n    intervalSec: 300\n",
        )
        .unwrap();
        let value = read_project_config(&project).unwrap();
        assert_eq!(Schedule::AccountProbe.schedule_of(value.as_ref()), None);
    }

    #[cfg(unix)]
    #[test]
    fn the_real_config_read_turns_a_probe_interval_on_and_reads_an_unusable_file_as_off() {
        let project = scratch("config");
        let fgos = project.join(".fgos");
        std::fs::create_dir_all(&fgos).unwrap();
        std::fs::write(
            fgos.join("config.yaml"),
            "dispatch:\n  probeAccount:\n    intervalSec: 300\n",
        )
        .unwrap();
        let value = read_project_config(&project).unwrap();
        assert_eq!(
            Schedule::AccountProbe.schedule_of(value.as_ref()),
            Some(Found {
                interval_sec: 300,
                remote: None
            })
        );
        std::fs::write(fgos.join("config.yaml"), "dispatch: [unclosed\n").unwrap();
        assert_eq!(read_project_config(&project), Ok(None));
    }

    #[test]
    fn the_real_scheduler_call_starts_only_the_two_front_ends() {
        let err = run_scheduler_call("sh", &["-c".to_string(), "true".to_string()]).unwrap_err();
        assert_eq!(err, "a managed timer does not start sh");
    }
}
