//! The host side of the cleanup rules: what the watcher detects (read-only) and the removal door the keeper's
//! cleanup rules act through. Delivered worktrees and merged local branches are removed; a never-delivered
//! worktree or unmerged branch idle past `cleanup.ttlDays`, a merged remote branch and a stranded timer unit are
//! only reported (the daily digest). Nothing here deletes a remote branch or an undelivered ref.
use super::{
    config_value, live_session_clones, now_secs, read_json, run_worktree_words, state_dir,
    worktree_is_idle_and_unheld, worktree_last_activity, write_json, HostPortfolio,
    SWEEP_IDLE_FLOOR_SECS,
};
use fgos_git::{GitDriver, Oid, RepoHandle, TrunkFact};
use fgos_supervision::queue::{
    BRANCH_MERGED_KIND, BRANCH_REMOTE_KIND, BRANCH_UNMERGED_KIND, TIMER_LEFTOVER_KIND,
    WORKTREE_ABANDONED_KIND, WORKTREE_DELIVERED_KIND,
};
use fgos_supervision::watcher::CleanupFinding;
use fgos_supervision::{keep, portfolio};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// One scan judges every branch with a few git calls; the stable ids make a repeat free, so the scan is
/// throttled instead of running on every pulse.
const SCAN_EVERY_SECS: i64 = 900;

/// The removal door for the keeper's cleanup rules: `fgos worktree remove` in process, from the main checkout.
pub(super) struct HostCleanup {
    pub(super) main: PathBuf,
}

impl HostCleanup {
    fn trunk(&self) -> Result<String, String> {
        let (driver, repo) = GitDriver::open_at(&self.main)
            .map_err(|e| e.cause)?
            .ok_or("not a repository")?;
        match driver.resolve_trunk(&repo, None).map_err(|e| e.cause)? {
            TrunkFact::Known { trunk, .. } => Ok(trunk.as_str().to_owned()),
            TrunkFact::Unknown(_) => Err("trunk-unknown".to_owned()),
        }
    }
}

impl keep::Cleanup for HostCleanup {
    fn remove_worktree(&self, path: &str) -> Result<(), String> {
        let trunk = self.trunk()?;
        run_worktree_words(
            &self.main,
            &[
                "worktree",
                "remove",
                path,
                "--delivered-to",
                &trunk,
                "--discard-ignored",
                "--json",
            ],
        )
    }

    fn delete_branch(&self, name: &str) -> Result<(), String> {
        let trunk = self.trunk()?;
        run_worktree_words(
            &self.main,
            &[
                "worktree",
                "remove",
                "--branch",
                name,
                "--delivered-to",
                &trunk,
                "--json",
            ],
        )
    }
}

fn finding(kind: &'static str, subject: &str, tip: &str, reason: String) -> CleanupFinding {
    CleanupFinding {
        kind,
        subject: subject.to_owned(),
        tip: tip.to_owned(),
        reason,
    }
}

/// Every cleanup finding of this machine's project, judged read-only. Throttled to one scan per
/// [`SCAN_EVERY_SECS`]; a scan that cannot read git still reports the stranded timer units.
pub(super) fn findings(root: &Path) -> Result<Vec<CleanupFinding>, String> {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let dir = state_dir(&main, "watcher");
    let now = now_secs();
    if read_json(&dir.join("cleanup-scan.json"))
        .and_then(|v| v["at"].as_i64())
        .is_some_and(|at| now - at < SCAN_EVERY_SECS)
    {
        return Ok(Vec::new());
    }
    write_json(&dir, "cleanup-scan.json", &serde_json::json!({ "at": now }))?;
    let mut found = timer_findings();
    found.extend(git_findings(&main)?);
    Ok(found)
}

/// A fgOS timer unit (of the pulse or a retired timer) whose project or binary is gone: nothing can turn it off.
fn timer_findings() -> Vec<CleanupFinding> {
    let Some(env) = crate::wiring::scheduler::timer_env() else {
        return Vec::new();
    };
    fgos_distribution::timer::stranded_units(&env)
        .into_iter()
        .map(|u| {
            let reason = format!("{} unit with {} gone", u.id, u.missing);
            finding(TIMER_LEFTOVER_KIND, &u.stem, "unit", reason)
        })
        .collect()
}

fn git_findings(main: &Path) -> Result<Vec<CleanupFinding>, String> {
    let Some((driver, repo)) = GitDriver::open_at(main).map_err(|e| e.cause)? else {
        return Ok(Vec::new());
    };
    let TrunkFact::Known { trunk, .. } = driver.resolve_trunk(&repo, None).map_err(|e| e.cause)?
    else {
        return Ok(Vec::new());
    };
    let Some(trunk_tip) = driver
        .resolve_commit_ref(&repo, trunk.as_str())
        .map_err(|e| e.cause)?
    else {
        return Ok(Vec::new());
    };
    let delivered = |tip: &Oid| driver.ancestry(&repo, tip, &trunk_tip).unwrap_or(false);
    let ttl_days = config_value(main, "cleanup.ttlDays")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let held = held_names(main);
    let mut out = Vec::new();
    let checked_out =
        worktree_findings(main, &driver, &repo, &delivered, ttl_days, &held, &mut out)?;
    branch_findings(
        &driver,
        &repo,
        trunk.as_str(),
        &trunk_tip,
        &delivered,
        ttl_days,
        &held,
        &checked_out,
        &mut out,
    );
    Ok(out)
}

/// The worktree findings; answers the branches some worktree has checked out (never offered as branch findings).
fn worktree_findings(
    main: &Path,
    driver: &GitDriver,
    repo: &RepoHandle,
    delivered: &dyn Fn(&Oid) -> bool,
    ttl_days: u64,
    held: &[String],
    out: &mut Vec<CleanupFinding>,
) -> Result<Vec<String>, String> {
    let name = main
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let holder = main.parent().map(|p| p.join(format!("{name}-worktrees")));
    let holder = holder.map(|h| std::fs::canonicalize(&h).unwrap_or(h));
    let leaf_days = config_value(main, "cleanup.leafTtlDays")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let floor = Duration::from_secs(SWEEP_IDLE_FLOOR_SECS.max(leaf_days * 86_400));
    let abandoned_after = Duration::from_secs(ttl_days * 86_400);
    let live = live_session_clones();
    let now = SystemTime::now();
    let mut checked_out = Vec::new();
    let listing = driver
        .list_worktrees(repo, None, 4096)
        .map_err(|e| e.cause)?;
    for wt in listing.entries {
        let branch = wt.branch.as_ref().map(|b| b.as_str().to_owned());
        checked_out.extend(branch.clone());
        let (Some(tip), Ok(text)) = (wt.head.as_ref(), String::from_utf8(wt.path.clone())) else {
            continue;
        };
        let path = PathBuf::from(&text);
        let canonical = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        let kept_apart = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_none_or(|n| n.starts_with("release-check-"));
        if wt.bare || kept_apart || holder.is_none() || canonical.parent() != holder.as_deref() {
            continue;
        }
        let last = worktree_last_activity(&path);
        if delivered(tip) {
            if worktree_is_idle_and_unheld(last, now, floor, &canonical, &live) {
                let reason = format!("delivered to trunk (tip {})", short(tip));
                out.push(finding(
                    WORKTREE_DELIVERED_KIND,
                    &text,
                    tip.as_str(),
                    reason,
                ));
            }
        } else if ttl_days > 0
            && worktree_is_idle_and_unheld(last, now, abandoned_after, &canonical, &live)
            && !is_held(
                held,
                &[path.file_name().and_then(|n| n.to_str()), branch.as_deref()],
            )
        {
            let reason = format!(
                "idle for over {ttl_days} days and never delivered (branch {})",
                branch.as_deref().unwrap_or("detached")
            );
            out.push(finding(
                WORKTREE_ABANDONED_KIND,
                &text,
                tip.as_str(),
                reason,
            ));
        }
    }
    Ok(checked_out)
}

#[allow(clippy::too_many_arguments)]
fn branch_findings(
    driver: &GitDriver,
    repo: &RepoHandle,
    trunk: &str,
    trunk_tip: &Oid,
    delivered: &dyn Fn(&Oid) -> bool,
    ttl_days: u64,
    held: &[String],
    checked_out: &[String],
    out: &mut Vec<CleanupFinding>,
) {
    let now = now_secs();
    for full in driver
        .list_branches(repo, "refs/heads/")
        .unwrap_or_default()
    {
        let Some(name) = full.strip_prefix("refs/heads/") else {
            continue;
        };
        if full == trunk || checked_out.contains(&full) {
            continue;
        }
        let Ok(Some(tip)) = driver.resolve_commit_ref(repo, &full) else {
            continue;
        };
        if tip == *trunk_tip {
            continue;
        }
        if delivered(&tip) {
            let reason = format!("merged into trunk (tip {})", short(&tip));
            out.push(finding(BRANCH_MERGED_KIND, name, tip.as_str(), reason));
        } else if ttl_days > 0
            && !is_held(held, &[Some(name)])
            && driver
                .commit_time(repo, &tip)
                .is_ok_and(|t| now - t >= ttl_days as i64 * 86_400)
        {
            let reason = format!("never merged and idle for over {ttl_days} days");
            out.push(finding(BRANCH_UNMERGED_KIND, name, tip.as_str(), reason));
        }
    }
    let remote = "refs/remotes/origin/";
    for full in driver.list_branches(repo, remote).unwrap_or_default() {
        let Some(name) = full.strip_prefix(remote).filter(|n| *n != "HEAD") else {
            continue;
        };
        if trunk.ends_with(&format!("/{name}")) {
            continue;
        }
        let Ok(Some(tip)) = driver.resolve_commit_ref(repo, &full) else {
            continue;
        };
        if tip != *trunk_tip && delivered(&tip) {
            let reason =
                format!("origin/{name} is merged into trunk; delete it by hand if unwanted");
            out.push(finding(
                BRANCH_REMOTE_KIND,
                &format!("origin/{name}"),
                tip.as_str(),
                reason,
            ));
        }
    }
}

fn short(tip: &Oid) -> &str {
    &tip.as_str()[..tip.as_str().len().min(10)]
}

/// The plan and discussion names a held claim or an unfinished plan carries: a worktree or branch whose name holds
/// one of them (or the reverse) is not abandoned.
fn held_names(main: &Path) -> Vec<String> {
    let mut names: Vec<String> = super::super::backlog_host::view(main, "supervision-cleanup")
        .map(|view| {
            view.artifacts
                .into_iter()
                .filter(|(_, a)| a.claim.is_some())
                .map(|(address, _)| address)
                .collect()
        })
        .unwrap_or_default();
    if let Ok((plans, _)) = (HostPortfolio {
        root: main.to_path_buf(),
    })
    .read_with_refusals()
    {
        names.extend(
            plans
                .into_iter()
                .filter(|p: &portfolio::Plan| p.status != "done" && p.status != "withdrawn")
                .map(|p| p.dir),
        );
    }
    names
        .into_iter()
        .map(|n| {
            let n = n.split_once(':').map_or(n.as_str(), |(_, rest)| rest);
            n.split('#').next().unwrap_or(n).to_owned()
        })
        .filter(|n| n.len() >= 4)
        .collect()
}

fn is_held(held: &[String], candidates: &[Option<&str>]) -> bool {
    candidates.iter().flatten().any(|c| {
        held.iter()
            .any(|h| c.contains(h.as_str()) || (c.len() >= 4 && h.contains(c)))
    })
}
