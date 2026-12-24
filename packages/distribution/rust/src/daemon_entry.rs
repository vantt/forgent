//! What the OS and the machine daemon are told: the one entry that keeps `fgosd` alive (a systemd user service,
//! a launchd agent or a Task Scheduler task, marker `fgos-managed: fgosd`) and one project entry per project in
//! the daemon's own files ([`fgos_fgosd::files`]).
//!
//! The platform is data ([`Host::platform`]), so all three entries render and test on any host. Every OS call
//! goes through the one bounded runner of [`crate::timer`]. Nothing here touches the OS or a file when the
//! environment is not the account's own ([`EntryEnv::skip_reason`]): a run with a temporary `HOME` must never
//! reach the account's real daemon.

use crate::timer::{self, Host, Schedule};
use fgos_fgosd::files::{Machine, Problem, ProjectEntry};
use fgos_process::spawn::resolve_program_in;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The marker every entry carries; an entry without it is never changed or removed.
pub const MARKER: &str = "fgos-managed: fgosd";
const UNIT: &str = "fgosd.service";
const LABEL: &str = "dev.fgos.fgosd";
const PLIST: &str = "dev.fgos.fgosd.plist";
const TASK: &str = "fgOS\\fgosd";

/// One service manager call: a program and its arguments; the answer is what it printed.
pub type Call<'a> = &'a dyn Fn(&str, &[String]) -> Result<String, String>;

/// What the Windows rules need from the installing environment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowsFacts {
    pub path: String,
    pub pathext: String,
    pub system_root: String,
    /// `DOMAIN\name` of the installing account.
    pub user: Option<String>,
}

/// The machine, the account and the service manager an entry call works on.
pub struct EntryEnv<'a> {
    pub host: Host,
    /// The home the account database names, whatever `HOME` says.
    pub account_home: Option<PathBuf>,
    pub windows: WindowsFacts,
    pub call: Call<'a>,
}

/// How an entry stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Nothing is looked at here, and why.
    Skipped(String),
    Missing,
    /// Present, but not what would be written now.
    Stale,
    /// Written, but the service manager does not have it on.
    Disabled,
    Current,
}

/// What a write or a removal did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// Nothing was done, and why.
    Skipped(String),
    Unchanged,
    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Manager {
    Systemd(PathBuf),
    Launchd(PathBuf),
    TaskScheduler,
}

impl EntryEnv<'static> {
    /// The real machine. `None` when no home directory is known.
    pub fn system() -> Option<EntryEnv<'static>> {
        let lookup = |key: &str| std::env::var(key).ok().filter(|v| !v.is_empty());
        let user = lookup("USERNAME").map(|name| match lookup("USERDOMAIN") {
            Some(domain) => format!("{domain}\\{name}"),
            None => name,
        });
        Some(EntryEnv {
            host: Host::system(lookup)?,
            account_home: fgos_process::facts::account_home(),
            windows: WindowsFacts {
                path: lookup("PATH").unwrap_or_default(),
                pathext: lookup("PATHEXT").unwrap_or_default(),
                system_root: lookup("SystemRoot").unwrap_or_else(|| "C:\\Windows".to_string()),
                user,
            },
            call: &timer::call_scheduler,
        })
    }
}

/// The name of `project`'s entry: the one its old timer's units carry, so the two are one project.
pub(crate) fn project_stem(project: &Path) -> String {
    timer::unit_stem(project, Schedule::SchedulerPulse)
}

/// `path` with the links of its existing part resolved.
fn real(path: &Path) -> PathBuf {
    if let Ok(found) = std::fs::canonicalize(path) {
        return found;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => real(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// The `fgosd.service` text.
pub fn render_systemd(program: &str) -> Result<String, String> {
    timer::refuse_unsafe_unit_values(&[("bin", program)])?;
    Ok([
        &format!("# {MARKER}"),
        "[Unit]",
        "Description=fgOS machine daemon (pulses the scheduler of every project)",
        // No start limit: the guard is started again however often it ends.
        "StartLimitIntervalSec=0",
        "",
        "[Service]",
        &format!("ExecStart={} guard", timer::quote(program)),
        // `always`: a plain `kill` counts as a clean exit under `on-failure`.
        "Restart=always",
        "RestartSec=3",
        // Stopping the service ends the guard alone, never what a pulse started.
        "KillMode=process",
        "OOMPolicy=continue",
        "TasksMax=infinity",
        "",
        "[Install]",
        "WantedBy=default.target",
        "",
    ]
    .join("\n"))
}

/// The `dev.fgos.fgosd.plist` text.
pub fn render_launchd(program: &str) -> Result<String, String> {
    timer::refuse_unsafe_unit_values(&[("bin", program)])?;
    Ok([
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
        &format!("<!-- {MARKER} -->"),
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">",
        "<plist version=\"1.0\">",
        "<dict>",
        &format!("  <key>Label</key><string>{LABEL}</string>"),
        "  <key>ProgramArguments</key>",
        "  <array>",
        &format!("    <string>{}</string>", timer::xml(program)),
        "    <string>guard</string>",
        "  </array>",
        "  <key>RunAtLoad</key><true/>",
        "  <key>KeepAlive</key><true/>",
        "  <key>AbandonProcessGroup</key><true/>",
        "  <key>ThrottleInterval</key><integer>1</integer>",
        "</dict>",
        "</plist>",
        "",
    ]
    .join("\n"))
}

/// The Task Scheduler definition for the account `user`: at log-on, repeated each minute and ignored while it
/// runs, no time limit, both battery stops off. A second trigger repeats from a date long past: the log-on
/// trigger's repetition begins only at a log-on, so a task written in a running session would otherwise never
/// start a dead guard again.
pub fn render_task(program: &str, user: &str) -> Result<String, String> {
    timer::refuse_unsafe_unit_values(&[("bin", program), ("account", user)])?;
    let (program, user) = (timer::xml(program), timer::xml(user));
    Ok([
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>",
        "<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">",
        &format!("  <RegistrationInfo><Description>{MARKER}</Description></RegistrationInfo>"),
        "  <Triggers>",
        "    <LogonTrigger>",
        "      <Repetition><Interval>PT1M</Interval><StopAtDurationEnd>false</StopAtDurationEnd></Repetition>",
        "      <Enabled>true</Enabled>",
        &format!("      <UserId>{user}</UserId>"),
        "    </LogonTrigger>",
        "    <TimeTrigger>",
        "      <Repetition><Interval>PT1M</Interval><StopAtDurationEnd>false</StopAtDurationEnd></Repetition>",
        "      <StartBoundary>2020-01-01T00:00:00</StartBoundary>",
        "      <Enabled>true</Enabled>",
        "    </TimeTrigger>",
        "  </Triggers>",
        "  <Principals>",
        &format!("    <Principal id=\"Author\"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal>"),
        "  </Principals>",
        "  <Settings>",
        "    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
        "    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
        "    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>",
        "    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>",
        "    <Enabled>true</Enabled>",
        "  </Settings>",
        "  <Actions Context=\"Author\">",
        &format!("    <Exec><Command>{program}</Command><Arguments>guard</Arguments></Exec>"),
        "  </Actions>",
        "</Task>",
        "",
    ]
    .join("\r\n"))
}

/// The text inside the first `<name>` element of `xml`, entities read back.
fn element(xml: &str, name: &str) -> Option<String> {
    let rest = &xml[xml.find(&format!("<{name}>"))? + name.len() + 2..];
    let inside = &rest[..rest.find(&format!("</{name}>"))?];
    Some(
        inside
            .trim()
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&"),
    )
}

/// How a task read back from the service manager compares with the one [`render_task`] writes. Windows leaves
/// defaults out of what it returns, so only the settings that matter are read, with their defaults.
fn task_state(read_back: &str, program: &str) -> State {
    let is = |name: &str, default: &str, want: &str| {
        element(read_back, name).as_deref().unwrap_or(default) == want
    };
    let same = is("Description", "", MARKER)
        && ["LogonTrigger", "TimeTrigger"].iter().all(|trigger| {
            element(read_back, trigger)
                .and_then(|inside| element(&inside, "Interval"))
                .is_some_and(|every| every == "PT1M")
        })
        && is("Command", "", program)
        && is("Arguments", "", "guard")
        && is("RunLevel", "LeastPrivilege", "LeastPrivilege")
        && is("MultipleInstancesPolicy", "IgnoreNew", "IgnoreNew")
        && is("ExecutionTimeLimit", "PT72H", "PT0S")
        && is("DisallowStartIfOnBatteries", "true", "false")
        && is("StopIfGoingOnBatteries", "true", "false");
    // The trigger has an `Enabled` of its own; the task's is the one under `Settings`.
    let settings = element(read_back, "Settings").unwrap_or_default();
    if !same {
        State::Stale
    } else if element(&settings, "Enabled").as_deref() == Some("false") {
        State::Disabled
    } else {
        State::Current
    }
}

fn owned(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|have| have.contains(MARKER))
}

fn foreign(what: &str) -> String {
    format!("{what} exists without \"{MARKER}\" and is left alone")
}

fn delete(file: &Path) -> Result<(), String> {
    std::fs::remove_file(file).map_err(|e| format!("could not remove {}: {e}", file.display()))
}

fn write_unit(dir: &Path, name: &str, text: &str) -> Result<(), String> {
    let file = dir.join(name);
    if file.exists() && !owned(&file) {
        return Err(foreign(&file.display().to_string()));
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    match fgos_durable_file::replace_durably_with_mode(dir, name, text.as_bytes(), 0o644) {
        // Installed but not made durable still leaves the entry in place.
        Err(e) if e.installed.is_none() => Err(format!(
            "could not write {name} under {}: {}",
            dir.display(),
            e.source
        )),
        _ => Ok(()),
    }
}

/// The state of a unit file against the text it should hold; `None` when it holds it.
fn file_state(file: &Path, text: &str) -> Option<State> {
    match std::fs::read_to_string(file) {
        Err(_) => Some(State::Missing),
        Ok(have) if have != text => Some(State::Stale),
        Ok(_) => None,
    }
}

impl EntryEnv<'_> {
    fn manager(&self) -> Option<Manager> {
        if self.host.platform == "win32" {
            return Some(Manager::TaskScheduler);
        }
        self.host.scheduler().map(|s| match s.kind {
            timer::Kind::Systemd => Manager::Systemd(s.dir),
            timer::Kind::Launchd => Manager::Launchd(s.dir),
        })
    }

    /// Why nothing may be looked at or changed, or `None`. With `project`, also why that project gets no entry.
    pub fn skip_reason(&self, project: Option<&Path>) -> Option<String> {
        let Some(account) = &self.account_home else {
            return Some("the account database names no home directory".to_string());
        };
        if real(&self.host.home) != real(account) {
            return Some(format!(
                "HOME {} is not the account's own home {}, so the account's fgosd is left alone",
                self.host.home.display(),
                account.display()
            ));
        }
        let default_root = account.join(".local").join("state").join("fgos");
        if real(&self.host.state_root) != real(&default_root) {
            return Some(format!(
                "this state root {} is not the account's default {}",
                self.host.state_root.display(),
                default_root.display()
            ));
        }
        if let Some(project) = project.filter(|p| self.host.is_scratch_project(p)) {
            return Some(format!(
                "this project {} is in a scratch folder (/tmp, /var/tmp or $TMPDIR)",
                project.display()
            ));
        }
        if self.manager().is_none() {
            return Some(format!(
                "no supported service manager on {}",
                self.host.platform
            ));
        }
        None
    }

    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
        (self.call)(program, &args)
    }

    fn systemctl(&self, args: &[&str]) -> Result<String, String> {
        self.run("systemctl", &[&["--user"], args].concat())
    }

    /// The daemon's files. Every writer has passed [`Self::skip_reason`] first.
    fn machine(&self) -> Result<Machine, String> {
        self.account_home
            .as_deref()
            .map(Machine::of_home)
            .ok_or_else(|| "the account database names no home directory".to_string())
    }

    fn launchd_target(&self) -> String {
        format!("{}/{LABEL}", self.host.domain())
    }

    fn query_task(&self) -> Result<String, String> {
        self.run("schtasks", &["/Query", "/TN", TASK, "/XML"])
    }

    /// Whether the OS entry that starts `program` is present and current.
    pub fn state(&self, program: &Path) -> Result<State, String> {
        if let Some(reason) = self.skip_reason(None) {
            return Ok(State::Skipped(reason));
        }
        let program = program.to_string_lossy();
        let on = |answer: Result<String, String>| match answer {
            Ok(_) => State::Current,
            Err(_) => State::Disabled,
        };
        Ok(match self.manager() {
            Some(Manager::Systemd(dir)) => file_state(&dir.join(UNIT), &render_systemd(&program)?)
                .unwrap_or_else(|| on(self.systemctl(&["is-enabled", UNIT]))),
            Some(Manager::Launchd(dir)) => file_state(&dir.join(PLIST), &render_launchd(&program)?)
                .unwrap_or_else(|| on(self.run("launchctl", &["print", &self.launchd_target()]))),
            Some(Manager::TaskScheduler) => match self.query_task() {
                Ok(read_back) => task_state(&read_back, &program),
                Err(_) => State::Missing,
            },
            None => State::Skipped("no supported service manager".to_string()),
        })
    }

    /// Writes the OS entry that starts `program guard` and turns it on. A current entry is left alone; an entry
    /// of the same name without the marker is refused.
    pub fn write(&self, program: &Path) -> Result<Done, String> {
        match self.state(program)? {
            State::Skipped(reason) => return Ok(Done::Skipped(reason)),
            State::Current => return Ok(Done::Unchanged),
            _ => {}
        }
        let text = program.to_string_lossy();
        match self.manager() {
            Some(Manager::Systemd(dir)) => {
                write_unit(&dir, UNIT, &render_systemd(&text)?)?;
                self.systemctl(&["daemon-reload"])?;
                self.systemctl(&["enable", "--now", UNIT])?;
            }
            Some(Manager::Launchd(dir)) => {
                write_unit(&dir, PLIST, &render_launchd(&text)?)?;
                // Not loaded yet is fine.
                let _ = self.run("launchctl", &["bootout", &self.launchd_target()]);
                let file = dir.join(PLIST);
                self.run(
                    "launchctl",
                    &["bootstrap", &self.host.domain(), &file.to_string_lossy()],
                )?;
            }
            Some(Manager::TaskScheduler) => self.create_task(&text)?,
            None => {}
        }
        Ok(Done::Changed)
    }

    fn create_task(&self, program: &str) -> Result<(), String> {
        let user = self
            .windows
            .user
            .as_deref()
            .ok_or("USERNAME is not set, so the task cannot name its account")?;
        let xml = render_task(program, user)?;
        if self.query_task().is_ok_and(|have| !have.contains(MARKER)) {
            return Err(foreign(&format!("the task {TASK}")));
        }
        let dir = self.machine()?.dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        // `schtasks` reads the definition as UTF-16 with a byte order mark.
        let bytes: Vec<u8> = std::iter::once(0xfeff)
            .chain(xml.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect();
        let file = dir.join("task.xml");
        std::fs::write(&file, bytes)
            .map_err(|e| format!("could not write {}: {e}", file.display()))?;
        let path = file.to_string_lossy();
        let created = self.run("schtasks", &["/Create", "/TN", TASK, "/XML", &path, "/F"]);
        let _ = std::fs::remove_file(&file);
        created?;
        self.run("schtasks", &["/Run", "/TN", TASK]).map(drop)
    }

    /// Whether the service manager answers at all. A read; nothing is changed.
    pub fn manager_answers(&self) -> Result<(), String> {
        match self.manager() {
            Some(Manager::Systemd(_)) => self.systemctl(&["show-environment"]).map(drop),
            Some(Manager::Launchd(_)) => self
                .run("launchctl", &["print", &self.host.domain()])
                .map(drop),
            Some(Manager::TaskScheduler) => self.run("schtasks", &["/Query"]).map(drop),
            None => Err("no supported service manager".to_string()),
        }
    }

    /// Turns a written entry on and starts it: for a guard that does not run although its entry is there.
    pub fn start(&self) -> Result<(), String> {
        if let Some(reason) = self.skip_reason(None) {
            return Err(reason);
        }
        match self.manager() {
            Some(Manager::Systemd(_)) => self.systemctl(&["enable", "--now", UNIT]).map(drop),
            Some(Manager::Launchd(dir)) => {
                let file = dir.join(PLIST);
                // Already loaded is fine.
                let _ = self.run(
                    "launchctl",
                    &["bootstrap", &self.host.domain(), &file.to_string_lossy()],
                );
                self.run("launchctl", &["kickstart", &self.launchd_target()])
                    .map(drop)
            }
            Some(Manager::TaskScheduler) => {
                let _ = self.run("schtasks", &["/Change", "/TN", TASK, "/ENABLE"]);
                self.run("schtasks", &["/Run", "/TN", TASK]).map(drop)
            }
            None => Err("no supported service manager".to_string()),
        }
    }

    /// Turns the OS entry off and deletes it, when it carries the marker.
    pub fn remove(&self) -> Result<Done, String> {
        if let Some(reason) = self.skip_reason(None) {
            return Ok(Done::Skipped(reason));
        }
        match self.manager() {
            Some(Manager::Systemd(dir)) if owned(&dir.join(UNIT)) => {
                // Not loaded: the file is still removed.
                let _ = self.systemctl(&["disable", "--now", UNIT]);
                delete(&dir.join(UNIT))?;
                self.systemctl(&["daemon-reload"])?;
            }
            Some(Manager::Launchd(dir)) if owned(&dir.join(PLIST)) => {
                let _ = self.run("launchctl", &["bootout", &self.launchd_target()]);
                delete(&dir.join(PLIST))?;
            }
            Some(Manager::TaskScheduler)
                if self.query_task().is_ok_and(|have| have.contains(MARKER)) =>
            {
                // Not running is fine.
                let _ = self.run("schtasks", &["/End", "/TN", TASK]);
                self.run("schtasks", &["/Delete", "/TN", TASK, "/F"])?;
            }
            _ => return Ok(Done::Unchanged),
        }
        Ok(Done::Changed)
    }

    /// The variables of a project's entry: those its installed entry has, else those of its old timer unit,
    /// else the caller's, each with the folder of any tool it cannot reach added from the caller.
    fn project_env(&self, project: &Path, stem: &str) -> Result<BTreeMap<String, String>, String> {
        let old = Schedule::SchedulerPulse;
        let installed: Option<Vec<(String, String)>> = self
            .machine()?
            .read_entry(stem)
            .ok()
            .map(|entry| entry.env.into_iter().collect())
            .or_else(|| {
                let units = self.host.scheduler()?;
                timer::installed_vars(&units, &timer::unit_stem(project, old), old)
            })
            .or_else(|| {
                let kept = self.machine().ok()?.read_kept(stem)?;
                Some(kept.env.into_iter().collect())
            });
        if self.host.platform == "win32" {
            return Ok(self.windows_env(installed));
        }
        let host = match installed {
            Some(vars) => {
                let fixed: Vec<String> = self
                    .host
                    .probe_path()
                    .split(':')
                    .map(str::to_string)
                    .collect();
                let holds = |dir: &str, tool: &str| {
                    resolve_program_in(tool, dir, "", false, true).is_some()
                };
                timer::pin_vars(&self.host, &vars, &fixed, ':', &timer::WAKE_TOOLS, &holds)
            }
            None => self.host.clone(),
        };
        Ok(old.service_vars(&host).into_iter().collect())
    }

    /// The Windows counterpart of the unit's variables. A replaced PATH keeps none of the system's folders, so
    /// they are named; tools are found by the `PATHEXT` names.
    fn windows_env(&self, installed: Option<Vec<(String, String)>>) -> BTreeMap<String, String> {
        let home = self.host.home.to_string_lossy().into_owned();
        let root = &self.windows.system_root;
        let fixed = vec![
            format!("{home}\\.local\\bin"),
            format!("{root}\\System32"),
            root.clone(),
            format!("{root}\\System32\\WindowsPowerShell\\v1.0"),
        ];
        // On Unix git sits in a fixed folder; on Windows it has to be looked for like the others.
        let tools: Vec<&str> = timer::WAKE_TOOLS.iter().copied().chain(["git"]).collect();
        let pathext = self.windows.pathext.as_str();
        let find = |tool: &str, path: &str| resolve_program_in(tool, path, pathext, true, true);
        let mut caller = self.host.clone();
        caller.tool_dirs = Vec::new();
        for tool in &tools {
            let found = find(tool, &self.windows.path);
            if let Some(dir) = found.as_deref().and_then(Path::parent) {
                let dir = dir.to_string_lossy().into_owned();
                if !caller.tool_dirs.contains(&dir) {
                    caller.tool_dirs.push(dir);
                }
            }
        }
        let holds = |dir: &str, tool: &str| find(tool, dir).is_some();
        let host = match installed {
            Some(vars) => timer::pin_vars(&caller, &vars, &fixed, ';', &tools, &holds),
            None => caller,
        };
        let mut dirs = fixed;
        for dir in host.tool_dirs {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
        let mut vars: BTreeMap<String, String> = host.herdr_env.into_iter().collect();
        vars.insert("PATH".to_string(), dirs.join(";"));
        vars.insert("HOME".to_string(), home);
        vars
    }

    /// The entry `project` should have now.
    fn wanted_entry(&self, project: &Path) -> Result<ProjectEntry, String> {
        let directory = timer::absolute(project);
        let stem = project_stem(project);
        let vars = self.project_env(project, &stem)?;
        let mut values = vec![("projectRoot", directory.as_str())];
        values.extend(vars.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        timer::refuse_unsafe_unit_values(&values)?;
        Ok(ProjectEntry {
            stem,
            directory: PathBuf::from(directory),
            env: vars,
        })
    }

    fn compare(&self, wanted: &ProjectEntry) -> Result<State, String> {
        let machine = self.machine()?;
        Ok(match machine.read_entry(&wanted.stem) {
            Ok(have) if have == *wanted => State::Current,
            _ if machine.entry_path(&wanted.stem).exists() => State::Stale,
            _ => State::Missing,
        })
    }

    /// Whether `project`'s entry is present and current.
    pub fn project_state(&self, project: &Path) -> Result<State, String> {
        if let Some(reason) = self.skip_reason(Some(project)) {
            return Ok(State::Skipped(reason));
        }
        self.compare(&self.wanted_entry(project)?)
    }

    /// Writes `project`'s entry, unless it is current.
    pub fn write_project(&self, project: &Path) -> Result<Done, String> {
        if let Some(reason) = self.skip_reason(Some(project)) {
            return Ok(Done::Skipped(reason));
        }
        let wanted = self.wanted_entry(project)?;
        if self.compare(&wanted)? == State::Current {
            return Ok(Done::Unchanged);
        }
        self.machine()?
            .write_entry(&wanted)
            .map_err(|e| format!("could not write {}: {e}", wanted.stem))?;
        // The entry carries the environment from here on.
        let _ = self.machine()?.forget_kept(&wanted.stem);
        Ok(Done::Changed)
    }

    /// Removes `project`'s entry. A scratch project may lose a leftover one.
    pub fn remove_project(&self, project: &Path) -> Result<Done, String> {
        if let Some(reason) = self.skip_reason(None) {
            return Ok(Done::Skipped(reason));
        }
        let stem = project_stem(project);
        let file = self.machine()?.entry_path(&stem);
        match std::fs::remove_file(&file) {
            Ok(()) => Ok(Done::Changed),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Done::Unchanged),
            Err(e) => Err(format!("could not remove {}: {e}", file.display())),
        }
    }

    /// Whether `project` still has its own timer, or a unit of one of the three timers that one replaced.
    pub fn has_old_timer(&self, project: &Path) -> bool {
        timer::installed_units(&self.host, project)
    }

    /// Removes those units, whatever the project's config says. A shell without a service manager changes
    /// nothing: a deleted unit file would leave the loaded timer running.
    pub fn remove_old_timer(&self, project: &Path) -> Result<Done, String> {
        if let Some(reason) = self.skip_reason(Some(project)) {
            return Ok(Done::Skipped(reason));
        }
        if !self.has_old_timer(project) {
            return Ok(Done::Unchanged);
        }
        self.manager_answers()
            .map_err(|e| format!("the old timer was left alone: {e}"))?;
        let run = |program: &str, args: &[String]| (self.call)(program, args).map(drop);
        let env = timer::TimerEnv {
            host: self.host.clone(),
            jobs_enabled: &|_| Ok(false),
            host_bin: &|_| None,
            run: &run,
        };
        let fix = timer::remove_managed_timer(Schedule::SchedulerPulse, project, &env);
        if self.has_old_timer(project) {
            return Err(format!("the old timer is still there: {}", fix.message));
        }
        Ok(Done::Changed)
    }

    /// Every project entry of the account, and the files that could not be read. Reads only.
    pub fn projects(&self) -> (Vec<ProjectEntry>, Vec<Problem>) {
        self.machine().map(|m| m.read_entries()).unwrap_or_default()
    }

    /// The entries whose project directory no longer exists. A directory that cannot be read is not gone.
    pub fn gone_directories(&self) -> Vec<ProjectEntry> {
        let (entries, _) = self.projects();
        entries
            .into_iter()
            .filter(|entry| match std::fs::metadata(&entry.directory) {
                Ok(found) => !found.is_dir(),
                Err(e) => e.kind() == std::io::ErrorKind::NotFound,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_scratch::{scratch, Scratch};
    use std::cell::RefCell;

    struct World {
        home: Scratch,
        calls: RefCell<Vec<String>>,
        /// What `schtasks /Query` answers; `None` is "no such task".
        task: RefCell<Option<String>>,
    }

    impl World {
        fn new() -> Self {
            Self {
                home: scratch("daemon"),
                calls: RefCell::new(Vec::new()),
                task: RefCell::new(None),
            }
        }

        fn host(&self, platform: &str) -> Host {
            Host {
                platform: platform.to_string(),
                home: self.home.to_path_buf(),
                uid: 501,
                xdg_config_home: Some(self.home.join("cfg").to_string_lossy().into_owned()),
                state_root: self.home.join(".local").join("state").join("fgos"),
                tool_dirs: Vec::new(),
                herdr_env: Vec::new(),
                scratch_roots: Vec::new(),
            }
        }

        fn with<T>(&self, host: Host, body: impl FnOnce(&mut EntryEnv) -> T) -> T {
            let call = |program: &str, args: &[String]| -> Result<String, String> {
                let line = format!("{program} {}", args.join(" "));
                self.calls.borrow_mut().push(line);
                match args.first().map(String::as_str) {
                    Some("/Query") => self.task.borrow().clone().ok_or_else(|| "none".into()),
                    _ => Ok(String::new()),
                }
            };
            body(&mut EntryEnv {
                account_home: Some(self.home.to_path_buf()),
                host,
                windows: WindowsFacts {
                    user: Some("PC\\u".into()),
                    system_root: "C:\\Windows".into(),
                    ..Default::default()
                },
                call: &call,
            })
        }

        fn calls(&self) -> Vec<String> {
            std::mem::take(&mut *self.calls.borrow_mut())
        }
    }

    /// An executable file `name` in the folder `dir` under `root`; answers the folder.
    fn tool(root: &Path, dir: &str, name: &str) -> String {
        let dir = root.join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), "").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
        dir.to_string_lossy().into_owned()
    }

    const BIN: &str = "/home/u/.local/bin/fgosd";
    const WINDOWS_BIN: &str = "C:\\Users\\u & v\\fgosd.exe";

    #[test]
    fn the_three_os_entries_are_exactly_these_texts() {
        assert_eq!(
            render_systemd(BIN).unwrap(),
            include_str!("../tests/goldens/daemon-entry.service")
        );
        assert_eq!(
            render_launchd(BIN).unwrap(),
            include_str!("../tests/goldens/daemon-entry.plist")
        );
        assert_eq!(
            render_task(WINDOWS_BIN, "PC\\u")
                .unwrap()
                .replace("\r\n", "\n"),
            include_str!("../tests/goldens/daemon-entry-task.xml").replace("\r\n", "\n")
        );
        for bad in ["/a%h", "/a$b", "/a\nb"] {
            assert!(render_systemd(bad).is_err(), "{bad}");
            assert!(render_launchd(bad).is_err(), "{bad}");
            assert!(render_task(bad, "u").is_err(), "{bad}");
        }
    }

    #[test]
    fn a_task_read_back_is_current_only_with_no_time_limit_and_both_battery_stops_off() {
        let written = render_task(WINDOWS_BIN, "PC\\u").unwrap();
        // Windows leaves the defaults out of what it returns.
        let read_back = written
            .replace("<RunLevel>LeastPrivilege</RunLevel>", "")
            .replace(
                "<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
                "",
            );
        assert_eq!(task_state(&read_back, WINDOWS_BIN), State::Current);
        for (from, to) in [
            ("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>", ""),
            (
                "<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
                "",
            ),
            (
                "<StopIfGoingOnBatteries>false<",
                "<StopIfGoingOnBatteries>true<",
            ),
            ("PT1M", "PT5M"),
            ("LogonTrigger", "BootTrigger"),
            ("TimeTrigger", "BootTrigger"),
            ("LeastPrivilege", "HighestAvailable"),
            ("fgosd.exe", "other.exe"),
        ] {
            let changed = written.replace(from, to);
            assert_eq!(task_state(&changed, WINDOWS_BIN), State::Stale, "{from}");
        }
        let off = written.replace(
            "<Enabled>true</Enabled>\r\n  </Settings>",
            "<Enabled>false</Enabled>\r\n  </Settings>",
        );
        assert_eq!(task_state(&off, WINDOWS_BIN), State::Disabled);
    }

    #[test]
    fn a_home_that_is_not_the_accounts_own_makes_no_os_call_and_writes_nothing() {
        for platform in ["linux", "darwin", "win32"] {
            let w = World::new();
            let mut fake = w.host(platform);
            fake.home = w.home.join("fake");
            fake.state_root = fake.home.join(".local").join("state").join("fgos");
            w.with(fake, |env| {
                for done in [
                    env.write(Path::new(BIN)),
                    env.remove(),
                    env.write_project(Path::new("/p")),
                    env.remove_project(Path::new("/p")),
                ] {
                    assert!(
                        matches!(&done, Ok(Done::Skipped(why)) if why.contains("is not the account's own home")),
                        "{done:?}"
                    );
                }
                assert!(matches!(env.state(Path::new(BIN)), Ok(State::Skipped(_))));
                assert!(matches!(
                    env.project_state(Path::new("/p")),
                    Ok(State::Skipped(_))
                ));
            });
            assert!(w.calls().is_empty());
            assert!(std::fs::read_dir(&*w.home).unwrap().next().is_none());
        }
    }

    #[test]
    fn a_private_state_root_a_scratch_project_and_an_unknown_platform_are_skipped_with_a_reason() {
        let w = World::new();
        let mut private = w.host("linux");
        private.state_root = w.home.join("elsewhere");
        w.with(private, |env| {
            assert!(env.skip_reason(None).unwrap().contains("state root"));
        });
        let mut scratchy = w.host("linux");
        scratchy.scratch_roots = vec![PathBuf::from("/var/tmp")];
        scratchy.home = w.home.to_path_buf();
        w.with(scratchy, |env| {
            let why = env
                .skip_reason(Some(Path::new("/var/tmp/elsewhere/bench")))
                .unwrap();
            assert!(why.contains("scratch folder"), "{why}");
            assert_eq!(env.skip_reason(Some(&w.home.join("work"))), None);
        });
        w.with(w.host("freebsd"), |env| {
            assert!(env.skip_reason(None).unwrap().contains("service manager"));
        });
        assert!(w.calls().is_empty());
    }

    #[test]
    fn the_entry_is_written_once_turned_on_and_only_a_marked_one_is_removed() {
        for (platform, file, on, off) in [
            (
                "linux",
                "cfg/systemd/user/fgosd.service",
                "systemctl --user enable --now fgosd.service",
                "systemctl --user disable --now fgosd.service",
            ),
            (
                "darwin",
                "Library/LaunchAgents/dev.fgos.fgosd.plist",
                "launchctl bootstrap gui/501",
                "launchctl bootout gui/501/dev.fgos.fgosd",
            ),
        ] {
            let w = World::new();
            let program = Path::new(BIN);
            w.with(w.host(platform), |env| {
                assert_eq!(env.state(program), Ok(State::Missing));
                assert_eq!(env.write(program), Ok(Done::Changed));
                assert!(w.calls().iter().any(|c| c.starts_with(on)), "{platform}");
                assert_eq!(env.write(program), Ok(Done::Unchanged));
                assert_eq!(env.state(Path::new("/other/fgosd")), Ok(State::Stale));
                assert_eq!(env.remove(), Ok(Done::Changed));
                assert!(w.calls().iter().any(|c| c == off), "{platform}");
                assert!(!w.home.join(file).exists());
                std::fs::write(w.home.join(file), "someone else's").unwrap();
                w.calls();
                assert!(env.write(program).unwrap_err().contains("left alone"));
                assert_eq!(env.remove(), Ok(Done::Unchanged));
                assert!(w.calls().is_empty());
            });
        }
    }

    #[test]
    fn the_windows_task_is_created_from_a_file_that_does_not_stay_and_removed_by_name() {
        let w = World::new();
        let program = Path::new("C:\\fgosd.exe");
        w.with(w.host("win32"), |env| {
            assert_eq!(env.write(program), Ok(Done::Changed));
            let calls = w.calls();
            assert!(calls
                .iter()
                .any(|c| c.starts_with("schtasks /Create /TN fgOS\\fgosd /XML")));
            assert!(calls.iter().any(|c| c == "schtasks /Run /TN fgOS\\fgosd"));
            assert!(!w.home.join(".local/state/fgos/fgosd/task.xml").exists());
            *w.task.borrow_mut() = Some(render_task("C:\\fgosd.exe", "PC\\u").unwrap());
            assert_eq!(env.write(program), Ok(Done::Unchanged));
            assert_eq!(env.remove(), Ok(Done::Changed));
            assert!(w
                .calls()
                .iter()
                .any(|c| c == "schtasks /Delete /TN fgOS\\fgosd /F"));
            *w.task.borrow_mut() = Some("<Task/>".into());
            assert!(env.write(program).unwrap_err().contains("left alone"));
            assert_eq!(env.remove(), Ok(Done::Unchanged));
        });
    }

    #[test]
    fn a_project_entry_carries_the_environment_of_the_projects_old_timer_unit_in_both_formats() {
        for platform in ["linux", "darwin"] {
            let w = World::new();
            let project = w.home.join("work");
            let node = tool(&w.home, "old-tools", "node");
            let mut installer = w.host(platform);
            installer.tool_dirs = vec![node];
            installer.herdr_env = vec![("HERDR_SESSION".into(), "a \"b\" & <c>".into())];
            let of_unit: BTreeMap<String, String> = Schedule::SchedulerPulse
                .service_vars(&installer)
                .into_iter()
                .collect();
            let run = |_: &str, _: &[String]| -> Result<(), String> { Ok(()) };
            let host_bin = |_: &Path| Some(PathBuf::from("/r/bin/fgos"));
            let old = timer::TimerEnv {
                host: installer,
                jobs_enabled: &|_| Ok(true),
                host_bin: &host_bin,
                run: &run,
            };
            let fix = timer::fix_managed_timer(Schedule::SchedulerPulse, &project, &old).unwrap();
            assert!(fix.fixed, "{}", fix.message);
            // A caller with nothing of its own: a doctor run from a bare shell.
            w.with(w.host(platform), |env| {
                assert_eq!(env.write_project(&project), Ok(Done::Changed));
                let entry = env.projects().0.remove(0);
                assert_eq!(entry.directory, project);
                assert_eq!(entry.env, of_unit);
            });
        }
    }

    #[test]
    fn an_installed_project_entry_keeps_its_environment_except_for_a_tool_it_cannot_reach() {
        let w = World::new();
        let project = w.home.join("work");
        let node = tool(&w.home, "first", "node");
        let mut first = w.host("linux");
        first.tool_dirs = vec![node.clone()];
        w.with(first, |env| {
            assert_eq!(env.write_project(&project), Ok(Done::Changed));
        });
        let other_node = tool(&w.home, "other", "node");
        let herdr = tool(&w.home, "extra", "herdr");
        let mut later = w.host("linux");
        later.tool_dirs = vec![other_node.clone()];
        later.herdr_env = vec![("HERDR_SESSION".into(), "s".into())];
        w.with(later.clone(), |env| {
            assert_eq!(env.project_state(&project), Ok(State::Current));
        });
        later.tool_dirs.push(herdr.clone());
        w.with(later, |env| {
            assert_eq!(env.project_state(&project), Ok(State::Stale));
            assert_eq!(env.write_project(&project), Ok(Done::Changed));
            let entry = env.projects().0.remove(0);
            let path = &entry.env["PATH"];
            assert!(path.contains(&node) && path.contains(&herdr), "{path}");
            assert!(!path.contains(&other_node), "{path}");
            assert!(!entry.env.contains_key("HERDR_SESSION"));
        });
    }

    #[test]
    fn a_windows_project_entry_finds_tools_by_their_pathext_names() {
        let w = World::new();
        let node = tool(&w.home, "nodejs", "node.EXE");
        let claude = tool(&w.home, "npm", "claude.CMD");
        // The extensionless script cannot be started on Windows.
        let script = tool(&w.home, "script", "claude");
        let project = w.home.join("work");
        w.with(w.host("win32"), |env| {
            env.windows.path = format!("{script};{node};{claude}");
            assert_eq!(env.write_project(&project), Ok(Done::Changed));
            let entry = env.projects().0.remove(0);
            let path: Vec<&str> = entry.env["PATH"].split(';').collect();
            assert!(path.contains(&"C:\\Windows\\System32"), "{path:?}");
            assert!(
                path.ends_with(&[node.as_str(), claude.as_str()]),
                "{path:?}"
            );
            assert!(!path.contains(&script.as_str()), "{path:?}");
            assert!(!entry.env.contains_key("XDG_RUNTIME_DIR"));
            // A caller without a PATH leaves the installed entry as it is.
            env.windows.path = String::new();
            assert_eq!(env.project_state(&project), Ok(State::Current));
        });
        assert!(w.calls().is_empty());
    }

    #[test]
    fn a_value_a_unit_could_not_carry_is_refused_and_entries_of_gone_directories_are_listed() {
        let w = World::new();
        w.with(w.host("linux"), |env| {
            assert!(env.write_project(&w.home.join("a$b")).is_err());
            assert!(env.projects().0.is_empty());
            let kept = w.home.join("kept");
            let gone = w.home.join("gone");
            std::fs::create_dir_all(&kept).unwrap();
            env.write_project(&kept).unwrap();
            env.write_project(&gone).unwrap();
            let listed: Vec<PathBuf> = env
                .gone_directories()
                .into_iter()
                .map(|e| e.directory)
                .collect();
            assert_eq!(listed, std::slice::from_ref(&gone));
            assert_eq!(env.remove_project(&gone), Ok(Done::Changed));
            assert_eq!(env.remove_project(&gone), Ok(Done::Unchanged));
            assert_eq!(env.projects().0.len(), 1);
        });
    }
}
