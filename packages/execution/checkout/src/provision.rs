//! Provisioning: dependency install, the project's setup commands, the main checkout's ignored skill directories,
//! and the record of what they placed.

use crate::record::{self, Placed, Record};
use crate::{git, Error, ErrorKind, Result};
use fgos_git::{GitDriver, RepoHandle};
use fgos_process::spawn::{resolve_program, run_bounded_command, Outcome};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Generous ceiling for one install or setup command (a cold compile can take minutes on a loaded machine); it
/// only keeps a hung command from wedging a claim forever.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// The skill root of each agent CLI; `AGENT_SKILL_DIRS` in the Node payload was its twin and is gone.
const SKILL_ROOTS: [&str; 5] = [
    ".claude/skills",
    ".agents/skills",
    ".omp/skills",
    ".pi/skills",
    ".grok/skills",
];

fn output_text(stdout: &[u8], stderr: &[u8]) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(stdout),
        String::from_utf8_lossy(stderr)
    )
    .trim()
    .to_owned()
}

/// Run `command` to completion in `cwd`; `Err` carries the failure text (exit status or timeout, then output).
fn run(command: Command, label: &str) -> std::result::Result<(), String> {
    match run_bounded_command(command, None, COMMAND_TIMEOUT, |_| ()) {
        Ok(Outcome::Exited(out)) if out.status.success() => Ok(()),
        Ok(Outcome::Exited(out)) => Err(format!(
            "{label} failed ({}){}",
            out.status,
            tail(&output_text(&out.stdout, &out.stderr))
        )),
        Ok(Outcome::TimedOut { stdout, stderr }) => Err(format!(
            "{label} timed out{}",
            tail(&output_text(&stdout, &stderr))
        )),
        Err(error) => Err(format!("{label} could not start: {error}")),
    }
}

fn tail(output: &str) -> String {
    if output.is_empty() {
        String::new()
    } else {
        format!("\n{output}")
    }
}

/// Install the checkout's own `node_modules`: `npm ci` when `package-lock.json` exists, else `npm install`, only
/// when `package.json` declares dependencies or devDependencies. Returns whether it installed.
pub fn provision_dependencies(worktree: &Path) -> Result<bool> {
    let manifest = worktree.join("package.json");
    let Ok(text) = fs::read_to_string(&manifest) else {
        return Ok(false);
    };
    let package: Value = serde_json::from_str(&text).map_err(|e| {
        Error::new(
            ErrorKind::Provision,
            format!("{} is not valid JSON: {e}", manifest.display()),
        )
        .at(worktree)
    })?;
    let declared = |key: &str| {
        package
            .get(key)
            .and_then(Value::as_object)
            .is_some_and(|o| !o.is_empty())
    };
    if !declared("dependencies") && !declared("devDependencies") {
        return Ok(false);
    }
    let subcommand = if worktree.join("package-lock.json").exists() {
        "ci"
    } else {
        "install"
    };
    // npm as the caller's environment finds it: PATH, and on Windows PATHEXT for its `npm.cmd` shim.
    let Some(npm) = resolve_program(
        "npm",
        &std::env::var("PATH").unwrap_or_default(),
        &std::env::var("PATHEXT").unwrap_or_default(),
        cfg!(windows),
    ) else {
        return Err(Error::new(
            ErrorKind::Provision,
            format!(
                "npm {subcommand} failed in \"{}\": npm is not on PATH",
                worktree.display()
            ),
        )
        .at(worktree));
    };
    let mut command = Command::new(npm);
    command.arg(subcommand).current_dir(worktree);
    run(command, &format!("npm {subcommand}")).map_err(|m| {
        Error::new(
            ErrorKind::Provision,
            format!("{m} in \"{}\"", worktree.display()),
        )
        .at(worktree)
    })?;
    Ok(true)
}

/// The configured `worktreeSetup.commands`, read from the main checkout's project config whatever root is passed:
/// a worker's edit to its own checkout's config never changes what runs.
fn setup_commands(repo_root: &Path) -> Result<Vec<String>> {
    let snapshot = fgos_config::machine::project_snapshot(repo_root, |key| std::env::var(key).ok())
        .map_err(|e| {
            Error::new(
                ErrorKind::Provision,
                format!("reading worktreeSetup.commands failed: {e:?}"),
            )
        })?;
    Ok(snapshot
        .value
        .get("worktreeSetup")
        .and_then(|s| s.get("commands"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default())
}

/// Run each configured setup command through the shell in `worktree`, in order, with `FGOS_REPO_ROOT` set to the
/// main checkout. The first failure stops the run and names the command with its output.
pub fn run_setup_commands(worktree: &Path, repo_root: &Path) -> Result<()> {
    for line in setup_commands(repo_root)? {
        #[cfg(windows)]
        let mut command = {
            let mut c = Command::new("cmd");
            c.args(["/d", "/s", "/c", &line]);
            c
        };
        #[cfg(not(windows))]
        let mut command = {
            let mut c = Command::new("sh");
            c.args(["-c", &line]);
            c
        };
        command
            .current_dir(worktree)
            .env("FGOS_REPO_ROOT", repo_root);
        run(command, "command").map_err(|detail| {
            let output = detail
                .split_once('\n')
                .map(|(_, o)| format!("\n{o}"))
                .unwrap_or_default();
            let mut error = Error::new(
                ErrorKind::Provision,
                format!(
                    "worktree setup command failed in \"{}\": {line}{output}",
                    worktree.display()
                ),
            )
            .at(worktree);
            error.command = Some(line.clone());
            error
        })?;
    }
    Ok(())
}

fn copy_tree(source: &Path, target: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(source)?;
    if meta.file_type().is_symlink() {
        let link = fs::read_link(source)?;
        #[cfg(unix)]
        return std::os::unix::fs::symlink(link, target);
        #[cfg(windows)]
        return if fs::metadata(source).is_ok_and(|m| m.is_dir()) {
            std::os::windows::fs::symlink_dir(link, target)
        } else {
            std::os::windows::fs::symlink_file(link, target)
        };
    }
    if meta.is_dir() {
        fs::create_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_tree(&entry.path(), &target.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(source, target).map(drop)
    }
}

/// Give the checkout the skill directories the main checkout holds that Git does not: under each agent CLI's skill
/// root, every directory the main checkout ignores and the checkout lacks. Copied for real, never hardlinked; a
/// link is never followed; an existing target is left alone, so a rerun copies nothing. Git is asked about these
/// directories only (`check-ignore`), never for the main checkout's whole ignored tree, which walks every build
/// directory and ran past the Git port's deadline on a loaded machine.
pub fn provision_skill_roots(driver: &GitDriver, worktree: &Path, repo_root: &Path) -> Result<()> {
    let mut candidates: Vec<(String, std::path::PathBuf)> = Vec::new();
    for root in SKILL_ROOTS {
        let source = repo_root.join(root);
        match fs::symlink_metadata(&source) {
            Ok(meta) if meta.is_dir() => {}
            _ => continue,
        }
        let Ok(entries) = fs::read_dir(&source) else {
            continue;
        };
        let mut names: Vec<_> = entries.filter_map(std::result::Result::ok).collect();
        names.sort_by_key(fs::DirEntry::file_name);
        for entry in names {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let rel = format!("{root}/{}", entry.file_name().to_string_lossy());
            if !worktree.join(&rel).exists() {
                candidates.push((rel, entry.path()));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }
    let repo = git::open(driver, repo_root, repo_root)?;
    let mut ignored: BTreeSet<Vec<u8>> = BTreeSet::new();
    let paths: Vec<Vec<u8>> = candidates
        .iter()
        .map(|(rel, _)| rel.as_bytes().to_vec())
        .collect();
    for batch in paths.chunks(4096) {
        ignored.extend(driver.ignored_paths(&repo, batch).map_err(Error::git)?);
    }
    for (rel, source) in candidates {
        if !ignored.contains(rel.as_bytes()) {
            continue;
        }
        let target = worktree.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| Error::io(format!("creating {}", parent.display()), &e))?;
        }
        copy_tree(&source, &target).map_err(|e| {
            Error::worktree(format!(
                "could not copy skill directory \"{rel}\" into \"{}\": {e}",
                worktree.display()
            ))
            .detail("worktreePath", worktree.display().to_string())
            .detail("skillDirectory", rel.clone())
            .at(worktree)
        })?;
    }
    Ok(())
}

/// Untracked and ignored paths of the checkout, a wholly untracked or ignored directory collapsed to `dir/`. Git
/// also names an ignored path inside a collapsed untracked directory; the directory already covers it.
pub(crate) fn untracked_entries(
    driver: &GitDriver,
    worktree: &Path,
    repo_root: &Path,
) -> Result<Vec<String>> {
    let repo = git::open(driver, worktree, repo_root)?;
    let listed: Vec<String> = git::status_entries(driver, &repo)?
        .into_iter()
        .filter(|e| e.untracked || e.ignored)
        .map(|e| String::from_utf8_lossy(&e.path).into_owned())
        .collect();
    let dirs: Vec<&String> = listed.iter().filter(|rel| rel.ends_with('/')).collect();
    Ok(listed
        .iter()
        .filter(|rel| {
            !dirs
                .iter()
                .any(|dir| *rel != *dir && rel.starts_with(dir.as_str()))
        })
        .cloned()
        .collect())
}

pub(crate) fn file_digest(file: &Path) -> std::io::Result<String> {
    Ok(Sha256::digest(fs::read(file)?)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Record `rel` and everything under it: a file by its digest, a symlink by its target. Any other kind is left
/// unrecorded, so remove leaves it in place.
fn record_placed(worktree: &Path, rel: &str, placed: &mut Vec<Placed>) -> std::io::Result<()> {
    let abs = worktree.join(rel);
    let meta = fs::symlink_metadata(&abs)?;
    if meta.file_type().is_symlink() {
        placed.push(Placed::Symlink {
            path: rel.to_owned(),
            target: fs::read_link(&abs)?.to_string_lossy().into_owned(),
        });
    } else if meta.is_file() {
        placed.push(Placed::File {
            path: rel.to_owned(),
            sha256: file_digest(&abs)?,
        });
    } else if meta.is_dir() {
        placed.push(Placed::Dir {
            path: rel.to_owned(),
        });
        let mut names: Vec<String> = fs::read_dir(&abs)?
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
            .collect();
        names.sort();
        for name in names {
            record_placed(worktree, &format!("{rel}/{name}"), placed)?;
        }
    }
    Ok(())
}

/// Provision a checkout the Git port has just created (dependency install, the main checkout's ignored skill
/// directories, then the project's setup commands) and record what that placed: every new untracked or ignored
/// path, a file with its content digest, and the dependency directory declared as regenerable. The record is
/// written even when a step fails, so a half provisioned checkout can still be removed. `disposable` marks a
/// checkout made only to run a check in: removal then takes back every untracked or ignored byte there.
pub fn provision(
    worktree: &Path,
    repo_root: &Path,
    state_root: &Path,
    disposable: bool,
) -> Result<()> {
    let driver = git::driver(state_root)?;
    let before: BTreeSet<String> = untracked_entries(&driver, worktree, repo_root)?
        .into_iter()
        .collect();
    let mut regenerable = Vec::new();
    let steps = (|| -> Result<()> {
        if provision_dependencies(worktree)? {
            regenerable.push("node_modules".to_owned());
        }
        provision_skill_roots(&driver, worktree, repo_root)?;
        run_setup_commands(worktree, repo_root)
    })();
    let mut placed = Vec::new();
    for entry in untracked_entries(&driver, worktree, repo_root)? {
        let rel = entry.trim_end_matches('/');
        if !before.contains(&entry) && !regenerable.iter().any(|r| r == rel) {
            record_placed(worktree, rel, &mut placed)
                .map_err(|e| Error::io(format!("recording {rel}"), &e))?;
        }
    }
    let (dev, ino) = record::stat_identity(worktree)
        .map_err(|e| Error::io(format!("reading {}", worktree.display()), &e))?;
    record::write(
        state_root,
        worktree,
        &Record {
            worktree: record::realpath_or_self(worktree),
            dev,
            ino,
            regenerable,
            placed,
            disposable,
        },
    )?;
    point_cargo_at_own_target(&driver, worktree, repo_root, state_root)?;
    steps
}
const CARGO_CONFIG: &str = ".cargo/config.toml";

/// Whether `line` is the one an earlier release wrote into a worktree's cargo config: `target-dir` naming exactly
/// the directory all worktrees of `repo_root` shared.
fn names_shared_directory(line: &str, repo_root: &Path) -> bool {
    let shared = fgos_convention::build_directory("seat").path.as_str();
    let shared = [
        repo_root.join(shared),
        Path::new(&record::realpath_or_self(repo_root)).join(shared),
    ];
    line.split_once('=')
        .filter(|(key, _)| key.trim() == "target-dir")
        .and_then(|(_, value)| serde_json::from_str::<String>(value.trim()).ok())
        .is_some_and(|value| shared.iter().any(|dir| dir.to_string_lossy() == value))
}

/// Whether the cargo config of `worktree` still names the build directory all worktrees shared.
pub fn has_shared_cargo_line(worktree: &Path, repo_root: &Path) -> bool {
    fs::read_to_string(worktree.join(CARGO_CONFIG))
        .is_ok_and(|text| text.lines().any(|l| names_shared_directory(l, repo_root)))
}

/// Point an existing linked worktree that still names the shared build directory at its own; returns whether it
/// changed the file. Any other worktree, and any other line, is left as it is. The caller keeps this away from a
/// worktree a build is running in.
pub fn repoint_shared_cargo_line(
    worktree: &Path,
    repo_root: &Path,
    state_root: &Path,
) -> Result<bool> {
    if !has_shared_cargo_line(worktree, repo_root) {
        return Ok(false);
    }
    let driver = git::driver(state_root)?;
    point_cargo_at_own_target(&driver, worktree, repo_root, state_root)
}

/// Whether the repository tracks `rel`, read through the Git port.
fn is_tracked(driver: &GitDriver, repo: &RepoHandle, rel: &str) -> Result<bool> {
    let tracked = driver.all_tracked_paths(repo).map_err(Error::git)?;
    Ok(tracked.iter().any(|p| p.as_slice() == rel.as_bytes()))
}

/// Make cargo builds in `worktree` use the worktree's own build directory, so a cargo run without
/// `CARGO_TARGET_DIR` (by hand, or by an uncaged worker) never takes another checkout's artifacts for its own.
///
/// The directory is the workers one Convention names below the project's worktrees directory, the one the
/// confinement resolver binds into a confined writer. The gates' directories stay out of its reach.
///
/// The carrier is the worktree's own `.cargo/config.toml` `[build] target-dir`: cargo reads it for every build
/// started there, with no environment to hand on. A target the file already names is kept (the land door likewise
/// keeps a caller's own), except the directory all worktrees shared, which is replaced. The checkout stays clean: a file the repository tracks is marked skip-worktree, and a
/// file of our own is git-excluded and recorded as placed, so remove takes it back with the rest of provisioning.
fn point_cargo_at_own_target(
    driver: &GitDriver,
    worktree: &Path,
    repo_root: &Path,
    state_root: &Path,
) -> Result<bool> {
    let io =
        |e: std::io::Error| Error::io("pointing cargo at its build directory", &e).at(worktree);
    let repo = git::open(driver, worktree, repo_root)?;
    let Some(target) =
        fgos_git::root_dir("worktrees", Path::new(&record::realpath_or_self(repo_root)))
            .and_then(|worktrees| {
                fgos_convention::worktree_build_directories(
                    &worktrees,
                    Path::new(&record::realpath_or_self(worktree)),
                )
            })
            .map(|directories| directories.workers)
    else {
        return Ok(false);
    };
    let line = format!(
        "target-dir = {}",
        serde_json::to_string(&target.to_string_lossy())
            .map_err(|e| io(std::io::Error::other(e)))?
    );
    let config = worktree.join(CARGO_CONFIG);
    let tracked = is_tracked(driver, &repo, CARGO_CONFIG)?;
    let existing = fs::read_to_string(&config).ok();
    let names_shared = |l: &str| names_shared_directory(l, repo_root);
    let text = match existing.as_deref() {
        Some(t) if t.lines().any(names_shared) => t
            .split_inclusive('\n')
            .map(|l| {
                if names_shared(l) {
                    format!("{line}\n")
                } else {
                    l.to_owned()
                }
            })
            .collect(),
        Some(t) if t.contains("target-dir") => return Ok(false),
        Some(t) if t.lines().any(|l| l.trim() == "[build]") => {
            let mut out = String::new();
            let mut done = false;
            for l in t.lines() {
                out.push_str(l);
                out.push('\n');
                if !done && l.trim() == "[build]" {
                    out.push_str(&line);
                    out.push('\n');
                    done = true;
                }
            }
            out
        }
        Some(t) => format!(
            "{t}{}[build]\n{line}\n",
            if t.ends_with('\n') { "\n" } else { "\n\n" }
        ),
        None => format!("[build]\n{line}\n"),
    };
    if let Some(parent) = config.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    fs::write(&config, text).map_err(io)?;
    if tracked {
        driver
            .mark_skip_worktree(&repo, vec![], &[CARGO_CONFIG])
            .map_err(Error::git)?;
        return Ok(true);
    }
    let exclude = repo.common_dir().join("info/exclude");
    let entry = format!("/{CARGO_CONFIG}");
    let current = fs::read_to_string(&exclude).unwrap_or_default();
    if !current.lines().any(|l| l == entry) {
        if let Some(parent) = exclude.parent() {
            fs::create_dir_all(parent).map_err(io)?;
        }
        let sep = if current.is_empty() || current.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        fs::write(&exclude, format!("{current}{sep}{entry}\n")).map_err(io)?;
    }
    if let Some(mut rec) = record::read(state_root, worktree) {
        if !rec.placed.iter().any(|p| p.path() == ".cargo") {
            rec.placed.push(Placed::Dir {
                path: ".cargo".to_owned(),
            });
        }
        rec.placed.retain(|p| p.path() != CARGO_CONFIG);
        rec.placed.push(Placed::File {
            path: CARGO_CONFIG.to_owned(),
            sha256: file_digest(&config).map_err(io)?,
        });
        record::write(state_root, worktree, &rec)?;
    }
    Ok(true)
}
