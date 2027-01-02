//! What a test binary reads while it runs: Cargo's target `runner` traces each process with strace
//! (`strace-runner.sh`), and the logs of all processes of one binary are joined here into the paths it opened, asked
//! about (also ones that do not exist), listed and started. A lost or cut log makes the binary's reads unknown.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

const SCRIPT: &str = include_str!("strace-runner.sh");
const SCRIPT_NAME: &str = "fgos-strace-runner";
const PLAIN_ENV: &str = "FGOS_STRACE_PLAIN";
const TRACE_ENV: &str = "FGOS_STRACE_TRACE";

/// Why this process cannot trace a test run, if it cannot: only Linux, only with a strace that attaches, and never
/// from inside another trace.
pub fn strace_usable() -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("runtime reads are traced on Linux only".to_owned());
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let traced = status
        .lines()
        .filter_map(|l| l.strip_prefix("TracerPid:"))
        .any(|pid| pid.trim() != "0");
    if traced {
        return Err("this run is already traced".to_owned());
    }
    let probe = Command::new("strace")
        .args(["-D", "-f", "--seccomp-bpf", "-y", "-o", "/dev/null", "true"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match probe {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err("strace cannot trace here".to_owned()),
        Err(_) => Err("strace is not installed".to_owned()),
    }
}

/// What the processes of one test binary did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Observed {
    /// Absolute paths read, asked about or looked for.
    pub paths: BTreeSet<PathBuf>,
    /// Absolute directories whose names were listed; `git` run in a directory lists everything below it.
    pub listed: BTreeSet<PathBuf>,
    /// Where a `git` command other than `ls-files` worked, and the command: it may read any of its repository.
    pub git_beyond: BTreeSet<(PathBuf, String)>,
    /// Programs started.
    pub started: BTreeSet<PathBuf>,
    /// Why the above is not everything.
    pub unknown: Option<String>,
}

pub(super) struct Tracer {
    script: PathBuf,
    logs: PathBuf,
    drain: Cell<Option<Drain>>,
    variables: Vec<(String, String)>,
    /// When it was made ready: before every binary it runs.
    pub since: SystemTime,
}

/// The variable naming Cargo's runner for the host target of the toolchain at `root`.
fn runner_variable(root: &Path) -> Option<String> {
    let out = Command::new("rustc")
        .arg("-vV")
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let host = text.lines().find_map(|l| l.strip_prefix("host: "))?;
    Some(format!(
        "CARGO_TARGET_{}_RUNNER",
        host.to_uppercase().replace(['-', '.'], "_")
    ))
}

/// Whether the project chose a runner of its own, which tracing would replace.
fn has_own_runner(root: &Path, variable: &str) -> bool {
    // A value naming this pack's script comes from the run this one is nested in.
    let set = std::env::var(variable).is_ok_and(|v| !v.contains(SCRIPT_NAME));
    set || ["config.toml", "config"].iter().any(|name| {
        std::fs::read_to_string(root.join(".cargo").join(name))
            .is_ok_and(|text| text.lines().any(|l| l.trim_start().starts_with("runner")))
    })
}

impl Tracer {
    /// A tracer writing under `scratch`, the binaries of `untraced` (by id) and of `untraced_builds` (by the sha256
    /// of the executable) left plain; the reason when there is none. With `trace` off every binary runs plain and
    /// the runner only keeps apart what each one prints, where asked ([`Self::capturing`]).
    pub(super) fn prepare(
        root: &Path,
        scratch: &Path,
        untraced: &[String],
        untraced_builds: &BTreeSet<String>,
        trace: bool,
    ) -> Result<Tracer, String> {
        if trace {
            strace_usable()?;
        } else if !cfg!(unix) {
            return Err("the runner is a shell script".to_owned());
        }
        let variable = runner_variable(root).ok_or("the host target is not known")?;
        if has_own_runner(root, &variable) {
            return Err("the project declares a Cargo runner of its own".to_owned());
        }
        let pid = std::process::id();
        let script = scratch.join(format!("{SCRIPT_NAME}-{pid}.sh"));
        let logs = scratch.join(format!("strace-{pid}"));
        let runner = script.to_string_lossy().into_owned();
        // Cargo splits the runner on white space.
        if runner.contains(char::is_whitespace) {
            return Err(format!("the path of the runner has white space: {runner}"));
        }
        let _ = std::fs::remove_dir_all(&logs);
        std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
        std::fs::write(&script, SCRIPT).map_err(|e| format!("{}: {e}", script.display()))?;
        // A file: thousands of sums are more than one variable may hold.
        let builds = logs.join("untraced-builds");
        let sums: String = untraced_builds.iter().map(|s| format!("{s}\n")).collect();
        std::fs::write(&builds, sums).map_err(|e| format!("{}: {e}", builds.display()))?;
        let variables = vec![
            (variable, format!("bash {runner}")),
            (
                "FGOS_STRACE_LOG_DIR".to_owned(),
                logs.to_string_lossy().into_owned(),
            ),
            ("FGOS_STRACE_UNTRACED".to_owned(), untraced.join("\n")),
            (
                "FGOS_STRACE_UNTRACED_BUILDS".to_owned(),
                builds.to_string_lossy().into_owned(),
            ),
            (PLAIN_ENV.to_owned(), "0".to_owned()),
            (TRACE_ENV.to_owned(), u8::from(trace).to_string()),
        ];
        Ok(Tracer {
            script,
            drain: Cell::new(Some(Drain::start(logs.clone()))),
            logs,
            variables,
            since: SystemTime::now(),
        })
    }

    /// The variables of a traced run.
    pub(super) fn variables(&self) -> &[(String, String)] {
        &self.variables
    }

    /// The addition to [`Self::variables`] that keeps what each binary prints.
    pub(super) fn capturing() -> (String, String) {
        ("FGOS_STRACE_CAPTURE".to_owned(), "1".to_owned())
    }

    /// What each binary printed so far, by the file name of its executable.
    pub(super) fn printed(&self) -> BTreeMap<String, String> {
        let out = self.logs.join("out");
        let mut printed: BTreeMap<String, String> = BTreeMap::new();
        for name in log_names(&out) {
            // `<executable>.<pid>.<random>`
            let Some(executable) = name.rsplitn(3, '.').nth(2) else {
                continue;
            };
            let bytes = std::fs::read(out.join(&name)).unwrap_or_default();
            printed
                .entry(executable.to_owned())
                .or_default()
                .push_str(&String::from_utf8_lossy(&bytes));
        }
        printed
    }

    /// The addition to [`Self::variables`] that runs the binaries plain: the second run of a red one.
    pub(super) fn plain() -> (String, String) {
        (PLAIN_ENV.to_owned(), "1".to_owned())
    }

    /// What each binary that ran did, by its executable; then the logs are removed.
    pub(super) fn collect(&self) -> BTreeMap<PathBuf, Observed> {
        let out = self.drain.take().map(Drain::finish).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&self.logs);
        let _ = std::fs::remove_file(&self.script);
        out
    }
}

/// How often the logs of the binaries that finished are read and removed.
const DRAIN_EVERY: Duration = Duration::from_millis(500);

/// Reads each finished binary's logs while the others still run, and removes them: the logs of a whole run are
/// larger than a disk should have to hold.
struct Drain {
    logs: PathBuf,
    stop: mpsc::Sender<()>,
    reader: std::thread::JoinHandle<BTreeMap<PathBuf, Observed>>,
}

impl Drain {
    fn start(logs: PathBuf) -> Drain {
        let (stop, stopped) = mpsc::channel();
        let watched = logs.clone();
        let reader = std::thread::spawn(move || {
            let mut out = BTreeMap::new();
            while stopped.recv_timeout(DRAIN_EVERY) == Err(mpsc::RecvTimeoutError::Timeout) {
                drain_finished(&watched, &mut out);
            }
            out
        });
        Drain { logs, stop, reader }
    }

    /// What every binary did. A reader that died took the reads it had removed with it, so nothing is answered.
    fn finish(self) -> BTreeMap<PathBuf, Observed> {
        let _ = self.stop.send(());
        let Ok(mut out) = self.reader.join() else {
            return BTreeMap::new();
        };
        let names = log_names(&self.logs);
        for meta in names.iter().filter_map(|name| name.strip_suffix(".meta")) {
            read_one(&self.logs, meta, &names, &mut out);
        }
        out
    }
}

fn log_names(logs: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Reads and removes the logs of the runs that have ended.
fn drain_finished(logs: &Path, out: &mut BTreeMap<PathBuf, Observed>) {
    let first = log_names(logs);
    let done: Vec<&str> = first
        .iter()
        .filter_map(|name| name.strip_suffix(".done"))
        .collect();
    if done.is_empty() {
        return;
    }
    // Listed again: every log of a run that had ended at the first listing is in this one.
    let names = log_names(logs);
    for prefix in done {
        read_one(logs, prefix, &names, out);
        let per_process = format!("{prefix}.");
        for name in names.iter().filter(|name| name.starts_with(&per_process)) {
            let _ = std::fs::remove_file(logs.join(name));
        }
    }
}

/// Adds what the run `prefix` of one binary did to `out`.
fn read_one(logs: &Path, prefix: &str, names: &[String], out: &mut BTreeMap<PathBuf, Observed>) {
    let text = std::fs::read_to_string(logs.join(format!("{prefix}.meta"))).unwrap_or_default();
    let mut lines = text.lines();
    let (Some(mode), Some(binary), Some(cwd)) = (lines.next(), lines.next(), lines.next()) else {
        return;
    };
    let observed = out.entry(PathBuf::from(binary)).or_default();
    match mode {
        "untraced" => {
            observed.unknown = Some("the binary is listed as untraced".to_owned());
            return;
        }
        "rerun" => {
            observed.unknown = Some("it ran a second time without the trace".to_owned());
            return;
        }
        _ => {}
    }
    if !logs.join(format!("{prefix}.done")).is_file() {
        observed.unknown = Some("a trace was cut".to_owned());
    }
    let per_process = format!("{prefix}.");
    let processes: BTreeMap<u32, PathBuf> = names
        .iter()
        .filter_map(|name| {
            let pid = name.strip_prefix(&per_process)?.parse().ok()?;
            Some((pid, logs.join(name)))
        })
        .collect();
    if processes.is_empty() {
        observed.unknown = Some("a trace was lost".to_owned());
        return;
    }
    read_processes(&processes, Path::new(cwd), observed);
}

/// Whether `line` opened the index of a repository that holds `below`.
fn opens_index_of(line: &str, below: &Path) -> bool {
    line.starts_with("open")
        && opened(line.trim_end()).is_some_and(|file| {
            file.ends_with(".git/index")
                && file
                    .ancestors()
                    .nth(2)
                    .is_some_and(|repository| below.starts_with(repository))
        })
}

/// The process a `clone` or `fork` line of a log made.
fn born(line: &str) -> Option<u32> {
    let call = line.split_once('(')?.0;
    matches!(call, "clone" | "clone3" | "fork" | "vfork")
        .then(|| {
            line.rsplit_once(" = ")?
                .1
                .split(['<', ' '])
                .next()?
                .parse()
                .ok()
        })
        .flatten()
}

/// Adds the logs of the processes of one binary, started in `cwd`, to `observed`: each process begins where its
/// parent stood when it made it.
fn read_processes(processes: &BTreeMap<u32, PathBuf>, cwd: &Path, observed: &mut Observed) {
    let texts: BTreeMap<u32, String> = processes
        .iter()
        .map(|(pid, path)| {
            let bytes = std::fs::read(path).unwrap_or_default();
            (*pid, String::from_utf8_lossy(&bytes).into_owned())
        })
        .collect();
    let children: BTreeSet<u32> = texts
        .values()
        .flat_map(|text| text.lines().filter_map(born))
        .collect();
    // Each with where it stands and whether it is git.
    let mut waiting: Vec<(u32, PathBuf, bool)> = texts
        .keys()
        .filter(|pid| !children.contains(pid))
        .map(|pid| (*pid, cwd.to_path_buf(), false))
        .collect();
    let started_in = cwd;
    // Only the binary itself has no parent in these logs.
    if waiting.len() != 1 {
        observed.unknown = Some("a process has no known parent".to_owned());
    }
    let mut threads = BTreeSet::new();
    let mut read = BTreeSet::new();
    while let Some((pid, mut cwd, mut git)) = waiting.pop() {
        let Some(text) = texts.get(&pid).filter(|_| read.insert(pid)) else {
            continue;
        };
        let mut ended = false;
        for line in text.lines() {
            ended |= line.starts_with("+++ exited") || line.starts_with("+++ killed");
            if let Some(child) = born(line) {
                if line.contains("CLONE_FS") {
                    threads.extend([pid, child]);
                }
                waiting.push((child, cwd.clone(), git));
                continue;
            }
            let moves = line.starts_with("chdir(") || line.starts_with("fchdir(");
            if moves && line.ends_with("= 0") && threads.contains(&pid) {
                observed.unknown = Some("a thread changed the directory of its process".to_owned());
            }
            git |= line.starts_with("execve(")
                && !line.contains("= -1 ")
                && quoted(&line["execve(".len()..])
                    .is_some_and(|(program, _)| Path::new(&program).ends_with("git"));
            // The index says what every file of the checkout is, and no list can name that.
            if !git && opens_index_of(line, started_in) {
                observed.unknown = Some("it reads the git index".to_owned());
            }
            read_line(line.trim_end(), &mut cwd, observed);
        }
        if !ended {
            observed.unknown = Some("a trace was cut".to_owned());
        }
    }
    if read.len() != texts.len() {
        observed.unknown = Some("a process has no known parent".to_owned());
    }
}

/// `text` without strace's escapes.
fn unescaped(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'\\' || at + 1 == bytes.len() {
            out.push(bytes[at]);
            at += 1;
            continue;
        }
        at += 1;
        let digits = bytes[at..]
            .iter()
            .take(3)
            .take_while(|b| (b'0'..=b'7').contains(b))
            .count();
        if digits > 0 {
            let value = bytes[at..at + digits]
                .iter()
                .fold(0u32, |v, b| v * 8 + u32::from(b - b'0'));
            out.push(value as u8);
            at += digits;
            continue;
        }
        out.push(match bytes[at] {
            b'n' => b'\n',
            b't' => b'\t',
            b'r' => b'\r',
            other => other,
        });
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The text of the quoted string `rest` starts with, and what follows it.
fn quoted(rest: &str) -> Option<(PathBuf, &str)> {
    let inside = rest.strip_prefix('"')?;
    let mut escaped = false;
    for (at, byte) in inside.bytes().enumerate() {
        match byte {
            b'"' if !escaped => {
                return Some((PathBuf::from(unescaped(&inside[..at])), &inside[at + 1..]));
            }
            b'\\' => escaped = !escaped,
            _ => escaped = false,
        }
    }
    None
}

/// The directory strace names beside a descriptor (`AT_FDCWD</a>`, `3</a>`), and what follows it.
fn descriptor(args: &str) -> Option<(PathBuf, &str)> {
    let open = args.find('<')?;
    if !args[..open]
        .chars()
        .all(|c| c.is_ascii_digit() || "AT_FDCW".contains(c))
    {
        return None;
    }
    let inside = &args[open + 1..];
    let close = [">, ", ">)", "> <unfinished"]
        .iter()
        .filter_map(|end| inside.find(end))
        .min()?;
    Some((
        PathBuf::from(unescaped(&inside[..close])),
        &inside[close + 1..],
    ))
}

/// `path` under `base`, with `.` and `..` resolved by their text.
pub(super) fn joined(base: &Path, path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in base.join(path).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// A path through the process's own working directory, as the path it stands for.
fn from_own_cwd(path: PathBuf, cwd: &Path) -> PathBuf {
    ["/proc/self/cwd", "/proc/thread-self/cwd"]
        .iter()
        .find_map(|own| path.strip_prefix(own).ok().map(|rest| cwd.join(rest)))
        .unwrap_or(path)
}

fn read_line(line: &str, cwd: &mut PathBuf, observed: &mut Observed) {
    let Some((call, args)) = line.split_once('(') else {
        return;
    };
    match call {
        "getdents64" => {
            if let Some((dir, _)) = descriptor(args) {
                observed.listed.insert(dir);
            }
        }
        "fchdir" => {
            if let Some((dir, _)) = descriptor(args) {
                *cwd = dir;
            }
        }
        "openat" | "openat2" | "newfstatat" | "statx" | "faccessat" | "faccessat2"
        | "readlinkat" | "execveat" => {
            let Some((dir, rest)) = descriptor(args) else {
                return;
            };
            if args.starts_with("AT_FDCWD<") {
                cwd.clone_from(&dir);
            }
            let Some((path, flags)) = rest.strip_prefix(", ").and_then(quoted) else {
                return;
            };
            // A file the process creates anew is its output.
            let made = call.starts_with("open")
                && flags.contains("O_CREAT")
                && (flags.contains("O_TRUNC") || flags.contains("O_EXCL"));
            if !path.as_os_str().is_empty() && !made {
                let asked = from_own_cwd(joined(&dir, &path), cwd);
                observed.paths.insert(asked);
                // The file an opened path led to, links followed.
                if call.starts_with("open") {
                    observed.paths.extend(opened(line));
                }
            }
        }
        "open" | "stat" | "lstat" | "access" | "readlink" | "statfs" | "chdir" | "execve"
        | "inotify_add_watch" => {
            let args = match call {
                "inotify_add_watch" => args.split_once(", ").map_or("", |(_, rest)| rest),
                _ => args,
            };
            let Some((path, rest)) = quoted(args) else {
                return;
            };
            let path = from_own_cwd(joined(cwd, &path), cwd);
            if call == "chdir" && line.ends_with("= 0") {
                cwd.clone_from(&path);
            }
            if call == "execve" && !line.contains("= -1 ") {
                if path.file_name().is_some_and(|name| name == "git") {
                    read_git(rest, cwd, observed);
                }
                observed.started.insert(path.clone());
            }
            observed.paths.insert(path);
        }
        _ => {}
    }
}

/// The file the descriptor a successful `open` answered names.
fn opened(line: &str) -> Option<PathBuf> {
    let answer = line.rsplit_once(" = ")?.1;
    let inside = answer.split_once('<')?.1.strip_suffix('>')?;
    inside
        .starts_with('/')
        .then(|| PathBuf::from(unescaped(inside)))
}

/// What a `git` started in `cwd` with the command line `argv` can see. Its options before the command say where it
/// works; `ls-files` sees what is below that directory, any other command more than that; and every path argument
/// that leaves the directory is seen too.
fn read_git(argv: &str, cwd: &Path, observed: &mut Observed) {
    let mut rest = argv.strip_prefix(", [").unwrap_or_default();
    let mut words = Vec::new();
    let mut cut = false;
    while let Some((word, after)) = quoted(rest) {
        cut |= after.starts_with("...");
        words.push(word);
        rest = after.strip_prefix(", ").unwrap_or(after);
    }
    if cut || rest.starts_with("...") {
        observed.unknown = Some("the trace cut a git command line".to_owned());
    }
    let mut dir = cwd.to_path_buf();
    let mut words = words.iter().skip(1);
    let mut command = None;
    while let Some(word) = words.next() {
        let text = word.to_string_lossy();
        if text == "-C" {
            if let Some(next) = words.next() {
                dir = joined(&dir, next);
            }
        } else if text == "-c" {
            words.next();
        } else if ["--git-dir", "--work-tree", "--namespace"]
            .iter()
            .any(|option| text.starts_with(option))
        {
            observed.unknown = Some(format!("git {text} may read from anywhere"));
        } else if !text.starts_with('-') {
            command = Some(text.into_owned());
            break;
        }
    }
    for word in words {
        let text = word.to_string_lossy();
        if text.starts_with(':') {
            observed.unknown = Some(format!("git {text} may read from anywhere"));
        } else if !text.starts_with('-')
            && (word.is_absolute() || word.components().any(|c| c == Component::ParentDir))
        {
            if text.contains(['*', '?', '[']) {
                observed.unknown = Some(format!("git {text} may read from anywhere"));
                continue;
            }
            let path = joined(&dir, word);
            // The trailing separator says "everything below".
            observed.listed.insert(path.join(""));
            observed.paths.insert(path);
        }
    }
    match command {
        Some(command) if command == "ls-files" => {
            observed.listed.insert(dir.join(""));
        }
        Some(command) => {
            observed.git_beyond.insert((dir, command));
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(lines: &[&str]) -> Observed {
        let mut observed = Observed::default();
        let mut cwd = PathBuf::from("/w/pkg");
        for line in lines {
            read_line(line, &mut cwd, &mut observed);
        }
        observed
    }

    fn paths(list: &[&str]) -> BTreeSet<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn a_log_names_reads_probes_listings_and_programs_and_no_newly_made_file() {
        let got = read(&[
            r#"openat(AT_FDCWD</w/pkg>, "../data/a\"b.txt", O_RDONLY) = 3</w/data/a"b.txt>"#,
            r#"statx(AT_FDCWD</w/pkg>, "missing", 0, STATX_ALL, 0x7) = -1 ENOENT (No such file or directory)"#,
            r#"openat(AT_FDCWD</w/pkg>, "out.tmp", O_WRONLY|O_CREAT|O_TRUNC, 0666) = 3</w/pkg/out.tmp>"#,
            r#"newfstatat(3</w/pkg/f>, "", {st_mode=S_IFREG}, AT_EMPTY_PATH) = 0"#,
            r#"getdents64(3</w/pkg/fixtures>, 0x1 /* 4 entries */, 32768) = 96"#,
            r#"chdir("/w/sub")                          = 0"#,
            r#"execve("/usr/bin/git", ["git", "-C", "deeper", "ls-files"], 0x7 /* 9 vars */) = 0"#,
            r#"execve("/x/git", ["git"], 0x7 /* 9 vars */) = -1 ENOENT (No such file or directory)"#,
            r#"access("rel", F_OK) <unfinished ...>"#,
        ]);
        assert_eq!(
            got.paths,
            paths(&[
                "/w/data/a\"b.txt",
                "/w/pkg/missing",
                "/w/sub",
                "/usr/bin/git",
                "/x/git",
                "/w/sub/rel",
            ])
        );
        assert_eq!(got.listed, paths(&["/w/pkg/fixtures", "/w/sub/deeper/"]));
        assert_eq!(got.started, paths(&["/usr/bin/git"]));
    }

    #[test]
    fn a_path_through_a_process_own_working_directory_is_read_from_that_directory() {
        let got = read(&[
            r#"statx(AT_FDCWD</w/pkg>, "/proc/self/cwd/d.txt", 0, STATX_ALL, 0x7) = 0"#,
            r#"statx(3</w/other>, "/proc/thread-self/cwd/e.txt", 0, STATX_ALL, 0x7) = 0"#,
            r#"access("/proc/self/cwd/f.txt", F_OK) = 0"#,
        ]);
        assert_eq!(
            got.paths,
            paths(&["/w/pkg/d.txt", "/w/pkg/e.txt", "/w/pkg/f.txt"])
        );
    }

    #[test]
    fn a_log_without_its_end_or_a_run_without_its_logs_reads_as_unknown() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-trace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        for name in ["whole", "cut", "lost", "open"] {
            file(&format!("{name}.meta"), &format!("traced\n/t/{name}\n/w\n"));
        }
        for name in ["whole", "cut", "lost"] {
            file(&format!("{name}.done"), "0\n");
        }
        file("whole.7", "stat(\"a\", {}) = 0\n+++ exited with 0 +++\n");
        file("cut.8", "stat(\"a\", {}) = 0\n");
        file("open.9", "+++ exited with 0 +++\n");
        let got = Drain::start(dir.clone()).finish();
        let why = |name: &str| got[Path::new(&format!("/t/{name}"))].unknown.clone();
        assert_eq!(why("whole"), None);
        assert_eq!(why("cut").as_deref(), Some("a trace was cut"));
        assert_eq!(why("lost").as_deref(), Some("a trace was lost"));
        assert_eq!(why("open").as_deref(), Some("a trace was cut"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_logs_of_a_finished_binary_are_removed_while_the_run_goes_on_and_its_reads_are_kept() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-trace-drain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
        let process = |name: &str, read: &str| {
            let text = format!("stat(\"{read}\", {{}}) = 0\n+++ exited with 0 +++\n");
            file(name, &text);
        };
        let gone = |prefix: &str| {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while ["meta", "done", "7"]
                .iter()
                .any(|end| dir.join(format!("{prefix}.{end}")).exists())
            {
                assert!(std::time::Instant::now() < until, "{prefix} is still there");
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        };
        let drain = Drain::start(dir.clone());
        // One binary, one process of it done and one still running.
        file("b.1.meta", "traced\n/t/b\n/w\n");
        process("b.1.7", "first");
        file("b.2.meta", "traced\n/t/b\n/w\n");
        process("b.2.7", "second");
        file("b.1.done", "0\n");
        gone("b.1");
        assert!(dir.join("b.2.meta").exists() && dir.join("b.2.7").exists());
        file("b.2.done", "0\n");
        gone("b.2");
        // What is left at the end, a run without the trace among it, is read too.
        file("c.3.meta", "rerun\n/t/c\n/w\n");
        let got = drain.finish();
        assert_eq!(
            got[Path::new("/t/b")].paths,
            paths(&["/w/first", "/w/second"])
        );
        assert_eq!(got[Path::new("/t/b")].unknown, None);
        assert!(got[Path::new("/t/c")].unknown.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The logs of one traced binary started in `/w/pkg`, one per process.
    fn logged(label: &str, processes: &[(u32, &[&str])]) -> Observed {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-trace-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();
        file("b.meta", "traced\n/t/b\n/w/pkg\n".to_owned());
        file("b.done", "0\n".to_owned());
        for (pid, lines) in processes {
            let text = format!("{}\n+++ exited with 0 +++\n", lines.join("\n"));
            file(&format!("b.{pid}"), text);
        }
        let mut got = Drain::start(dir.clone()).finish();
        let _ = std::fs::remove_dir_all(&dir);
        got.remove(Path::new("/t/b")).unwrap()
    }

    #[test]
    fn a_git_argument_cut_by_the_trace_leaves_the_binary_unknown() {
        for argv in [
            r#"["git", "-C", "a-directory-with-a-long-name-th"..., "ls-files"]"#,
            r#"["git", "ls-files", ...]"#,
        ] {
            let got = read(&[&format!(
                r#"execve("/usr/bin/git", {argv}, 0x7 /* 9 vars */) = 0"#
            )]);
            assert!(got.unknown.is_some(), "{argv}");
        }
    }

    #[test]
    fn a_git_path_argument_outside_its_directory_is_listed_too() {
        let got = read(&[
            r#"execve("/usr/bin/git", ["git", "ls-files", "../../docs"], 0x7 /* 9 vars */) = 0"#,
        ]);
        assert!(got.listed.contains(Path::new("/docs")), "{:?}", got.listed);
        let got = read(&[
            r#"execve("/usr/bin/git", ["git", "ls-files", ":/docs"], 0x7 /* 9 vars */) = 0"#,
        ]);
        assert!(got.unknown.is_some());
    }

    #[test]
    fn a_git_path_pattern_that_leaves_its_directory_leaves_the_binary_unknown() {
        for pattern in ["../../docs/*.txt", "../d?cs", "/w/[ab]"] {
            let got = read(&[&format!(
                r#"execve("/usr/bin/git", ["git", "ls-files", "{pattern}"], 0x7 /* 9 vars */) = 0"#
            )]);
            assert!(got.unknown.is_some(), "{pattern}");
        }
    }

    #[test]
    fn a_forked_process_starts_in_the_directory_its_parent_was_in() {
        let child: &[&str] = &[
            r#"execve("/usr/bin/git", ["git", "ls-files"], 0x7 /* 9 vars */) = 0"#,
            r#"access("rel", F_OK) = 0"#,
        ];
        // The child's log sorts before its parent's.
        let got = logged(
            "fork",
            &[
                (20, &[r#"chdir("/w/sub") = 0"#, "vfork() = 10"]),
                (10, child),
            ],
        );
        assert_eq!(got.unknown, None);
        assert!(got.listed.contains(Path::new("/w/sub")), "{:?}", got.listed);
        assert!(
            got.paths.contains(Path::new("/w/sub/rel")),
            "{:?}",
            got.paths
        );

        let orphan = logged("orphan", &[(20, &[]), (10, child)]);
        assert!(
            orphan.unknown.is_some(),
            "no parent names the second process"
        );

        let thread = "clone3({flags=CLONE_VM|CLONE_FS|CLONE_THREAD, exit_signal=0}, 88) = 21";
        let shared = logged(
            "shared",
            &[(20, &[thread]), (21, &[r#"chdir("/w/sub") = 0"#])],
        );
        assert!(
            shared.unknown.is_some(),
            "a thread moved the directory of all"
        );
    }

    #[test]
    fn a_test_that_opens_the_index_of_its_own_repository_is_unknown_and_git_opening_it_is_not() {
        let open = r#"openat(AT_FDCWD</w/pkg>, "../.git/index", O_RDONLY) = 3</w/.git/index>"#;
        let elsewhere =
            r#"openat(AT_FDCWD</w/pkg>, "/tmp/r/.git/index", O_RDONLY) = 3</tmp/r/.git/index>"#;
        let git = r#"execve("/usr/bin/git", ["git", "ls-files"], 0x7 /* 9 vars */) = 0"#;
        assert!(logged("index", &[(10, &[open])]).unknown.is_some());
        assert_eq!(logged("temp-index", &[(10, &[elsewhere])]).unknown, None);
        let by_git = logged("git-index", &[(10, &["vfork() = 11"]), (11, &[git, open])]);
        assert_eq!(by_git.unknown, None);
    }

    #[test]
    fn a_descriptor_path_is_decoded_and_a_file_opened_through_a_link_is_named_as_it_resolves() {
        let got = read(&[
            r#"getdents64(3</w/caf\303\251>, 0x1 /* 2 entries */, 32768) = 48"#,
            r#"openat(AT_FDCWD</w/pkg>, "link.txt", O_RDONLY) = 3</w/data/re\303\251l.txt>"#,
        ]);
        assert_eq!(got.listed, paths(&["/w/café"]));
        assert_eq!(got.paths, paths(&["/w/pkg/link.txt", "/w/data/reél.txt"]));
    }

    #[cfg(unix)]
    #[test]
    fn a_second_run_marks_only_the_binaries_that_ran_a_test_not_the_ones_it_only_listed() {
        // Under a trace the runner writes nothing at all.
        if strace_usable().is_err_and(|why| why == "this run is already traced") {
            return;
        }
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-rerun-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("logs")).unwrap();
        std::fs::write(dir.join("runner.sh"), SCRIPT).unwrap();
        let runs: [&[&str]; 5] = [
            // How nextest lists a binary, before it runs any test of the build.
            &["/bin/true", "--list", "--format", "terse"],
            &["/bin/true", "--list", "--format", "terse", "--ignored"],
            // What runs a test, or may: the binary's reads are then not all traced.
            &["/bin/echo", "one", "--exact", "--nocapture"],
            &["/bin/sh", "-c", "exit 0", "--list"],
            &["/bin/test", "--list", "--format", "terse", "--other"],
        ];
        for words in runs {
            let mut command = Command::new("bash");
            // What a traced run of this suite tells its own binaries is not what this one is told.
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().starts_with("FGOS_STRACE_") {
                    command.env_remove(name);
                }
            }
            command
                .arg(dir.join("runner.sh"))
                .args(words)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .env(PLAIN_ENV, "1")
                .env("FGOS_STRACE_LOG_DIR", dir.join("logs"))
                .status()
                .unwrap();
        }
        let got = Drain::start(dir.join("logs")).finish();
        let marked: Vec<&Path> = got.keys().map(PathBuf::as_path).collect();
        assert_eq!(marked, ["/bin/echo", "/bin/sh", "/bin/test"].map(Path::new));
        assert!(got.values().all(|observed| observed.unknown.is_some()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_binary_whose_interrupt_signals_cannot_be_restored_runs_without_a_trace() {
        use std::os::unix::fs::PermissionsExt;
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-old-env-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::create_dir_all(dir.join("logs")).unwrap();
        // An `env` that does not know the option.
        let env = dir.join("bin/env");
        std::fs::write(&env, "#!/bin/sh\nexit 125\n").unwrap();
        std::fs::set_permissions(&env, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(dir.join("runner.sh"), SCRIPT).unwrap();
        let path = format!(
            "{}:{}",
            dir.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let status = Command::new("bash")
            .arg(dir.join("runner.sh"))
            .args(["/bin/sh", "-c", "exit 7"])
            .envs([("PATH", path.as_str()), (PLAIN_ENV, "0")])
            .env("FGOS_STRACE_LOG_DIR", dir.join("logs"))
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(7));
        assert_eq!(std::fs::read_dir(dir.join("logs")).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
