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
        for line in text.lines() {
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
                let seen = observed
                    .get(&binary.executable)
                    .ok_or("it did not run under the trace")?;
                if let Some(why) = &seen.unknown {
                    return Err(why.clone());
                }
                let tree = Tree {
                    root,
                    target: &self.target,
                };
                let mut started = BTreeSet::new();
                for (owner, executable, program) in &self.programs {
                    // Also a copy of the program in another directory of the checkout or the build.
                    let ran = seen.started.iter().any(|p| {
                        p == executable
                            || (p.file_name() == executable.file_name()
                                && (p.starts_with(root) || p.starts_with(&self.target)))
                    });
                    if ran || seen.paths.contains(executable) {
                        started.insert(owner.clone());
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
                entries.extend(seen.paths.iter().filter_map(|p| tree.entry(p)));
                for dir in &seen.listed {
                    if dir.components().eq(root.components()) {
                        return Err("it lists the whole checkout".to_owned());
                    }
                    entries.extend(tree.entry(dir).map(|d| format!("{d}/")));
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
    const SIGNS: [&str; 24] = [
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
}
