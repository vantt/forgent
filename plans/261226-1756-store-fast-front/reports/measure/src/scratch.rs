//! The scratch repository: a clone of nothing but the event refs and the legacy ref of the repository this
//! project sits in, with one commit that names the legacy ref and one that does not.

use crate::Res;
use fgos_event_store::{
    cursor::Cursor,
    layout::{Layout, StreamId},
    read::{read, ReadRequest, ReadResult},
};
use fgos_git::{GitDriver, RepoHandle, ResolveRepo};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// A clone id that is not this machine's: with the real one a checkpointed read finds no receipts here and walks
/// from zero without saying so.
pub const ORIGIN: &str = "000000000000000000000000000000aa";

pub struct Scratch {
    pub root: PathBuf,
    pub machine: String,
    with_commit: String,
    without_commit: String,
}

/// An open view of a scratch directory, used by the parent and by the read processes.
pub struct Repo {
    pub driver: GitDriver,
    pub handle: RepoHandle,
    pub layout: Layout,
}

pub fn git(dir: &Path, args: &[&str]) -> Res<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=measure",
            "-c",
            "user.email=measure@localhost",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(format!("git {args:?}: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(out.stdout)
}

fn text(bytes: Vec<u8>) -> Res<String> {
    Ok(String::from_utf8(bytes)?.trim().to_owned())
}

impl Scratch {
    pub fn create() -> Res<Self> {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let source = text(git(
            here,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )?)?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        // On a disk, not the system temporary directory: that is memory here, where a sync costs nothing.
        let base = std::env::var_os("STORE_MEASURE_DIR")
            .map_or_else(|| here.join("scratch"), PathBuf::from);
        std::fs::create_dir_all(&base)?;
        sweep_stopped_runs(&base)?;
        let root = base.join(format!("store-measure-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&root)?;
        let repo = root.join("repo");
        std::fs::create_dir(&repo)?;
        git(&repo, &["init", "--quiet"])?;
        git(
            &repo,
            &[
                "fetch",
                "--quiet",
                "--no-tags",
                &source,
                "+refs/fgos/events/*:refs/fgos/events/*",
                "+refs/fgos/remotes/origin/events/*:refs/fgos/remotes/origin/events/*",
                "+refs/fgos/legacy:refs/fgos/legacy",
            ],
        )?;
        git(
            &repo,
            &["commit", "--quiet", "--allow-empty", "-m", "without"],
        )?;
        let without_commit = text(git(&repo, &["rev-parse", "HEAD"])?)?;
        let fence = git(here, &["--git-dir", &source, "show", "HEAD:.fgos/events"])?;
        std::fs::create_dir(repo.join(".fgos"))?;
        std::fs::write(repo.join(".fgos/events"), fence)?;
        git(&repo, &["add", "-f", ".fgos/events"])?;
        git(&repo, &["commit", "--quiet", "-m", "with"])?;
        let with_commit = text(git(&repo, &["rev-parse", "HEAD"])?)?;
        // The machine whose own refs the source holds.
        let refs = text(git(
            &repo,
            &[
                "for-each-ref",
                "--format=%(refname:lstrip=3)",
                "refs/fgos/events",
            ],
        )?)?;
        let machine = refs
            .lines()
            .next()
            .ok_or("the source holds no event ref of its own")?
            .to_owned();
        Ok(Self {
            root,
            machine,
            with_commit,
            without_commit,
        })
    }

    pub fn repo_dir(&self) -> PathBuf {
        self.root.join("repo")
    }

    /// Put HEAD of the scratch main checkout on the commit with or without the legacy fence.
    pub fn head(&self, legacy: bool) -> Res<()> {
        let commit = if legacy {
            &self.with_commit
        } else {
            &self.without_commit
        };
        git(
            &self.repo_dir(),
            &["checkout", "--quiet", "--detach", commit],
        )?;
        Ok(())
    }

    pub fn dir(&self, name: &str) -> Res<PathBuf> {
        let dir = self.root.join(name);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }
}

/// A run that was stopped never removed its copy of the real events: remove those whose process is gone.
fn sweep_stopped_runs(base: &Path) -> Res<()> {
    for entry in std::fs::read_dir(base)? {
        let entry = entry?;
        let name = entry.file_name();
        let pid = name
            .to_str()
            .and_then(|n| n.strip_prefix("store-measure-"))
            .and_then(|n| n.split('-').next())
            .and_then(|n| n.parse::<u32>().ok());
        if pid.is_some_and(|pid| !Path::new(&format!("/proc/{pid}")).exists()) {
            std::fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Only the directory this run created.
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Repo {
    pub fn open(root: &Path) -> Res<Self> {
        let common = root.join("repo/.git").canonicalize()?;
        let driver = GitDriver::new(&root.join("state")).map_err(|e| format!("{e:?}"))?;
        let handle = match driver
            .resolve_repo(&common, &common)
            .map_err(|e| format!("{e:?}"))?
        {
            ResolveRepo::Repository(handle) => handle,
            ResolveRepo::NotARepository => return Err("not a repository".into()),
        };
        let layout = Layout::from_common_dir(Some(&common))?;
        Ok(Self {
            driver,
            handle,
            layout,
        })
    }

    pub fn request<'a>(
        &'a self,
        machine: &'a str,
        streams: &'a [StreamId],
        cursor: &'a Cursor,
    ) -> ReadRequest<'a> {
        ReadRequest {
            machine,
            layout: &self.layout,
            origin: ORIGIN,
            streams,
            cursor,
            folded: &[],
            project: true,
        }
    }

    /// The crate's whole read from zero.
    pub fn read(&self, machine: &str, stream: &str) -> Res<ReadResult> {
        let streams = [StreamId::parse(stream)?];
        let cursor = Cursor::default();
        let result = read(
            &self.driver,
            &self.handle,
            self.request(machine, &streams, &cursor),
        )?;
        if !result.skipped_mirrors.is_empty() {
            return Err(format!("skipped mirrors: {:?}", result.skipped_mirrors).into());
        }
        Ok(result)
    }
}
