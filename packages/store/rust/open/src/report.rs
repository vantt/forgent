//! The answers of `events status` and of the doctor rows: what git, the database and the sync record say. No
//! recovery, no write and no lock, so they run on a read-only mount while others write.

use crate::{
    door::OpenStore,
    files::Layout,
    place_summary::{self, Summary},
    runtime::SystemClock,
};
use fgos_git::{GitDriver, HeadFact, Inspect, RepoHandle};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
    ledger::{writer_key, LedgerId},
    order::{dedupe, Ordered, Positions},
    ports::{
        clock::Clock,
        durable::DurablePlace,
        local::LocalStorage,
        window::{day_of, deletable, WindowPlace},
    },
    sync::{closing::Closings, reading::order_above},
};
use fgos_store_git::{
    ahead_behind, local_high, local_ref, local_tip, refspec, tips, GitWindows, WINDOW_REF_PREFIX,
};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

fn git_failed(e: fgos_git::OperationError) -> Error {
    Error::new(ErrorCode::StoreIo, format!("Git: {}", e.cause))
}

/// What Git and the machine say about a clone and one remote. It needs no opened store, so it answers also for a
/// clone that is not converted.
pub fn facts(
    driver: &GitDriver,
    repo: &RepoHandle,
    state_root: &Path,
    remote: &str,
) -> Result<Value, Error> {
    let layout = Layout::new(repo.common_dir())?;
    let floor = driver.git_floor_verdict().map_err(git_failed)?;
    let fetch = driver
        .configured_fetch_refspecs(repo, remote)
        .map_err(git_failed)?;
    let push = driver.push_refspecs(repo, remote).map_err(git_failed)?;
    let url = driver.remote_url(repo, remote);
    // Mapping records written before Git stamped a config sequence have no relative order: no provenance.
    let provenance = match driver.fetch_mapping_provenance(repo, remote) {
        Err(e) if e.cause == "fetch-provenance-order-unknown" => None,
        other => other.map_err(git_failed)?,
    };
    let configured = driver.machine_id(repo).map_err(git_failed)?;
    let machine = crate::locate::machine_id(configured.map(|fact| fact.value), state_root);
    let guarantee = fgos_holder_lock::guarantee(&layout.common_dir);
    let urls = match url {
        Ok(url) => json!({"configured":true,"url":url}),
        Err(e)
            if e.stderr
                .windows(b"No such remote".len())
                .any(|s| s == b"No such remote") =>
        {
            json!({"configured":false,"url":null})
        }
        Err(e) => return Err(git_failed(e)),
    };
    Ok(json!({
        "commonDir": repo.common_dir(),
        "trustedMain": repo.trusted_main_root(),
        "openRoot": layout.root,
        "floor": {
            "supported": floor.supported,
            "version": floor.version,
            "minimum": floor.minimum,
            "probes": floor.probes.iter().map(|p| json!({"passed":p.passed,"name":p.name,"evidence":p.evidence})).collect::<Vec<_>>(),
        },
        "remote": remote,
        "remoteFact": urls,
        "fetchRefspecs": fetch.iter().map(|f| String::from_utf8_lossy(&f.value)).collect::<Vec<_>>(),
        "pushRefspecs": push.iter().map(|f| String::from_utf8_lossy(&f.value)).collect::<Vec<_>>(),
        "expectedFetchRefspecs": refspec::mappings(remote)?,
        "provenance": provenance.map(|p| json!({"url":p.remote_url,"refspecs":p.refspecs})),
        "machineId": machine.as_ref().ok(),
        "machineError": machine.err().map(|e| e.to_string()),
        "guarantee": guarantee.to_json(),
    }))
}

impl OpenStore {
    /// The ledgers that hold an event, and `project`.
    pub fn ledgers(&self) -> Result<Vec<LedgerId>, Error> {
        let mut ledgers: BTreeSet<LedgerId> = match self.local.database()? {
            Some(db) => db.ledgers()?.into_iter().collect(),
            None => BTreeSet::new(),
        };
        ledgers.insert(LedgerId::parse("project")?);
        Ok(ledgers.into_iter().collect())
    }

    /// The events of `ledgers` in one order; what was written after an event outside them is deferred.
    pub(crate) fn ordered(&self, ledgers: &[LedgerId]) -> Result<Ordered, Error> {
        let mut events: Vec<Envelope> = Vec::new();
        let mut base = Positions::new();
        // What a closing or a declaration of a lost writer waives is not waited for.
        let mut closings = Closings::default();
        if let Some(db) = self.local.database()? {
            for ledger in ledgers {
                events.extend(db.events(ledger)?);
                if let Some(floor) = db.floor(ledger)? {
                    closings.add_floor(&floor);
                    base.extend(floor.covers);
                }
            }
        }
        for event in &events {
            closings.add_event(event);
        }
        let events = dedupe(events, &base, |_| false)?;
        order_above(events, &closings, base)
    }

    /// The store's part of `events status` for `remote`.
    pub fn status(&self, remote: &str) -> Result<Value, Error> {
        let clone = self.here()?;
        let (driver, repo, machine) = (&clone.driver, &clone.repo, clone.machine.as_str());
        let own_id = self.clone_id()?;
        let origin = own_id.as_deref().unwrap_or("");
        let ledgers = self.ledgers()?;
        let writers = self.own_writers()?;
        let names: Vec<String> = writers.iter().map(|(_, w)| w.clone()).collect();
        let sealed = local_high(driver, repo, machine, remote, &names)?;
        let unsealed = self.unsealed(&writers, &sealed)?;
        let refs = tips(driver, repo, "refs/fgos/")?;
        let tip = local_tip(driver, repo, machine)?;
        let rows: Vec<Value> = ledgers
            .iter()
            .map(|ledger| {
                let row = unsealed.iter().find(|r| r.stream == ledger.as_str());
                let writer = writers.iter().find(|(of, _)| of == ledger).map(|(_, w)| w);
                let high = writer.and_then(|w| sealed.get(w)).copied().unwrap_or(0);
                // The shape of the older releases' receipt: how far the own ref holds this stream.
                let receipt = match (writer, tip.as_ref()) {
                    (Some(writer), Some(tip)) if high > 0 => json!({
                        "lastSeq": high, "commit": tip.as_str(), "ref": local_ref(machine), "sha256": "",
                        "firstSeq": 0, "cover": { (writer.as_str()): high }, "certified": [],
                    }),
                    _ => json!({
                        "lastSeq": 0, "commit": "", "ref": "", "sha256": "", "firstSeq": 0, "cover": {},
                        "certified": [],
                    }),
                };
                json!({
                    "stream": ledger.as_str(),
                    "unsealedCount": row.map_or(0, |r| r.unsealed_count),
                    "oldestUnsealedAgeSec": row.map_or(0, |r| r.oldest_unsealed_age_sec),
                    "closedSegmentsPending": 0,
                    "lastReceipt": receipt,
                })
            })
            .collect();
        let mut set_aside = Vec::new();
        if let Some(db) = self.local.database()? {
            for ledger in &ledgers {
                for event in db.set_aside(ledger)? {
                    set_aside.push(json!({
                        "stream": ledger.as_str(),
                        "record": {
                            "code": ErrorCode::StoreSeqConflict.as_str(),
                            "detail": "another event holds this number; this one is kept aside",
                            "origin": event.origin, "seq": event.seq, "h": event.h,
                        },
                    }));
                }
            }
        }
        let ordered = self.ordered(&ledgers)?;
        let missing: Vec<Value> = ordered
            .missing
            .iter()
            .map(|(key, seq)| {
                let (origin, stream) = key.split_once(':').unwrap_or((key, ""));
                json!({"origin":origin,"stream":stream,"seq":seq})
            })
            .collect();
        // Reading the mirrors verifies them; an unusable one is named, never dropped silently.
        let mirrors = place_summary::mirrors(&refs, remote);
        let looked = match Summary::kept(&self.local.layout, &mirrors) {
            Some(kept) => kept,
            None => {
                let clone_id = match own_id.as_deref() {
                    Some(id) => id.to_owned(),
                    None => crate::runtime::new_clone_id()?,
                };
                let place = self.durable_place_of(remote, &clone_id)?;
                Summary::of(&place, machine, mirrors)
            }
        };
        let skipped: Vec<Value> = looked
            .unusable
            .iter()
            .map(|(of, code, detail)| {
                json!({
                    "refName": format!("refs/fgos/remotes/{remote}/events/{of}"),
                    "machine": of,
                    "code": code,
                    "detail": detail,
                })
            })
            .collect();
        let former = self.former_ids()?;
        let shared = looked
            .own_clones
            .iter()
            .any(|o| o != origin && !former.contains(o));
        let mirror = format!("refs/fgos/remotes/{remote}/events/{machine}");
        let (ahead, behind) = ahead_behind(
            driver,
            repo,
            refs.get(&local_ref(machine)).map(String::as_str),
            refs.get(&mirror).map(String::as_str),
        )?;
        let sync = self.sync_record()?;
        let declared: Vec<Value> = self
            .store
            .declared_lost()?
            .into_iter()
            .map(|(ledger, lost)| {
                json!({
                    "stream": ledger.as_str(), "writer": lost.writer, "from": lost.from,
                    "highest": lost.highest, "reason": lost.reason,
                })
            })
            .collect();
        let (link_delay, switch_conditions) = self.link_report()?;
        let mut answer = json!({
            "v": 1,
            "storeId": own_id,
            "machineId": machine,
            "orphanBranches": orphan_branches(driver, repo, machine, &refs)?,
            "refs": refs,
            "streams": rows,
            "lastFetch": sync.last_fetch,
            "lastPush": sync.last_push,
            "sync": sync,
            "aheadBehind": {"ahead": ahead, "behind": behind},
            "integrityErrors": set_aside,
            "deferred": ordered.deferred,
            "missing": missing,
            "skippedMirrors": skipped,
            "machineRefShared": shared,
            "held": !self.receiving()?,
            "guarantee": fgos_holder_lock::guarantee(&clone.layout.common_dir).to_json(),
            "clones": self.clones()?,
            "declaredLost": declared,
            "linkDelay": link_delay,
            "switchConditions": switch_conditions,
        });
        // Only a program that declares a window ledger has the rows.
        let windows = self.window_report(remote, machine, &former, origin)?;
        if !windows.is_empty() {
            answer["windows"] = windows.into();
        }
        Ok(answer)
    }
}

impl OpenStore {
    /// One row for each window ledger: its window, its refs as last mirrored, what waits to be published, the refs
    /// that cannot be read (so never deleted), and a refusal when the ledger was born elsewhere. Contacts nobody.
    fn window_report(
        &self,
        remote: &str,
        machine: &str,
        former: &BTreeSet<String>,
        own_id: &str,
    ) -> Result<Vec<Value>, Error> {
        let windows = self.store.windows();
        if windows.is_empty() {
            return Ok(Vec::new());
        }
        let clone = self.here()?;
        let place = GitWindows::open(
            clone.driver,
            clone.repo,
            machine,
            remote,
            fgos_identity::text::iso_utc_secs,
        )?;
        let today = day_of(&SystemClock.timestamp())?;
        let mut ids = former.clone();
        ids.extend((!own_id.is_empty()).then(|| own_id.to_owned()));
        let mut rows = Vec::new();
        for (ledger, window) in windows {
            let listing = place.mirrored(&ledger)?;
            let mut blocked: Vec<Value> = listing
                .refused
                .iter()
                .map(|r| json!({"ref":r.reference,"code":r.code.as_str(),"detail":r.detail}))
                .collect();
            let mut refs = Vec::new();
            for reference in &listing.refs {
                let name = reference.name.to_string();
                if let Err(e) = place.read(reference) {
                    blocked.push(json!({"ref":format!("{WINDOW_REF_PREFIX}{name}"),"code":e.code.as_str(),"detail":e.to_string()}));
                }
                refs.push(json!({
                    "ref": format!("{WINDOW_REF_PREFIX}{name}"),
                    "endDay": reference.name.end_day,
                    "machine": reference.name.machine,
                    "pastWindow": deletable(today, reference.name.end_day, window.days),
                }));
            }
            rows.push(json!({
                "ledger": ledger.as_str(),
                "days": window.days,
                "period": window.period,
                "refs": refs,
                "unpublished": self.store.window_unpublished(&ledger)?.len(),
                "blocked": blocked,
                "refused": self.born_elsewhere(&ledger, remote, &ids)?,
            }));
        }
        Ok(rows)
    }

    /// Why `ledger`, declared with a window, is refused: the shared event refs hold events of it, so it was not born
    /// a window ledger. `ids` are the clone ids this clone writes or wrote under. Contacts nobody.
    pub(crate) fn born_elsewhere(
        &self,
        ledger: &LedgerId,
        remote: &str,
        ids: &BTreeSet<String>,
    ) -> Result<Option<String>, Error> {
        let clone = self.here()?;
        let writers: Vec<String> = ids
            .iter()
            .map(|id| writer_key(id, ledger.as_str()))
            .collect();
        let own = local_high(&clone.driver, &clone.repo, &clone.machine, remote, &writers)?;
        let asking = match ids.iter().next() {
            Some(id) => id.clone(),
            None => crate::runtime::new_clone_id()?,
        };
        let mirrored = self.durable_place_of(remote, &asking)?.held()?;
        let there = own
            .iter()
            .chain(&mirrored)
            .any(|(writer, high)| *high > 0 && writer.ends_with(&format!(":{ledger}")));
        Ok(there.then(|| {
            format!("{ledger} has history on the shared event ref; a ledger is a window ledger from its birth or never")
        }))
    }
}

/// The branch refs of the older releases whose branch no worktree has checked out.
fn orphan_branches(
    driver: &GitDriver,
    repo: &RepoHandle,
    machine: &str,
    refs: &std::collections::BTreeMap<String, String>,
) -> Result<Vec<String>, Error> {
    let prefix = format!("refs/fgos/branch-events/{machine}/");
    let branches: BTreeSet<&str> = refs
        .keys()
        .filter_map(|name| name.strip_prefix(&prefix))
        .collect();
    if branches.is_empty() {
        return Ok(Vec::new());
    }
    let mut checked_out = BTreeSet::new();
    if !matches!(
        driver.resolve_head(repo).map_err(git_failed)?,
        HeadFact::Unborn { .. }
    ) {
        let mut cursor = None;
        loop {
            let page = driver
                .list_worktrees(repo, cursor, 256)
                .map_err(git_failed)?;
            for worktree in page.entries {
                if !Path::new(&*String::from_utf8_lossy(&worktree.path)).exists() {
                    continue;
                }
                if let Some(branch) = worktree.branch {
                    let mut slug = fgos_identity::text::slug(
                        branch.as_str().trim_start_matches("refs/heads/"),
                    );
                    slug.truncate(128);
                    checked_out.insert(slug.trim_end_matches('-').to_owned());
                }
            }
            if page.complete {
                break;
            }
            cursor = Some(
                page.next_cursor
                    .ok_or_else(|| invalid("worktree continuation missing"))?,
            );
        }
    }
    Ok(branches
        .into_iter()
        .filter(|branch| !checked_out.contains(*branch))
        .map(|branch| format!("branch:{branch}"))
        .collect())
}
