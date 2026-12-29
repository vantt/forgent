//! The claim on origin a start takes before anything of it exists, and the giving back of it. A planner or shaper
//! head claims its discussion or row before its worktree and session; a discovery claims its row before its case and
//! worker. A claim ends when its work ends: the start gives a discovery's back itself, and each keeper run gives back
//! what this machine still holds of work that is over, so a killed process leaves nothing for good.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fgos_git::{Inspect, PathValue, RefValue};
use fgos_supervision::portfolio::{self, ArtifactRecord};
use fgos_work_item::model::view::same_artifact;
use serde_json::{json, Value};

use super::backlog_door::{refusal_text, GitClaims};
use super::backlog_host;
use super::supervision::{machine_id, DoorRecord};

/// The address a discovery of a row claims: there is no discussion yet, so the row's own id.
fn discovery_address(item: &str) -> String {
    format!("discussion:{item}")
}

fn main_of(root: &Path) -> PathBuf {
    fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf())
}

/// The claim refs of origin, read and never written through this door.
fn origin_refs(main: &Path, machine: &str) -> Result<GitClaims<'static>, String> {
    let (state, _) = fgos_holder_lock::state_root();
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    GitClaims::open(main, &state, machine, &writer).map_err(|r| refusal_text(&r))
}

/// Claims the row of `item` for its discovery. A claim this machine already holds for that discovery is adopted, also
/// one origin holds and the record does not. `Err` is the door's refusal, `held-other-machine:<host>` among them.
pub(super) fn claim_discovery(root: &Path, item: &str) -> Result<(), String> {
    let record = DoorRecord::resolved(&main_of(root))?;
    let holder = portfolio::discovery_holder(item);
    match record.claim(&discovery_address(item), &holder, None, "discovery-take") {
        Err(text) if text != fgos_work_item::held_claimed_text(&holder) => Err(text),
        _ => Ok(()),
    }
}

/// Why a discovery of `item` cannot be started here now, read only: another holds its claim, by the record or by
/// origin, or another machine is pinned. Such a row takes no discovery place. What cannot be read here is left to the
/// claim itself to refuse.
pub(super) fn discovery_hold(root: &Path, item: &str) -> Option<String> {
    let main = main_of(root);
    let me = machine_id().ok()?;
    let address = discovery_address(item);
    let holder = portfolio::discovery_holder(item);
    let view = backlog_host::view(&main, "discovery-hold").ok()?;
    if let Some(claim) = view.claim_of(&address) {
        return not_held_as(&me, &holder, &claim.host, &claim.holder);
    }
    if let Some(pin) = backlog_host::Pins::read(&main)
        .of(&view, &address)
        .filter(|pin| *pin != me)
    {
        return Some(fgos_work_item::held_other_machine_text(&pin));
    }
    use fgos_work_item::ClaimRef;
    let held = origin_refs(&main, &me).ok()?.read_holder(&address).ok()??;
    not_held_as(&me, &holder, &held.host, &held.holder)
}

/// The refusal for `holder` on machine `me` of a claim `held` on `host`; `None` when that claim is its own.
fn not_held_as(me: &str, holder: &str, host: &str, held: &str) -> Option<String> {
    if host != me {
        Some(fgos_work_item::held_other_machine_text(host))
    } else if held != holder {
        Some(fgos_work_item::held_claimed_text(held))
    } else {
        None
    }
}

/// Who holds the claim of a backlog row, as one head asks it.
pub(super) enum RowClaim {
    Free,
    Ours,
    /// Another holds it, by the record, the pin or origin: the door's refusal text.
    Held(String),
}

/// The claim of `row` as `role` sees it, read only, from the record and from origin. Either one naming another holder
/// is a refusal, and either one that cannot be read is an `Err`: doubt about the holder never reads as free.
pub(super) fn row_claim(root: &Path, row: &str, role: &str) -> Result<RowClaim, String> {
    use fgos_work_item::ClaimRef;
    let main = main_of(root);
    let me = machine_id()?;
    let address = discovery_address(row);
    let view = backlog_host::view(&main, "row-claim").map_err(|e| e.code)?;
    let recorded = view
        .claim_of(&address)
        .map(|claim| (claim.host.clone(), claim.holder.clone()));
    if recorded.is_none() {
        let pins = backlog_host::Pins::read(&main);
        if let Some(pin) = pins.of(&view, &address).filter(|pin| *pin != me) {
            return Ok(RowClaim::Held(fgos_work_item::held_other_machine_text(
                &pin,
            )));
        }
    }
    let on_origin = origin_refs(&main, &me)?
        .read_holder(&address)
        .map_err(|r| refusal_text(&r))?
        .map(|held| (held.host, held.holder));
    let mut ours = false;
    for (host, held) in recorded.iter().chain(&on_origin) {
        if let Some(why) = not_held_as(&me, role, host, held) {
            return Ok(RowClaim::Held(why));
        }
        ours = true;
    }
    Ok(if ours { RowClaim::Ours } else { RowClaim::Free })
}

/// Gives back the claim of `address` this machine holds as `holder`: adopted into the record first when only origin
/// holds it, then released through the door.
fn release(record: &DoorRecord, address: &str, holder: &str, recorded: bool) -> Result<(), String> {
    if !recorded {
        record.claim(address, holder, None, "release-unrecorded")?;
    }
    let call = super::portfolio::DoorCall {
        sub: "claim".to_owned(),
        positional: vec![address.to_owned()],
        holder: Some(holder.to_owned()),
        release: true,
        reason: Some("work-ended".to_owned()),
        ..Default::default()
    };
    record.call(&call).map(drop).map_err(DoorRecord::text)
}

/// Gives back the discovery claim of `item` this machine holds, as every end of a discovery does.
pub(super) fn release_discovery(root: &Path, item: &str) -> Result<(), String> {
    let main = main_of(root);
    let me = machine_id()?;
    let address = discovery_address(item);
    let holder = portfolio::discovery_holder(item);
    let view = backlog_host::view(&main, "discovery-release").map_err(|e| e.code)?;
    let recorded = match view.claim_of(&address) {
        Some(claim) if claim.host == me && claim.holder == holder => true,
        Some(_) => return Ok(()),
        None => {
            use fgos_work_item::ClaimRef;
            let held = origin_refs(&main, &me)?
                .read_holder(&address)
                .map_err(|r| refusal_text(&r))?;
            if !held.is_some_and(|held| held.host == me && held.holder == holder) {
                return Ok(());
            }
            false
        }
    };
    release(&DoorRecord::resolved(&main)?, &address, &holder, recorded)
}

/// The claims origin holds that the record names no claim of, under any form of the address: a write was cut off
/// between the ref and the record, or the record has not reached this machine yet.
pub(super) fn unrecorded_claims(
    root: &Path,
    recorded: &BTreeSet<String>,
) -> Result<Vec<portfolio::HeldClaim>, String> {
    let refs = origin_refs(&main_of(root), &machine_id()?)?;
    let found = refs
        .claims_on_origin(|address| !recorded.iter().any(|known| same_artifact(known, address)))
        .map_err(|r| refusal_text(&r))?;
    Ok(found
        .into_iter()
        .map(|(address, held)| portfolio::HeldClaim {
            address,
            holder: held.holder,
            host: held.host,
            pin: None,
            prefer: None,
        })
        .collect())
}

/// Gives back every claim this machine holds of work that is over: a shaper's once its discussion is settled or
/// paused (also when another machine wrote that), a shaper's of a row once every discussion it claimed is, a
/// planner's once every plan naming it left the planner's hands and its head is gone, a discovery's once no process
/// runs it. `busy` are the items the keeper just started a discovery
/// of, whose process may not show yet. Answers what failed, by address.
pub(super) fn release_ended_claims(
    root: &Path,
    plans: &[(Vec<String>, String)],
    busy: &BTreeSet<&str>,
) -> Result<Vec<(String, String)>, String> {
    let main = main_of(root);
    let me = machine_id()?;
    let record = DoorRecord::resolved(&main)?;
    let artifacts = record.artifacts()?;
    let mut own: BTreeMap<String, (String, bool)> = BTreeMap::new();
    let recorded: BTreeSet<String> = artifacts
        .iter()
        .filter(|(_, facts)| facts.host.is_some())
        .map(|(address, _)| address.clone())
        .collect();
    for (address, facts) in &artifacts {
        if let (Some(holder), Some(true)) =
            (&facts.holder, facts.host.as_ref().map(|host| *host == me))
        {
            own.insert(address.clone(), (holder.clone(), true));
        }
    }
    for claim in unrecorded_claims(&main, &recorded)? {
        if claim.host == me {
            own.insert(claim.address, (claim.holder, false));
        }
    }
    let plans: Vec<(&[String], &str)> = plans
        .iter()
        .map(|(source, status)| (source.as_slice(), status.as_str()))
        .collect();
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let mut failed = Vec::new();
    for (address, (holder, known)) in own {
        let status = portfolio::discussion_status_on_record(&artifacts, &address);
        let shapers_row = portfolio::claim_persona(&holder) == Some("shaper")
            && address.strip_prefix("discussion:").is_some_and(is_row_id);
        let ended = if let Some(item) = holder.strip_prefix("discover:") {
            !busy.contains(item) && !super::item_discovery::discovery_running(&main, item)
        } else if shapers_row {
            // A row has no status of its own: the discussions its shaper claimed for it say when it is over.
            let claimed: Vec<Option<String>> =
                backlog_host::discussions_claimed_since(&main, &address, &holder, &writer)?
                    .iter()
                    .map(|claimed| portfolio::discussion_status_on_record(&artifacts, claimed))
                    .collect();
            portfolio::shaper_row_claim_ended(&holder, &claimed)
        } else if portfolio::shaper_claim_ended(&holder, status.as_deref()) {
            true
        } else {
            portfolio::planner_claim_ended(&address, &holder, &plans)
                && matches!(super::head_session::identity_holder(&holder), Ok(None))
        };
        if !ended {
            continue;
        }
        if let Err(why) = release(&record, &address, &holder, known) {
            failed.push((address, why));
        }
    }
    Ok(failed)
}

/// The discussion at origin's trunk tip that names `item` under `source`, `except` aside: what another machine landed
/// reaches this checkout later than its claim is given back.
pub(super) fn origin_discussion_naming(
    root: &Path,
    item: &str,
    except: Option<&str>,
) -> Result<Option<String>, String> {
    Ok(origin_discussions(root)?
        .into_iter()
        .find(|(dir, text)| {
            Some(dir.as_str()) != except
                && super::supervision::sources_of_text(text, dir)
                    .iter()
                    .any(|source| source == item)
        })
        .map(|(dir, _)| dir))
}

/// Every `plans/discussions/<dir>/DISCUSSION.md` at origin's trunk tip, fetched now: `(dir, text)`.
pub(super) fn origin_discussions(root: &Path) -> Result<Vec<(String, String)>, String> {
    let main = main_of(root);
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let tracking = super::branch_refresh::fetch_trunk(&main, &writer, None)?;
    let (driver, repo) = fgos_git::GitDriver::open_at(&main)
        .map_err(|e| e.cause)?
        .ok_or("not a repository")?;
    let RefValue::Direct(tip) = driver.resolve_ref(&repo, &tracking).map_err(|e| e.cause)? else {
        return Err(format!("{} is not there", tracking.as_str()));
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    let mut cursor = None;
    loop {
        let page = driver
            .list_tree(&repo, &tip, b"plans/discussions/", cursor, 10_000)
            .map_err(|e| e.cause)?;
        paths.extend(
            page.entries
                .into_iter()
                .map(|entry| entry.path)
                .filter(|path| path.ends_with(b"/DISCUSSION.md")),
        );
        match page.next_cursor {
            Some(next) if !page.complete => cursor = Some(next),
            _ => break,
        }
    }
    let mut found = Vec::new();
    for chunk in paths.chunks(100) {
        let reads = driver
            .read_paths_at(&repo, &tip, chunk, 1024 * 1024)
            .map_err(|e| e.cause)?;
        for (path, read) in chunk.iter().zip(reads) {
            let path = String::from_utf8_lossy(path);
            let Some(dir) = path.split('/').nth(2) else {
                continue;
            };
            let PathValue::Blob(bytes) = read.value else {
                return Err(format!("{path} cannot be read at origin's trunk"));
            };
            found.push((dir.to_owned(), String::from_utf8_lossy(&bytes).into_owned()));
        }
    }
    Ok(found)
}

/// `fgos internal claim-head (--discussion <dir> | --row <id>) --head <head role> [--wait-ms <n>] --json`: takes the
/// claim of a planner or shaper head through the work-item door (the record's claim fact plus its claim ref; no file
/// is written and nothing is committed). `--discussion` takes a settled discussion for a planner, an unsettled one for
/// a shaper; `--row` takes a proposed backlog row, for a planner one with its `Done when` heading, read after
/// catching up with origin's backlog rows. Prints one JSON line: `{"claim":"claimed"|"ours"}` (exit 0) or `{"code":"<refusal>"}` (exit 1). A
/// claim held by another machine answers `held-other-machine:<host>`.
pub fn claim_head(args: &[String]) -> i32 {
    let say = |value: Value, code: i32| {
        println!("{value}");
        code
    };
    let refuse = |code: &str| say(json!({ "code": code }), 1);
    let (mut dir, mut row, mut head) = (None, None, None);
    let mut wait_ms = fgos_holder_lock::BUSY_CEILING_MS;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--discussion" => dir = it.next().cloned(),
            "--row" => row = it.next().cloned(),
            "--head" => head = it.next().cloned(),
            "--wait-ms" => match it.next().and_then(|v| v.parse::<u64>().ok()) {
                Some(ms) => wait_ms = ms,
                None => return refuse("claim-usage"),
            },
            "--json" => {}
            _ => return refuse("claim-usage"),
        }
    }
    let Some(head) = head.filter(|h| !h.is_empty()) else {
        return refuse("claim-usage");
    };
    let (kind, item) = match (dir, row) {
        (Some(dir), None) => {
            if dir.is_empty() || dir.contains(['/', '\\']) || dir.starts_with('.') {
                return refuse("claim-usage");
            }
            ("discussion", dir)
        }
        (None, Some(row)) => {
            if !is_row_id(&row) {
                return refuse("claim-usage");
            }
            ("backlog", row)
        }
        _ => return refuse("claim-usage"),
    };
    let inputs = if portfolio::claim_persona(&head) == Some("shaper") {
        &portfolio::SHAPER_INPUTS
    } else {
        &portfolio::PLANNER_INPUTS
    };
    let Some(input) = inputs.iter().find(|i| i.kind == kind) else {
        return refuse("claim-usage");
    };
    let main = match std::env::current_dir()
        .map_err(|_| "land-root-unreadable")
        .and_then(|cwd| fgos_git::main_checkout_root(&cwd).map_err(|_| "land-root-unreadable"))
    {
        Ok(Some(main)) => main,
        Ok(None) => return refuse("land-root-not-a-repository"),
        Err(code) => return refuse(code),
    };
    let machine = match machine_id() {
        Ok(machine) => machine,
        Err(code) => return refuse(&code),
    };
    let path = if kind == "backlog" {
        // The row file name is resolved from this checkout, so read origin's rows first. A failed catch-up is
        // not fatal by itself (the edit below catches up again), but when the row file is then missing the
        // catch-up's refusal is the honest answer, not row-not-found.
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let caught = super::session_write_publish::catch_up_main_within(&main, &writer, wait_ms);
        match backlog_row_path(&main, &item) {
            Ok(path) => path,
            Err(code) => {
                use fgos_run_supervisor::route::CatchUpRefusal;
                return refuse(&match caught {
                    Err(CatchUpRefusal::BranchAhead(_)) if code == "row-not-found" => {
                        "write-branch-ahead".to_owned()
                    }
                    Err(CatchUpRefusal::Busy { code: busy, .. }) if code == "row-not-found" => busy,
                    Err(CatchUpRefusal::Refused(why)) if code == "row-not-found" => why.code,
                    _ => code.to_owned(),
                });
            }
        }
    } else {
        String::new()
    };
    // A row needs its `Done when` heading, which the record does not hold: the row file's body is read, never its
    // frontmatter. Status and claim come from the record.
    if let Some(heading) = input.needs_heading {
        let ready = std::fs::read_to_string(main.join(&path))
            .ok()
            .and_then(|text| {
                portfolio::split_frontmatter(&text)
                    .map(|(_, body)| portfolio::body_has_heading(body, heading))
            })
            .unwrap_or(false);
        if !ready {
            return refuse(input.not_ready);
        }
    }
    let record = match DoorRecord::resolved(&main) {
        Ok(record) => record,
        Err(code) => return refuse(&code),
    };
    let address = format!("discussion:{item}");
    match portfolio::claim_planner_on_record(&record, &address, &head, &machine, input) {
        Ok(portfolio::PlannerClaim::Claim) => say(json!({ "claim": "claimed" }), 0),
        Ok(portfolio::PlannerClaim::Ours) => say(json!({ "claim": "ours" }), 0),
        Ok(portfolio::PlannerClaim::Refused(code)) | Err(code) => refuse(&code),
    }
}

/// A backlog row id: `p-` and ten base32 characters.
pub(super) fn is_row_id(id: &str) -> bool {
    id.strip_prefix("p-").is_some_and(|rest| {
        rest.len() == 10 && rest.bytes().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7'))
    })
}

/// The one `plans/backlog/<id>-*.md` of the main checkout: `row-not-found` for none, `claim-usage` for several.
fn backlog_row_path(main: &Path, id: &str) -> Result<String, &'static str> {
    let prefix = format!("{id}-");
    let entries = std::fs::read_dir(main.join("plans/backlog")).map_err(|_| "row-not-found")?;
    let mut found: Vec<String> = entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(&prefix) && name.ends_with(".md"))
        .collect();
    match found.len() {
        0 => Err("row-not-found"),
        1 => Ok(format!("plans/backlog/{}", found.remove(0))),
        _ => Err("claim-usage"),
    }
}
