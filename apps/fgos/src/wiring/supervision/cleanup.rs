//! The host side of the cleanup rules: what the watcher detects (read-only) and the removal door the keeper's
//! cleanup rules act through. A delivered worktree is removed once idle past `cleanup.ttlDays`, a merged local
//! branch no worktree has checked out at once; a never-delivered worktree or unmerged branch idle past the same
//! days, a merged remote branch and a stranded timer unit are only reported (the daily digest). Nothing here deletes a remote branch or an undelivered ref.
//! A worktree or branch a held claim or an unfinished plan names is neither offered nor removed.
use super::{
    config_value, live_session_clones, now_secs, read_json, run_worktree_verb, state_dir,
    worktree_is_idle_and_unheld, worktree_last_activity, worktree_removal_refusal_code, write_json,
    DoorRecord, HostPortfolio, SWEEP_IDLE_FLOOR_SECS,
};
use fgos_git::{GitDriver, Ignored, Oid, RepoHandle, Submodules, TrunkFact, Untracked};
use fgos_supervision::keep::Kept;
use fgos_supervision::portfolio::ArtifactRecord;
use fgos_supervision::queue::{
    BRANCH_MERGED_KIND, BRANCH_REMOTE_KIND, BRANCH_UNMERGED_KIND, TIMER_LEFTOVER_KIND,
    WORKTREE_ABANDONED_KIND, WORKTREE_DELIVERED_KIND,
};
use fgos_supervision::watcher::CleanupFinding;
use fgos_supervision::{keep, portfolio};
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// One scan judges every branch with a few git calls; the stable ids make a repeat free, so the scan is
/// throttled instead of running on every pulse.
const SCAN_EVERY_SECS: i64 = 900;
/// The scan's own file under the watcher state: when it last ran and what it named as left alone.
const SCAN_FILE: &str = "cleanup-scan.json";
/// What keeps everything while the hold list cannot be read.
const HOLDS_UNREADABLE: &str = "holds-unreadable";
/// What keeps everything while the machine's sessions cannot be read.
const SESSIONS_UNREADABLE: &str = "sessions-unreadable";

/// The removal door for the keeper's cleanup rules: `fgos worktree remove` in process, from the main checkout.
pub(super) struct HostCleanup {
    main: PathBuf,
    holds: Holds,
}

type HoldRead<'a> = &'a dyn Fn() -> Result<Vec<String>, String>;

/// The hold list of one keeper run, built at the first cleanup event that asks for it, so any number of kept
/// items costs one build.
#[derive(Default)]
struct Holds(OnceCell<Option<Vec<String>>>);

impl Holds {
    /// Whether no hold names one of `candidates`: by the run's list first, then, for an item that list calls free,
    /// by `again`, read right before the removal. A hold list that cannot be read counts as held.
    fn unheld(
        &self,
        candidates: &[Option<&str>],
        code: &str,
        all: HoldRead,
        again: HoldRead,
    ) -> Result<(), String> {
        let judge = |held: Option<&[String]>| match held {
            None => Err(HOLDS_UNREADABLE.to_owned()),
            Some(held) if is_held(held, candidates) => Err(code.to_owned()),
            Some(_) => Ok(()),
        };
        judge(self.0.get_or_init(|| all().ok()).as_deref())?;
        judge(again().ok().as_deref())
    }
}

impl HostCleanup {
    pub(super) fn new(main: PathBuf) -> Self {
        Self {
            main,
            holds: Holds::default(),
        }
    }

    fn trunk(&self) -> Result<String, String> {
        let (driver, repo) = GitDriver::open_at(&self.main)
            .map_err(|e| e.cause)?
            .ok_or("not-a-repository")?;
        match driver.resolve_trunk(&repo, None).map_err(|e| e.cause)? {
            TrunkFact::Known { trunk, .. } => Ok(trunk.as_str().to_owned()),
            TrunkFact::Unknown(_) => Err("trunk-unknown".to_owned()),
        }
    }

    /// Asks again at removal, since an event raised earlier stays open: whether a hold now names one of
    /// `candidates`.
    fn unheld(&self, candidates: &[Option<&str>], code: &str) -> Result<(), String> {
        self.holds
            .unheld(candidates, code, &|| held_names(&self.main), &|| {
                recorded_holds(&self.main)
            })
    }

    /// Whether git answers that there is no local branch `name` any more.
    fn branch_gone(&self, name: &str) -> bool {
        GitDriver::open_at(&self.main)
            .ok()
            .flatten()
            .is_some_and(|(driver, repo)| {
                matches!(
                    driver.resolve_commit_ref(&repo, &format!("refs/heads/{name}")),
                    Ok(None)
                )
            })
    }

    /// The branch the worktree at `path` has checked out.
    fn branch_of(&self, path: &str) -> Result<Option<String>, String> {
        let Some((driver, repo)) = GitDriver::open_at(&self.main).map_err(|e| e.cause)? else {
            return Ok(None);
        };
        let listing = driver
            .list_worktrees(&repo, None, 4096)
            .map_err(|e| e.cause)?;
        Ok(listing
            .entries
            .into_iter()
            .find(|wt| wt.path == path.as_bytes())
            .and_then(|wt| wt.branch.map(|b| b.as_str().to_owned())))
    }

    fn remove(&self, words: &[&str]) -> Result<(), String> {
        run_worktree_verb(&self.main, words).map_err(|r| worktree_removal_refusal_code(&r))
    }
}

impl keep::Cleanup for HostCleanup {
    fn free_worktree(&self, path: &str) -> Result<(), String> {
        if std::fs::symlink_metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            return Err(keep::NOTHING_LEFT.to_owned());
        }
        let branch = self.branch_of(path)?;
        let name = Path::new(path).file_name().and_then(|n| n.to_str());
        self.unheld(&[name, branch.as_deref()], "worktree-held")?;
        let trunk = self.trunk()?;
        // Asked again right before the door: a refused event stays open, and the worktree may be in use since.
        let live = live_session_clones().ok_or(SESSIONS_UNREADABLE)?;
        let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
        let ttl_days = ttl_days(&self.main);
        let last = worktree_last_activity(Path::new(path));
        let now = SystemTime::now();
        if ttl_days == 0
            || !worktree_is_idle_and_unheld(last, now, idle_floor(ttl_days), &canonical, &live)
        {
            return Err("worktree-not-idle".to_owned());
        }
        self.remove(&[
            "worktree",
            "remove",
            path,
            "--delivered-to",
            &trunk,
            "--discard-ignored",
            "--json",
        ])
    }

    fn delete_branch(&self, name: &str) -> Result<(), String> {
        if self.branch_gone(name) {
            return Err(keep::NOTHING_LEFT.to_owned());
        }
        self.unheld(&[Some(name)], "branch-held")?;
        live_session_clones().ok_or(SESSIONS_UNREADABLE)?;
        let trunk = self.trunk()?;
        self.remove(&[
            "worktree",
            "remove",
            "--branch",
            name,
            "--delivered-to",
            &trunk,
            "--json",
        ])
    }
}

/// `cleanup.ttlDays`; 0, also when it cannot be read, removes nothing by age.
fn ttl_days(main: &Path) -> u64 {
    config_value(main, "cleanup.ttlDays")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
}

/// How long a delivered worktree must have been idle to be removed.
fn idle_floor(ttl_days: u64) -> Duration {
    Duration::from_secs((ttl_days * 86_400).max(SWEEP_IDLE_FLOOR_SECS))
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
    let last = read_json(&dir.join(SCAN_FILE)).unwrap_or_default();
    if last["at"]
        .as_i64()
        .is_some_and(|at| now - at < SCAN_EVERY_SECS)
    {
        return Ok(Vec::new());
    }
    // The time is written first, so a scan that fails is not repeated on every pulse; it keeps the last answer.
    write_json(&dir, SCAN_FILE, &json!({ "at": now, "kept": last["kept"] }))?;
    let mut found = timer_findings();
    let mut kept = Vec::new();
    found.extend(git_findings(&main, &mut kept)?);
    let kept: Vec<Value> = kept
        .into_iter()
        .map(|k: Kept| json!({ "subject": k.subject, "code": k.code }))
        .collect();
    write_json(&dir, SCAN_FILE, &json!({ "at": now, "kept": kept }))?;
    Ok(found)
}

/// What the last scan of `main` named as left alone. An entry whose directory is gone since is dropped.
pub(super) fn scanned_kept(main: &Path) -> Vec<Kept> {
    let scan = read_json(&state_dir(main, "watcher").join(SCAN_FILE)).unwrap_or_default();
    scan["kept"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|k| {
            Some(Kept {
                subject: k["subject"].as_str()?.to_owned(),
                code: k["code"].as_str()?.to_owned(),
            })
        })
        .filter(|k| !Path::new(&k.subject).is_absolute() || Path::new(&k.subject).exists())
        .collect()
}

/// A fgOS timer unit (of the pulse or a retired timer) whose project or binary is gone: nothing can turn it off.
fn timer_findings() -> Vec<CleanupFinding> {
    let Some(env) = fgos_distribution::timer::TimerEnv::system() else {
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

fn git_findings(main: &Path, kept: &mut Vec<Kept>) -> Result<Vec<CleanupFinding>, String> {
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
    // A worktree is also delivered when its tree is on the trunk (a squash land): the removal door's own proof.
    let delivered_worktree = |tip: &Oid| {
        driver
            .delivery_by_ancestry_or_content(&repo, tip, &trunk_tip)
            .is_ok()
    };
    let ttl_days = ttl_days(main);
    let mut held = held_names(main).ok();
    let mut unreadable = held.is_none().then_some(HOLDS_UNREADABLE);
    let live = live_session_clones().unwrap_or_else(|| {
        held = None;
        unreadable = Some(SESSIONS_UNREADABLE);
        Vec::new()
    });
    kept.extend(unreadable.map(|code| Kept {
        subject: "cleanup".to_owned(),
        code: code.to_owned(),
    }));
    let held = held.as_deref();
    let mut out = Vec::new();
    let checked_out = worktree_findings(
        main,
        &driver,
        &repo,
        &delivered_worktree,
        ttl_days,
        held,
        &live,
        &mut out,
        kept,
    )?;
    branch_findings(
        &driver,
        &repo,
        trunk.as_str(),
        &trunk_tip,
        &delivered,
        ttl_days,
        held,
        &checked_out,
        &mut out,
    );
    Ok(out)
}

/// The worktree findings; answers the branches some worktree has checked out (never offered as branch findings).
/// An undelivered or dirty worktree nothing holds is named in `kept` from the first scan on. `held` is `None` when
/// the hold list or the sessions cannot be read: then every worktree counts as held.
#[allow(clippy::too_many_arguments)]
fn worktree_findings(
    main: &Path,
    driver: &GitDriver,
    repo: &RepoHandle,
    delivered: &dyn Fn(&Oid) -> bool,
    ttl_days: u64,
    held: Option<&[String]>,
    live: &[PathBuf],
    out: &mut Vec<CleanupFinding>,
    kept: &mut Vec<Kept>,
) -> Result<Vec<String>, String> {
    let name = main
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let holder = main.parent().map(|p| p.join(format!("{name}-worktrees")));
    let holder = holder.map(|h| std::fs::canonicalize(&h).unwrap_or(h));
    let kept_for = Duration::from_secs(ttl_days * 86_400);
    let floor = idle_floor(ttl_days);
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
        let names = [path.file_name().and_then(|n| n.to_str()), branch.as_deref()];
        if held.is_none_or(|held| is_held(held, &names)) {
            continue;
        }
        let is_delivered = delivered(tip);
        if !live.iter().any(|clone| clone.starts_with(&canonical)) {
            let code = if is_delivered {
                dirt_code(&path)
            } else {
                Some("worktree-delivery-unreachable")
            };
            kept.extend(code.map(|code| Kept {
                subject: text.clone(),
                code: code.to_owned(),
            }));
        }
        let last = worktree_last_activity(&path);
        if is_delivered {
            if ttl_days > 0 && worktree_is_idle_and_unheld(last, now, floor, &canonical, live) {
                let reason = format!("delivered to trunk (tip {})", short(tip));
                out.push(finding(
                    WORKTREE_DELIVERED_KIND,
                    &text,
                    tip.as_str(),
                    reason,
                ));
            }
        } else if ttl_days > 0 && worktree_is_idle_and_unheld(last, now, kept_for, &canonical, live)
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

/// The removal door's code for uncommitted work in the worktree at `path`; `None` for a clean one.
fn dirt_code(path: &Path) -> Option<&'static str> {
    let clean = GitDriver::open_at(path)
        .ok()
        .flatten()
        .and_then(|(driver, repo)| {
            driver
                .status(
                    &repo,
                    Untracked::All,
                    Submodules::Configured,
                    Ignored::Excluded,
                    None,
                    1,
                )
                .ok()
        })
        .map(|page| page.entries.is_empty());
    match clean {
        Some(true) => None,
        Some(false) => Some("worktree-dirty-preserved"),
        None => Some("worktree-status-unreadable"),
    }
}

#[allow(clippy::too_many_arguments)]
fn branch_findings(
    driver: &GitDriver,
    repo: &RepoHandle,
    trunk: &str,
    trunk_tip: &Oid,
    delivered: &dyn Fn(&Oid) -> bool,
    ttl_days: u64,
    held: Option<&[String]>,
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
        if tip == *trunk_tip || held.is_none_or(|held| is_held(held, &[Some(name)])) {
            continue;
        }
        if delivered(&tip) {
            let reason = format!("merged into trunk (tip {})", short(&tip));
            out.push(finding(BRANCH_MERGED_KIND, name, tip.as_str(), reason));
        } else if ttl_days > 0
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
/// one of them (or the reverse) is held. A plan the portfolio cannot read is unfinished unless the record ends it.
/// `Err` is a hold list that cannot be read.
fn held_names(main: &Path) -> Result<Vec<String>, String> {
    let view = super::super::backlog_host::view(main, "supervision-cleanup").map_err(|e| e.code)?;
    let (plans, refused) = HostPortfolio {
        root: main.to_path_buf(),
    }
    .read_with_refusals()?;
    let unreadable: Vec<String> = refused
        .iter()
        .filter_map(|r| r["dir"].as_str())
        .filter(|dir| {
            let record = view.artifacts.get(&format!("plan:{dir}"));
            !record.and_then(|a| a.status.as_deref()).is_some_and(ended)
        })
        .map(str::to_owned)
        .collect();
    let mut names: Vec<String> = view
        .artifacts
        .into_iter()
        .filter(|(_, a)| a.claim.is_some())
        .map(|(address, _)| address)
        .collect();
    names.extend(
        plans
            .into_iter()
            .filter(|p: &portfolio::Plan| !ended(&p.status))
            .map(|p| p.dir),
    );
    names.extend(unreadable);
    Ok(hold_names(names))
}

/// The holds the record alone carries, without reading any plan on trunk: every claim, and every plan it calls
/// unfinished.
fn recorded_holds(main: &Path) -> Result<Vec<String>, String> {
    let record = DoorRecord::reader(main).artifacts()?;
    let unfinished = |address: &str, status: Option<&str>| {
        address.starts_with("plan:") && !address.contains('#') && status.is_some_and(|s| !ended(s))
    };
    Ok(hold_names(
        record
            .into_iter()
            .filter(|(address, facts)| {
                facts.holder.is_some() || unfinished(address, facts.status.as_deref())
            })
            .map(|(address, _)| address)
            .collect(),
    ))
}

fn ended(status: &str) -> bool {
    status == "done" || status == "withdrawn"
}

/// The plan or discussion name of each address or directory.
fn hold_names(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .map(|n| {
            let n = n.split_once(':').map_or(n.as_str(), |(_, rest)| rest);
            n.split('#').next().unwrap_or(n).to_owned()
        })
        .filter(|n| n.len() >= 4)
        .collect()
}

/// A plan directory without its `<date>-<time>-` prefix: what the plan's `<slug>/plan` and `<slug>/pNN` branches
/// are named by.
fn plan_slug(dir: &str) -> Option<&str> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let mut parts = dir.splitn(3, '-');
    let (date, time, slug) = (parts.next()?, parts.next()?, parts.next()?);
    (digits(date) && digits(time)).then_some(slug)
}

fn is_held(held: &[String], candidates: &[Option<&str>]) -> bool {
    candidates.iter().flatten().any(|c| {
        let c = c.strip_prefix("refs/heads/").unwrap_or(c);
        let slug = c.split_once('/').map_or(c, |(slug, _)| slug);
        held.iter().any(|h| {
            c.contains(h.as_str()) || (c.len() >= 4 && h.contains(c)) || plan_slug(h) == Some(slug)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    // Why no existing test proves it: the scan's proofs own what is held; how often a run reads the hold list, and
    // that a free item is judged again, show only at this level.
    #[test]
    fn kept_items_cost_one_build_of_the_hold_list_and_a_free_one_is_judged_again() {
        let (holds, built, asked) = (Holds::default(), Cell::new(0), Cell::new(0));
        let all = || {
            built.set(built.get() + 1);
            Ok(vec!["260101-0001-demo".to_owned()])
        };
        let again = || {
            asked.set(asked.get() + 1);
            Ok(vec!["260101-0002-late".to_owned()])
        };
        let judge = |name: &str| holds.unheld(&[Some(name)], "held", &all, &again);
        for _ in 0..30 {
            assert_eq!(judge("260101-0001-demo-p01"), Err("held".to_owned()));
        }
        assert_eq!((built.get(), asked.get()), (1, 0));
        assert_eq!(judge("260101-0002-late-p01"), Err("held".to_owned()));
        assert_eq!(judge("scratch"), Ok(()));
        assert_eq!((built.get(), asked.get()), (1, 2));
    }

    // Why no existing test proves it: no project state a test can make leaves the plans unreadable and the record
    // readable, so the failed read is passed in here.
    #[test]
    fn a_hold_list_that_cannot_be_read_keeps_everything() {
        let unreadable = || Err("plans unreadable".to_owned());
        let free = || Ok(Vec::new());
        let judged = |all: HoldRead, again: HoldRead| {
            Holds::default().unheld(&[Some("scratch")], "held", all, again)
        };
        assert_eq!(judged(&unreadable, &free), Err(HOLDS_UNREADABLE.to_owned()));
        assert_eq!(judged(&free, &unreadable), Err(HOLDS_UNREADABLE.to_owned()));
    }

    // Why no existing test proves it: the worktree scan passes the full ref, and no case had a branch that is
    // only the slug.
    #[test]
    fn a_full_ref_named_by_a_plan_slug_is_held_whatever_its_worktree_is_called() {
        let held = vec!["260101-0001-demo".to_owned()];
        let names = [Some("unrelated"), Some("refs/heads/demo")];
        assert!(is_held(&held, &names));
        let held = vec!["260101-0001-fix".to_owned()];
        let named = |branch| is_held(&held, &[Some("unrelated"), Some(branch)]);
        assert!(named("refs/heads/fix"));
        assert!(!named("refs/heads/ui"));
    }
}
