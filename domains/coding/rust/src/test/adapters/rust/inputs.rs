//! What each test binary of a run depends on: the files Cargo compiled into it and into what it links or starts
//! (their `.d` files and the `rerun-if-changed` lines of build scripts, read from this run's own build), and the
//! files it read while it ran (`trace`). Without a trace, a binary whose sources show a sign of starting a program,
//! reading a file or opening a socket has unknown inputs.
//!
//! An entry is a project-relative file, a directory with a trailing `/` (its names or content), or `rust:<crate>`
//! for a workspace crate the binary links or starts.

use super::trace::{joined, Observed};
use super::Crate;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

/// One binary's inputs, or why they are not known.
pub(super) type Recorded = Result<Vec<String>, String>;

/// One test binary of the build.
#[derive(Debug)]
pub(super) struct TestBinary {
    /// The id its results carry: `pkg`, `pkg::target`, `pkg::bin/target`.
    pub id: String,
    pub package: String,
    pub executable: PathBuf,
    sources: Sources,
}

/// The files of one compile, and why they may not be all of it.
#[derive(Debug, Default, Clone)]
struct Sources {
    files: BTreeSet<String>,
    broken: Option<String>,
}

impl Sources {
    fn add(&mut self, other: &Sources) {
        self.files.extend(other.files.iter().cloned());
        self.broken = self.broken.take().or_else(|| other.broken.clone());
    }
}

/// What one build of the run's units produced.
#[derive(Debug, Default)]
pub(super) struct Build {
    pub tests: Vec<TestBinary>,
    /// Each crate's library and build script.
    library: BTreeMap<String, Sources>,
    /// Each program of the workspace: its crate, executable and sources.
    programs: Vec<(String, PathBuf, Sources)>,
    target: PathBuf,
    /// What the path packages outside the workspace were compiled from. Which binary links one is not known, so it
    /// is an input of every one.
    vendored: Sources,
    /// When the traced binaries began: a file older than this, read outside the project, was not made by a test.
    pub since: Option<SystemTime>,
}

/// The paths of one `.d` file's rules.
fn dep_paths(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let Some((_, deps)) = line.split_once(": ") else {
            continue;
        };
        let mut word = String::new();
        let mut chars = deps.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' if chars.peek() == Some(&' ') => word.extend(chars.next()),
                ' ' => {
                    if !word.is_empty() {
                        out.push(std::mem::take(&mut word));
                    }
                }
                c => word.push(c),
            }
        }
        if !word.is_empty() {
            out.push(word);
        }
    }
    out
}

/// The `.d` files Cargo wrote for the artifact with these output files.
fn dep_files(outputs: &[PathBuf], custom_build: bool) -> Vec<PathBuf> {
    let mut out = BTreeSet::new();
    for output in outputs {
        let (Some(dir), Some(stem)) = (output.parent(), output.file_stem()) else {
            continue;
        };
        if custom_build {
            // The script is copied to `build-script-build`; its dependency file keeps the crate's name.
            let all = std::fs::read_dir(dir).into_iter().flatten().flatten();
            out.extend(
                all.map(|entry| entry.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "d")),
            );
            continue;
        }
        let stem = stem.to_string_lossy();
        let found = [Some(stem.as_ref()), stem.strip_prefix("lib")]
            .into_iter()
            .flatten()
            .map(|name| dir.join(format!("{name}.d")))
            .find(|file| file.is_file());
        out.extend(found.or_else(|| linked_from(output).map(|file| file.with_extension("d"))));
    }
    out.into_iter().filter(|file| file.is_file()).collect()
}

/// The file under `deps/` that an uplifted program is the copy of. Cargo writes no `.d` beside a program it built
/// only for a test to start.
fn linked_from(output: &Path) -> Option<PathBuf> {
    let prefix = format!("{}-", output.file_stem()?.to_str()?.replace('-', "_"));
    let length = std::fs::metadata(output).ok()?.len();
    let bytes = std::fs::read(output).ok()?;
    let built = std::fs::read_dir(output.parent()?.join("deps")).ok()?;
    built.flatten().map(|entry| entry.path()).find(|file| {
        file.extension() == output.extension()
            && (file.file_name().and_then(|n| n.to_str())).is_some_and(|n| n.starts_with(&prefix))
            && std::fs::metadata(file).is_ok_and(|m| m.len() == length)
            && std::fs::read(file).is_ok_and(|other| other == bytes)
    })
}

/// `path` with the links of its existing part followed.
fn resolved(path: &Path) -> PathBuf {
    if let Ok(real) = std::fs::canonicalize(path) {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => resolved(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// Where the system and the Rust toolchain install their programs.
fn installed() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let toolchain = [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")];
    [
        "/usr",
        "/bin",
        "/sbin",
        "/lib",
        "/lib64",
        "/opt",
        "/nix/store",
        "/snap",
    ]
    .map(PathBuf::from)
    .into_iter()
    .chain(toolchain.iter().filter_map(|(variable, below)| {
        std::env::var_os(variable)
            .map(PathBuf::from)
            .or_else(|| Some(home.as_ref()?.join(below)))
    }))
    .map(|dir| resolved(&dir))
    .collect()
}

/// What every program of this system reads for itself, and the programs it starts for it.
const SYSTEM: [&str; 29] = [
    "/proc",
    "/sys",
    "/dev",
    "/etc/ld.so.cache",
    "/etc/ld.so.conf",
    "/etc/ld.so.conf.d",
    "/etc/ld.so.preload",
    "/etc/localtime",
    "/etc/timezone",
    "/etc/nsswitch.conf",
    "/etc/passwd",
    "/etc/group",
    "/etc/gai.conf",
    "/etc/hosts",
    "/etc/host.conf",
    "/etc/resolv.conf",
    "/etc/services",
    "/etc/protocols",
    "/etc/locale.alias",
    "/etc/ssl",
    "/etc/ca-certificates",
    "/etc/alternatives",
    "/etc/gitconfig",
    "/etc/gitattributes",
    "/etc/os-release",
    "/etc/terminfo",
    "/run/nscd",
    "/var/run/nscd",
    "/run/systemd",
];

/// What the tools of a build look for in every directory above a checkout.
const SOUGHT_UPWARD: [&str; 10] = [
    ".git",
    ".cargo/config",
    ".cargo/config.toml",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain",
    "rust-toolchain.toml",
    "clippy.toml",
    ".clippy.toml",
    ".gitignore",
];

/// Whether `path` belongs to the system, a toolchain, the history or a run: no input of a test.
fn of_the_system(path: &Path) -> bool {
    path.components().any(|c| {
        [".git", ".gitconfig", ".terminfo"]
            .iter()
            .any(|name| c.as_os_str() == *name)
    }) || path.to_string_lossy().contains("/.fgos/runtime/")
        || path.to_string_lossy().contains("/.config/git/")
        || !path.starts_with("/dev/shm") && SYSTEM.iter().any(|dir| path.starts_with(dir))
        || installed().iter().any(|dir| path.starts_with(dir))
}

/// The directories where tests make their scratch.
fn is_scratch_root(dir: &Path) -> bool {
    [
        std::env::temp_dir(),
        "/tmp".into(),
        "/var/tmp".into(),
        "/dev/shm".into(),
    ]
    .iter()
    .any(|root| resolved(root) == dir)
}

/// Whether what was there at `path` was there before `since`.
fn born_before(path: &Path, since: SystemTime) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| {
        meta.created()
            .ok()
            .or_else(|| crate::test::fingerprint::changed_at(&meta))
            .is_some_and(|at| at < since)
    })
}

/// Whether a read of `path`, outside the project, can answer otherwise another time: a file that stood there before
/// the run, or a path that is not there, in a directory the run did not make.
fn asks_the_machine(path: &Path, root: &Path, since: SystemTime) -> bool {
    if of_the_system(path) {
        return false;
    }
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_file() && born_before(path, since),
        Err(_) => {
            let sought = SOUGHT_UPWARD.iter().any(|name| {
                path.ends_with(name)
                    && path
                        .ancestors()
                        .nth(Path::new(name).components().count())
                        .is_some_and(|dir| root.starts_with(dir))
            });
            let Some(there) = path.ancestors().skip(1).find(|dir| dir.exists()) else {
                return false;
            };
            !sought && !is_scratch_root(there) && born_before(there, since)
        }
    }
}

/// Whether the names of `dir`, outside the project, are this machine's and not the run's own.
fn lists_the_machine(dir: &Path, root: &Path, since: SystemTime) -> bool {
    !of_the_system(dir)
        && !is_scratch_root(dir)
        && !root.starts_with(dir)
        && born_before(dir, since)
}

/// A script says what it does in the trace of its interpreter.
fn is_script(path: &Path) -> bool {
    use std::io::Read;
    let mut start = [0u8; 2];
    std::fs::File::open(path).is_ok_and(|mut file| file.read_exact(&mut start).is_ok())
        && &start == b"#!"
}

struct Tree<'a> {
    root: &'a Path,
    target: &'a Path,
}

impl Tree<'_> {
    /// `path` as a project-relative entry; `None` outside the project and for what a run produces.
    fn entry(&self, path: &Path) -> Option<String> {
        if path.starts_with(self.target) {
            return None;
        }
        let inside = path.strip_prefix(self.root).ok()?;
        let parts: Vec<_> = inside
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect();
        let text = parts.join("/");
        let output = parts.first().is_some_and(|p| p == ".git" || p == "target")
            || text.starts_with(".fgos/runtime")
            || text.starts_with(".fgos/logs");
        (!output && !text.is_empty()).then_some(text)
    }

    /// The entries of a path a test named: itself and, through a link, what it leads to. A path that is not there
    /// may be awaited as a file or as a directory.
    fn named(&self, path: &Path) -> Vec<String> {
        let real = resolved(path);
        let mut out = Vec::new();
        for path in [path, real.as_path()] {
            if let Some(entry) = self.entry(path) {
                if !path.exists() {
                    out.push(format!("{entry}/"));
                }
                out.push(entry);
            }
        }
        out
    }

    /// The sources the `.d` files of an artifact name; they must name its own root source, else they belong to
    /// another build of a shared target directory.
    fn sources(&self, outputs: &[PathBuf], custom_build: bool, source: &Path) -> Sources {
        let files = dep_files(outputs, custom_build);
        let mut out = Sources::default();
        let mut own = false;
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            for path in dep_paths(&text) {
                let path = joined(self.root, Path::new(&path));
                own |= path == source;
                out.files.extend(self.entry(&path));
            }
        }
        if files.is_empty() {
            out.broken = Some("cargo left no dependency file".to_owned());
        } else if !own {
            out.broken = Some("a dependency file does not name this checkout's source".to_owned());
        }
        out
    }

    /// The `rerun-if-changed` paths of the build script whose output directory is `out_dir`.
    fn rerun_paths(&self, out_dir: &Path, package_dir: &Path) -> Sources {
        let mut out = Sources::default();
        let printed = out_dir.parent().map(|dir| dir.join("output"));
        let Some(text) = printed.and_then(|file| std::fs::read_to_string(file).ok()) else {
            out.broken = Some("a build script's output is not readable".to_owned());
            return out;
        };
        let mut named = false;
        for line in text.lines() {
            named |= ["cargo:rerun-if-", "cargo::rerun-if-"]
                .iter()
                .any(|said| line.starts_with(said));
            let Some(path) = line
                .strip_prefix("cargo:rerun-if-changed=")
                .or_else(|| line.strip_prefix("cargo::rerun-if-changed="))
            else {
                continue;
            };
            let path = joined(package_dir, Path::new(path));
            if let Some(entry) = self.entry(&path) {
                let below = if path.is_dir() { "/" } else { "" };
                out.files.insert(format!("{entry}{below}"));
            }
        }
        if !named {
            if let Some(entry) = self.entry(package_dir) {
                out.files.insert(format!("{entry}/"));
            }
        }
        out
    }
}

impl Build {
    /// Reads `cargo test --no-run --message-format=json` output of the workspace of `crates` at `root`.
    fn read(root: &Path, target: &Path, crates: &[Crate], messages: &str) -> Build {
        let tree = Tree { root, target };
        let mut build = Build {
            target: target.to_path_buf(),
            ..Build::default()
        };
        let mut owners: BTreeMap<String, (&Crate, PathBuf)> = BTreeMap::new();
        let mut scripts: Vec<(String, PathBuf)> = Vec::new();
        for message in messages
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        {
            let id = message["package_id"].as_str().unwrap_or_default();
            match message["reason"].as_str() {
                Some("build-script-executed") => {
                    if let Some(dir) = message["out_dir"].as_str() {
                        scripts.push((id.to_owned(), PathBuf::from(dir)));
                    }
                    continue;
                }
                Some("compiler-artifact") => {}
                _ => continue,
            }
            let manifest = PathBuf::from(message["manifest_path"].as_str().unwrap_or_default());
            let dir = manifest.parent().unwrap_or(Path::new("")).to_path_buf();
            let Some(owner) = crates
                .iter()
                .find(|c| joined(root, Path::new(&c.dir)) == dir)
            else {
                // A package of this disk that is no member: registry and git ones are pinned by the lock file.
                if id.starts_with("path+") {
                    let source = message["target"]["src_path"].as_str().unwrap_or_default();
                    let outputs: Vec<PathBuf> = message["filenames"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|f| f.as_str().map(PathBuf::from))
                        .collect();
                    let build_script = message["target"]["kind"][0] == "custom-build";
                    match (tree.entry(&dir), tree.entry(Path::new(source))) {
                        (Some(dir), Some(_)) => {
                            let read = tree.sources(&outputs, build_script, Path::new(source));
                            build.vendored.add(&read);
                            build.vendored.files.insert(format!("{dir}/Cargo.toml"));
                        }
                        _ => {
                            build.vendored.broken =
                                Some("it may link a package outside the project".to_owned());
                        }
                    }
                }
                continue;
            };
            owners.insert(id.to_owned(), (owner, dir));
            let name = message["target"]["name"].as_str().unwrap_or_default();
            let kind = message["target"]["kind"][0].as_str().unwrap_or_default();
            let source = PathBuf::from(message["target"]["src_path"].as_str().unwrap_or_default());
            let executable = message["executable"].as_str().map(PathBuf::from);
            let mut outputs: Vec<PathBuf> = message["filenames"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f.as_str().map(PathBuf::from))
                .collect();
            outputs.extend(executable.clone());
            let sources = tree.sources(&outputs, kind == "custom-build", &source);
            let test = message["profile"]["test"].as_bool() == Some(true);
            match executable {
                Some(executable) if test => build.tests.push(TestBinary {
                    id: match kind {
                        "test" => format!("{}::{name}", owner.name),
                        "bin" | "example" | "bench" => format!("{}::{kind}/{name}", owner.name),
                        _ => owner.name.clone(),
                    },
                    package: owner.name.clone(),
                    executable,
                    sources,
                }),
                Some(executable) if kind == "bin" => {
                    build
                        .programs
                        .push((owner.name.clone(), executable, sources));
                }
                _ if !test => build
                    .library
                    .entry(owner.name.clone())
                    .or_default()
                    .add(&sources),
                _ => {}
            }
        }
        for (id, out_dir) in scripts {
            if let Some((owner, dir)) = owners.get(&id) {
                let read = tree.rerun_paths(&out_dir, dir);
                build
                    .library
                    .entry(owner.name.clone())
                    .or_default()
                    .add(&read);
            }
        }
        build
    }

    /// Builds the chosen units, which the run just built, to learn what the build produced. `None` when it fails.
    pub(super) fn of_run(
        root: &Path,
        crates: &[Crate],
        unit_args: &[String],
        variables: &[(String, String)],
    ) -> Option<Build> {
        let root = std::fs::canonicalize(root).ok()?;
        let cargo = |args: &[&str]| {
            let output = Command::new("cargo")
                .args(args)
                .current_dir(&root)
                .envs(variables.iter().map(|(k, v)| (k, v)))
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|o| o.status.success())?;
            Some(String::from_utf8_lossy(&output.stdout).into_owned())
        };
        let metadata = cargo(&[
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])?;
        let metadata: Value = serde_json::from_str(&metadata).ok()?;
        let target = PathBuf::from(metadata["target_directory"].as_str()?);
        let mut args = vec!["test", "--no-run", "--message-format=json"];
        args.extend(unit_args.iter().map(String::as_str));
        let messages = cargo(&args)?;
        Some(Build::read(&root, &target, crates, &messages))
    }

    /// The inputs of each test binary: what was compiled, then what was read, as `observed` by executable; with no
    /// trace at all (`None`), by the signs in its sources.
    pub(super) fn record(
        &self,
        root: &Path,
        crates: &[Crate],
        observed: Option<&BTreeMap<PathBuf, Observed>>,
    ) -> BTreeMap<String, Recorded> {
        let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        self.tests
            .iter()
            .map(|binary| {
                let recorded = self.inputs_of(&root, crates, binary, observed);
                (binary.id.clone(), recorded)
            })
            .collect()
    }

    /// The files compiled into each crate's library, build script and programs, by `rust:<crate>`: a change of one
    /// of them is a change of that crate, whatever directory it lies in.
    pub(super) fn compiled(&self) -> BTreeMap<String, Recorded> {
        let mut by_crate = self.library.clone();
        for (owner, _, program) in &self.programs {
            by_crate.entry(owner.clone()).or_default().add(program);
        }
        // A library no other target links is built only as its own test.
        for binary in self.tests.iter().filter(|t| t.id == t.package) {
            by_crate
                .entry(binary.package.clone())
                .or_default()
                .add(&binary.sources);
        }
        by_crate
            .into_iter()
            .map(|(name, sources)| {
                let recorded = match sources.broken {
                    Some(why) => Err(why),
                    None => Ok(sources.files.into_iter().collect()),
                };
                (format!("rust:{name}"), recorded)
            })
            .collect()
    }

    fn inputs_of(
        &self,
        root: &Path,
        crates: &[Crate],
        binary: &TestBinary,
        observed: Option<&BTreeMap<PathBuf, Observed>>,
    ) -> Recorded {
        let mut linked = BTreeSet::from([binary.package.clone()]);
        if let Some(own) = crates.iter().find(|c| c.name == binary.package) {
            linked.extend(own.dev_deps.iter().cloned());
        }
        close(crates, &mut linked);
        let mut sources = binary.sources.clone();
        sources.add(&self.vendored);
        for name in &linked {
            if let Some(library) = self.library.get(name) {
                sources.add(library);
            }
        }
        let mut entries = BTreeSet::new();
        match observed {
            None => {
                if let Some(file) = sources.files.iter().find(|f| shows_a_sign(&root.join(f))) {
                    return Err(format!(
                        "no trace, and {file} may start programs, read files or open sockets"
                    ));
                }
            }
            Some(observed) => {
                // Both sides by their real names: a target directory may be reached through a link.
                let executable = resolved(&binary.executable);
                let seen = observed
                    .iter()
                    .find(|(path, _)| resolved(path) == executable)
                    .map(|(_, seen)| seen)
                    .ok_or("it did not run under the trace")?;
                if let Some(why) = &seen.unknown {
                    return Err(why.clone());
                }
                let target = resolved(&self.target);
                let tree = Tree {
                    root,
                    target: &target,
                };
                // The process table is the reader's own: followed from here it would name this program.
                let kept = |p: &&PathBuf| !p.starts_with("/proc");
                let paths: BTreeSet<PathBuf> = seen
                    .paths
                    .iter()
                    .filter(kept)
                    .map(|p| resolved(p))
                    .collect();
                let ran: Vec<PathBuf> = seen.started.iter().map(|p| resolved(p)).collect();
                // Also a copy of a program in another directory of the checkout or the build.
                let is = |p: &Path, built: &Path| {
                    p == built
                        || (p.file_name() == built.file_name()
                            && (p.starts_with(root) || p.starts_with(&target)))
                };
                let programs: Vec<(&String, PathBuf, &Sources)> = self
                    .programs
                    .iter()
                    .map(|(owner, built, program)| (owner, resolved(built), program))
                    .collect();
                let tests: Vec<PathBuf> =
                    self.tests.iter().map(|t| resolved(&t.executable)).collect();
                let installed = installed();
                // A program may be a copy of, or a link to, anything: it must be one of this build, or installed.
                let accounted = |started: &PathBuf| {
                    let p = resolved(started);
                    started == Path::new("/proc/self/exe")
                        || programs.iter().any(|(_, built, _)| is(&p, built))
                        || tests.contains(&p)
                        || (!p.starts_with(&target)
                            && !p.starts_with(root)
                            && installed.iter().any(|d| p.starts_with(d)))
                        || is_script(&p)
                };
                if let Some(stranger) = seen.started.iter().find(|p| !accounted(p)) {
                    return Err(format!(
                        "it starts {}, which cannot be traced to this build",
                        stranger.display()
                    ));
                }
                let beyond = seen
                    .git_beyond
                    .iter()
                    .find(|(dir, _)| resolved(dir).starts_with(root));
                if let Some((_, command)) = beyond {
                    return Err(format!(
                        "it runs git {command}, which sees more than a directory of the checkout"
                    ));
                }
                let mut started = BTreeSet::new();
                for (owner, built, program) in &programs {
                    if ran.iter().any(|p| is(p, built)) || paths.contains(built) {
                        started.insert((*owner).clone());
                        sources.add(program);
                    }
                }
                close(crates, &mut started);
                for name in &started {
                    if let Some(library) = self.library.get(name) {
                        sources.add(library);
                    }
                }
                linked.extend(started);
                let beyond_root = |p: &&PathBuf| !p.starts_with(root) && !p.starts_with(&target);
                let listed: Vec<PathBuf> = seen
                    .listed
                    .iter()
                    .filter(kept)
                    .map(|p| resolved(p))
                    .collect();
                if let Some(outside) = self.since.and_then(|since| {
                    let read = paths.iter().filter(beyond_root);
                    // What it started is judged above, as a program. What was not there on the program or library
                    // search path was looked for by the loader, which the run's environment answers.
                    let searched: Vec<PathBuf> = ["PATH", "LD_LIBRARY_PATH"]
                        .iter()
                        .filter_map(std::env::var_os)
                        .flat_map(|path| {
                            std::env::split_paths(&path)
                                .map(|d| resolved(&d))
                                .collect::<Vec<_>>()
                        })
                        .filter(|dir| !dir.as_os_str().is_empty())
                        .collect();
                    let program = |p: &Path| {
                        ran.iter().any(|r| r == p)
                            || !p.exists() && searched.iter().any(|dir| p.starts_with(dir))
                    };
                    let read = read.filter(|p| !program(p) && asks_the_machine(p, root, since));
                    let listed = listed.iter().filter(beyond_root);
                    let listed = listed.filter(|p| lists_the_machine(p, root, since));
                    read.chain(listed).next()
                }) {
                    return Err(format!(
                        "it reads {}, outside the project",
                        outside.display()
                    ));
                }
                entries.extend(seen.paths.iter().flat_map(|p| tree.named(p)));
                for dir in &seen.listed {
                    let dir = resolved(dir);
                    if dir.components().eq(root.components()) {
                        return Err("it lists the whole checkout".to_owned());
                    }
                    entries.extend(tree.entry(&dir).map(|d| format!("{d}/")));
                }
            }
        }
        if let Some(why) = sources.broken {
            return Err(why);
        }
        entries.extend(sources.files);
        entries.extend(linked.iter().map(|name| format!("rust:{name}")));
        Ok(entries.into_iter().collect())
    }
}

/// Adds every crate the named ones link.
fn close(crates: &[Crate], names: &mut BTreeSet<String>) {
    loop {
        let more: Vec<String> = crates
            .iter()
            .filter(|c| names.contains(&c.name))
            .flat_map(|c| &c.deps)
            .filter(|d| !names.contains(*d))
            .cloned()
            .collect();
        if more.is_empty() {
            return;
        }
        names.extend(more);
    }
}

/// Whether a Rust source may start a program, read a file at run time or open a socket; unreadable says yes.
fn shows_a_sign(file: &Path) -> bool {
    const SIGNS: [&str; 25] = [
        "Command::new",
        "process::",
        "CARGO_BIN_EXE_",
        "std::fs",
        "fs::",
        "File::",
        "OpenOptions",
        "read_dir",
        "read_link",
        "canonicalize",
        "metadata(",
        ".exists()",
        "try_exists",
        ".is_file()",
        ".is_dir()",
        "walkdir",
        "WalkDir",
        "glob(",
        "std::net",
        "tokio::net",
        "os::unix::net",
        "TcpStream",
        "TcpListener",
        "UdpSocket",
        "extern \"C\"",
    ];
    if file.extension().is_none_or(|x| x != "rs") {
        return false;
    }
    std::fs::read_to_string(file).map_or(true, |text| SIGNS.iter().any(|s| text.contains(s)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dependency_file_names_its_paths_with_escaped_spaces_and_no_comment() {
        let text = "/t/a.d: src/lib.rs src/with\\ space.rs\n\nsrc/lib.rs:\n# env-dep:X=a: b\n";
        assert_eq!(dep_paths(text), ["src/lib.rs", "src/with space.rs"]);
    }

    #[test]
    fn a_build_script_that_names_no_file_reads_its_whole_package() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-build-script-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root/a")).unwrap();
        std::fs::create_dir_all(dir.join("built/a-1/out")).unwrap();
        std::fs::write(dir.join("built/a-1/output"), "cargo:rustc-cfg=x\n").unwrap();
        let (root, target) = (dir.join("root"), dir.join("built"));
        let tree = Tree {
            root: &root,
            target: &target,
        };
        let read = tree.rerun_paths(&dir.join("built/a-1/out"), &root.join("a"));
        assert_eq!(read.files, BTreeSet::from(["a/".to_owned()]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    mod recorded {
        use super::*;
        use std::os::unix::fs::symlink;

        /// A checkout holding `data/real.txt`, its target directory `target` a link out of the project.
        fn checkout(label: &str) -> (PathBuf, PathBuf) {
            let dir = fgos_process::test_support::temp_dir().join(format!(
                "fgos-coding-inputs-unit-{label}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("root/data")).unwrap();
            std::fs::create_dir_all(dir.join("built/debug/deps")).unwrap();
            std::fs::write(dir.join("root/data/real.txt"), "x").unwrap();
            std::fs::write(dir.join("built/debug/deps/all-1"), "bin").unwrap();
            std::fs::write(dir.join("built/debug/tool"), "tool").unwrap();
            symlink(dir.join("built"), dir.join("target-link")).unwrap();
            let dir = std::fs::canonicalize(&dir).unwrap();
            (dir.join("root"), dir)
        }

        /// The record of one binary that did what `seen` says, its build spelled through the linked target.
        fn record(root: &Path, dir: &Path, seen: Observed) -> Recorded {
            record_since(root, dir, seen, None)
        }

        fn record_since(
            root: &Path,
            dir: &Path,
            seen: Observed,
            since: Option<SystemTime>,
        ) -> Recorded {
            let target = dir.join("target-link");
            let build = Build {
                tests: vec![TestBinary {
                    id: "a::all".to_owned(),
                    package: "a".to_owned(),
                    executable: target.join("debug/deps/all-1"),
                    sources: Sources::default(),
                }],
                library: BTreeMap::new(),
                programs: vec![(
                    "tool".to_owned(),
                    target.join("debug/tool"),
                    Sources::default(),
                )],
                target,
                vendored: Sources::default(),
                since,
            };
            let observed = BTreeMap::from([(dir.join("built/debug/deps/all-1"), seen)]);
            build
                .record(root, &[], Some(&observed))
                .remove("a::all")
                .unwrap()
        }

        fn started(path: PathBuf) -> Observed {
            Observed {
                started: BTreeSet::from([path.clone()]),
                paths: BTreeSet::from([path]),
                ..Observed::default()
            }
        }

        #[test]
        fn a_linked_target_directory_names_the_same_binaries_and_programs() {
            let (root, dir) = checkout("target");
            let list = record(&root, &dir, started(dir.join("built/debug/tool"))).unwrap();
            assert!(list.contains(&"rust:tool".to_owned()), "{list:?}");
        }

        #[test]
        fn a_started_program_of_the_target_that_this_build_does_not_have_is_unknown() {
            let (root, dir) = checkout("stranger");
            let got = record(&root, &dir, started(dir.join("built/debug/other")));
            assert!(got.is_err(), "{got:?}");
        }

        #[test]
        fn a_started_program_that_this_build_cannot_account_for_is_unknown() {
            let (root, dir) = checkout("copies");
            std::fs::create_dir_all(dir.join("elsewhere")).unwrap();
            std::fs::copy(dir.join("built/debug/tool"), dir.join("elsewhere/tool")).unwrap();
            std::fs::hard_link(dir.join("built/debug/tool"), dir.join("elsewhere/linked")).unwrap();
            std::fs::write(dir.join("elsewhere/script"), "#!/bin/sh\n").unwrap();
            // A link the test made and removed again, a copy and a hard link away from the build.
            for gone in [
                root.join("made-and-removed"),
                dir.join("elsewhere/tool"),
                dir.join("elsewhere/linked"),
            ] {
                let got = record(&root, &dir, started(gone.clone()));
                assert!(got.is_err(), "{}: {got:?}", gone.display());
            }
            for known in [
                PathBuf::from("/usr/bin/git"),
                PathBuf::from("/proc/self/exe"),
                dir.join("elsewhere/script"),
            ] {
                let got = record(&root, &dir, started(known.clone()));
                assert!(got.is_ok(), "{}: {got:?}", known.display());
            }
        }

        #[test]
        fn a_read_of_the_process_table_is_no_read_outside_the_project() {
            let (root, dir) = checkout("proc");
            let seen = Observed {
                paths: BTreeSet::from([PathBuf::from("/proc/self/exe")]),
                ..Observed::default()
            };
            let got = record_since(&root, &dir, seen, Some(SystemTime::now()));
            assert!(got.is_ok(), "{got:?}");
        }

        #[test]
        fn a_program_of_a_checkout_under_an_installed_directory_is_not_installed() {
            let (_, dir) = checkout("underopt");
            let root = Path::new("/opt/fgos-no-such-checkout");
            let got = record(root, &dir, started(root.join("renamed-tool")));
            assert!(got.is_err(), "{got:?}");
        }

        #[test]
        fn a_read_through_a_link_and_a_probed_missing_path_are_recorded_as_both() {
            let (root, dir) = checkout("link");
            symlink(root.join("data/real.txt"), root.join("data/link.txt")).unwrap();
            let seen = Observed {
                paths: BTreeSet::from([root.join("data/link.txt"), root.join("data/absent")]),
                ..Observed::default()
            };
            let list = record(&root, &dir, seen).unwrap();
            for entry in [
                "data/link.txt",
                "data/real.txt",
                "data/absent",
                "data/absent/",
            ] {
                assert!(list.contains(&entry.to_owned()), "{entry}: {list:?}");
            }
        }
    }

    #[test]
    fn a_source_that_asks_whether_a_file_is_there_shows_a_sign() {
        let file = fgos_process::test_support::temp_dir()
            .join(format!("fgos-coding-sign-{}.rs", std::process::id()));
        std::fs::write(
            &file,
            "fn f(p: &std::path::Path) { let _ = p.try_exists(); }",
        )
        .unwrap();
        assert!(shows_a_sign(&file));
        let _ = std::fs::remove_file(&file);
    }
}
