//! The conditions port: which open waits are met, and who queues at this machine's heavy steps.
//!
//! `on-main`: the awaited item is done in the record. `released`: it is done, and the release this project runs on
//! this machine was built from a revision that contains the merge its plan landed with. Only a wait of an item this
//! machine holds, or none does, is judged here. The heavy steps are the release gate and the land, each in its own
//! order.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use fgos_git::{GitDriver, Inspect, Oid, ReadObject, RepoHandle, TrunkFact, WalkBounds};
use fgos_holder_lock::{HoldersList, Resource};
use fgos_supervision::allocator::ports::{Conditions, PortError};
use fgos_supervision::allocator::snapshot::{HeavyQueue, Judged};
use fgos_supervision::ledger::{Condition, Wait};

pub const RELEASE_GATE: &str = "release-gate";
pub const LAND: &str = "land";

/// How many commits of the trunk are read, newest first, to find where a plan landed.
const MAX_WALKED: usize = 5_000;
const PAGE: usize = 256;

/// The revision the release a project runs was built from, in a repository that holds it.
pub struct Release {
    driver: GitDriver,
    repo: RepoHandle,
    revision: Oid,
}

impl Release {
    /// `None` when `released` cannot be measured for the project at `main`: no usable release, one that names no
    /// source, or a source that is not this project's.
    pub fn of(main: &Path, releases: &Path) -> Option<Release> {
        let host = fgos_host_runtime::activation::activated_host_bin(main, releases)?;
        let manifest = std::fs::read(host.parent()?.parent()?.join("manifest.json")).ok()?;
        let manifest: serde_json::Value = serde_json::from_slice(&manifest).ok()?;
        let (driver, repo) = GitDriver::open_at(main).ok()??;
        let revision =
            Oid::parse(manifest["sourceRevision"].as_str()?, repo.object_format()).ok()?;
        // A commit this repository does not hold answers an error: the release was built from another one.
        driver.ancestry(&repo, &revision, &revision).ok()?;
        Some(Release {
            driver,
            repo,
            revision,
        })
    }

    /// Whether the newest land of a branch `is_awaited` names is in the release.
    fn contains_land(&self, is_awaited: &dyn Fn(&str) -> bool) -> Result<bool, String> {
        let cause = |e: fgos_git::OperationError| e.cause;
        let TrunkFact::Known { trunk, .. } =
            self.driver.resolve_trunk(&self.repo, None).map_err(cause)?
        else {
            return Err("the trunk is unknown".to_owned());
        };
        let tip = self
            .driver
            .resolve_commit_ref(&self.repo, trunk.as_str())
            .map_err(cause)?
            .ok_or("the trunk names no commit")?;
        let mut cursor = None;
        let mut walked = 0;
        while walked < MAX_WALKED {
            let page = self
                .driver
                .walk_commits(
                    &self.repo,
                    std::slice::from_ref(&tip),
                    &[],
                    cursor,
                    WalkBounds {
                        max_commits: PAGE,
                        max_bytes: 4 * 1024 * 1024,
                    },
                )
                .map_err(cause)?;
            walked += page.commits.len();
            let ids: Vec<Oid> = page.commits.iter().map(|c| c.oid.clone()).collect();
            let objects = self
                .driver
                .read_objects(&self.repo, &ids, 8 * 1024 * 1024)
                .map_err(cause)?;
            for (id, object) in ids.iter().zip(objects) {
                let ReadObject::Present { bytes, .. } = object else {
                    continue;
                };
                if landed_branch(&bytes).is_some_and(is_awaited) {
                    return self
                        .driver
                        .ancestry(&self.repo, id, &self.revision)
                        .map_err(cause);
                }
            }
            match page.next_cursor {
                Some(next) if !page.complete => cursor = Some(next),
                _ => break,
            }
        }
        Ok(false)
    }
}

/// The branch a commit object landed, when its subject is the land's own (`land <branch>`).
fn landed_branch(commit: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(commit).ok()?;
    let subject = text.split_once("\n\n")?.1.lines().next()?;
    let branch = subject.strip_prefix("land ")?.trim();
    (!branch.is_empty() && !branch.contains(' ')).then_some(branch)
}

/// The branch a land's command line names; a paths land names none.
fn land_argument(cmdline: &str) -> Option<&str> {
    let mut words = cmdline.split_whitespace();
    words.find(|word| *word == "land")?;
    words.next().filter(|word| !word.starts_with('-'))
}

/// The branches of the lands holding a merge slot of the main checkout `main`.
fn landing_branches(main: &Path, state: &Path) -> Vec<String> {
    let mut slots: Vec<PathBuf> = std::fs::read_dir(main.join(".fgos/locks"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("merge-slot--") && name.ends_with(".lock")
        })
        .collect();
    slots.sort();
    let mut branches: Vec<String> = Vec::new();
    for slot in slots {
        let Ok(HoldersList::List(tuples)) =
            fgos_holder_lock::holders(&Resource::new("merge-slot", slot))
        else {
            continue;
        };
        for holder in fgos_holder_lock::origin::describe(tuples, "merge-slot", state) {
            if let Some(branch) = land_argument(&holder.cmdline) {
                if !branches.iter().any(|b| b == branch) {
                    branches.push(branch.to_owned());
                }
            }
        }
    }
    branches
}

/// Who queues at the heavy steps of this machine, in items, the one inside first. `gate_roles` is the gate's queue;
/// `items_of_role` and `items_of_branch` name the items a head or a branch works for.
pub fn heavy_queues(
    machine: &str,
    main: &Path,
    state: &Path,
    gate_roles: &[String],
    items_of_role: &dyn Fn(&str) -> Vec<String>,
    items_of_branch: &dyn Fn(&str) -> Vec<String>,
) -> Vec<HeavyQueue> {
    let queue = |step: &str, holders: Vec<Vec<String>>| {
        let mut seen = HashSet::new();
        // One place in the queue per head or land: its first item stands for it.
        let items: Vec<String> = holders
            .into_iter()
            .filter_map(|items| items.into_iter().next())
            .filter(|item| seen.insert(item.clone()))
            .collect();
        (!items.is_empty()).then(|| HeavyQueue {
            machine: machine.to_owned(),
            step: step.to_owned(),
            items,
        })
    };
    let gate = gate_roles.iter().map(|role| items_of_role(role)).collect();
    let land = landing_branches(main, state)
        .iter()
        .map(|branch| items_of_branch(branch))
        .collect();
    [queue(RELEASE_GATE, gate), queue(LAND, land)]
        .into_iter()
        .flatten()
        .collect()
}

/// What the waits are judged against.
pub struct Trunk<'a> {
    /// Whether the record has the item done.
    pub done: &'a dyn Fn(&str) -> bool,
    /// Whether another machine holds the waiting item.
    pub held_elsewhere: &'a dyn Fn(&str) -> bool,
    /// Whether a branch is one a plan of the item lands.
    pub lands: &'a dyn Fn(&str, &str) -> bool,
    pub release: Option<Release>,
    pub heavy_queues: Vec<HeavyQueue>,
}

impl Conditions for Trunk<'_> {
    fn judge(&self, waits: &[Wait]) -> Result<Judged, PortError> {
        let mut met = BTreeSet::new();
        for wait in waits {
            if (self.held_elsewhere)(&wait.item) || !(self.done)(&wait.on) {
                continue;
            }
            let holds = match (wait.condition, &self.release) {
                (Condition::OnMain, _) => true,
                (Condition::Released, Some(release)) => release
                    .contains_land(&|branch| (self.lands)(&wait.on, branch))
                    .map_err(|detail| PortError {
                        port: "conditions",
                        detail,
                    })?,
                (Condition::Released, None) => false,
            };
            if holds {
                met.insert(wait.wait.clone());
            }
        }
        Ok(Judged {
            met_waits: met,
            heavy_queues: self.heavy_queues.clone(),
        })
    }
}
