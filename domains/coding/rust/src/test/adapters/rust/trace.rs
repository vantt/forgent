//! What a test binary reads while it runs: Cargo's target `runner` traces each process with strace
//! (`strace-runner.sh`), and the logs of all processes of one binary are joined here into the paths it opened, asked
//! about (also ones that do not exist), listed and started. A lost or cut log makes the binary's reads unknown.

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

const SCRIPT: &str = include_str!("strace-runner.sh");
const SCRIPT_NAME: &str = "fgos-strace-runner";
const PLAIN_ENV: &str = "FGOS_STRACE_PLAIN";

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
    /// Programs started.
    pub started: BTreeSet<PathBuf>,
    /// Why the above is not everything.
    pub unknown: Option<String>,
}

pub(super) struct Tracer {
    script: PathBuf,
    logs: PathBuf,
    variables: Vec<(String, String)>,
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
    /// A tracer writing under `scratch`, the binaries of `untraced` left plain; the reason when there is none.
    pub(super) fn prepare(
        root: &Path,
        scratch: &Path,
        untraced: &[String],
    ) -> Result<Tracer, String> {
        strace_usable()?;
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
        let variables = vec![
            (variable, format!("bash {runner}")),
            (
                "FGOS_STRACE_LOG_DIR".to_owned(),
                logs.to_string_lossy().into_owned(),
            ),
            ("FGOS_STRACE_UNTRACED".to_owned(), untraced.join("\n")),
            (PLAIN_ENV.to_owned(), "0".to_owned()),
        ];
        Ok(Tracer {
            script,
            logs,
            variables,
        })
    }

    /// The variables of a traced run.
    pub(super) fn variables(&self) -> &[(String, String)] {
        &self.variables
    }

    /// The addition to [`Self::variables`] that runs the binaries plain: the second run of a red one.
    pub(super) fn plain() -> (String, String) {
        (PLAIN_ENV.to_owned(), "1".to_owned())
    }

    /// What each binary that ran did, by its executable; then the logs are removed.
    pub(super) fn collect(&self) -> BTreeMap<PathBuf, Observed> {
        let out = read_logs(&self.logs);
        let _ = std::fs::remove_dir_all(&self.logs);
        let _ = std::fs::remove_file(&self.script);
        out
    }
}

fn read_logs(logs: &Path) -> BTreeMap<PathBuf, Observed> {
    let mut names: Vec<String> = std::fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    let mut out: BTreeMap<PathBuf, Observed> = BTreeMap::new();
    for meta in &names {
        let Some(prefix) = meta.strip_suffix(".meta") else {
            continue;
        };
        let text = std::fs::read_to_string(logs.join(meta)).unwrap_or_default();
        let mut lines = text.lines();
        let (Some(mode), Some(binary), Some(cwd)) = (lines.next(), lines.next(), lines.next())
        else {
            continue;
        };
        let observed = out.entry(PathBuf::from(binary)).or_default();
        match mode {
            "untraced" => {
                observed.unknown = Some("the binary is listed as untraced".to_owned());
                continue;
            }
            "rerun" => {
                observed.unknown = Some("it ran a second time without the trace".to_owned());
                continue;
            }
            _ => {}
        }
        if !logs.join(format!("{prefix}.done")).is_file() {
            observed.unknown = Some("a trace was cut".to_owned());
        }
        let per_process = format!("{prefix}.");
        let mut traced = 0;
        for name in &names {
            let Some(pid) = name.strip_prefix(&per_process) else {
                continue;
            };
            if pid.parse::<u32>().is_err() {
                continue;
            }
            traced += 1;
            if !read_log(&logs.join(name), Path::new(cwd), observed) {
                observed.unknown = Some("a trace was cut".to_owned());
            }
        }
        if traced == 0 {
            observed.unknown = Some("a trace was lost".to_owned());
        }
    }
    out
}

/// Adds one process's log to `observed`; false when the log does not reach the process's end.
fn read_log(path: &Path, cwd: &Path, observed: &mut Observed) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let mut cwd = cwd.to_path_buf();
    let mut ended = false;
    let mut reader = std::io::BufReader::new(file);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => return ended,
            Ok(_) => {}
            Err(_) => return false,
        }
        let text = String::from_utf8_lossy(&line);
        if text.starts_with("+++ exited") || text.starts_with("+++ killed") {
            ended = true;
        }
        read_line(text.trim_end(), &mut cwd, observed);
    }
}

/// The text of the quoted string `rest` starts with, and what follows it.
fn quoted(rest: &str) -> Option<(PathBuf, &str)> {
    let bytes = rest.strip_prefix('"')?.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'"' => {
                let path = PathBuf::from(String::from_utf8_lossy(&out).into_owned());
                return Some((path, &rest[at + 2..]));
            }
            b'\\' => {
                at += 1;
                let next = *bytes.get(at)?;
                if (b'0'..=b'7').contains(&next) {
                    let mut value = 0u32;
                    let mut digits = 0;
                    while digits < 3 && bytes.get(at).is_some_and(|b| (b'0'..=b'7').contains(b)) {
                        value = value * 8 + u32::from(bytes[at] - b'0');
                        at += 1;
                        digits += 1;
                    }
                    out.push(value as u8);
                    continue;
                }
                out.push(match next {
                    b'n' => b'\n',
                    b't' => b'\t',
                    b'r' => b'\r',
                    other => other,
                });
            }
            other => out.push(other),
        }
        at += 1;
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
    Some((PathBuf::from(&inside[..close]), &inside[close + 1..]))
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
                observed.paths.insert(joined(&dir, &path));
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
            let path = joined(cwd, &path);
            if call == "chdir" && line.ends_with("= 0") {
                cwd.clone_from(&path);
            }
            if call == "execve" && !line.contains("= -1 ") {
                if path.file_name().is_some_and(|name| name == "git") {
                    // The trailing separator says "everything below", which is what git can see from there.
                    observed.listed.insert(git_directory(rest, cwd).join(""));
                }
                observed.started.insert(path.clone());
            }
            observed.paths.insert(path);
        }
        _ => {}
    }
}

/// Where a `git` started in `cwd` works: its `-C` arguments, applied in turn.
fn git_directory(argv: &str, cwd: &Path) -> PathBuf {
    let mut dir = cwd.to_path_buf();
    let mut rest = argv.strip_prefix(", [").unwrap_or_default();
    let mut takes_dir = false;
    while let Some((word, after)) = quoted(rest) {
        if takes_dir {
            dir = joined(&dir, &word);
        }
        takes_dir = word.as_os_str() == "-C";
        rest = after.strip_prefix(", ").unwrap_or_default();
    }
    dir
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
        let got = read_logs(&dir);
        let why = |name: &str| got[Path::new(&format!("/t/{name}"))].unknown.clone();
        assert_eq!(why("whole"), None);
        assert_eq!(why("cut").as_deref(), Some("a trace was cut"));
        assert_eq!(why("lost").as_deref(), Some("a trace was lost"));
        assert_eq!(why("open").as_deref(), Some("a trace was cut"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
