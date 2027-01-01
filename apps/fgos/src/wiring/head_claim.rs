//! The claim on origin a start takes before anything of it exists, and the giving back of it. A planner or shaper
//! head claims its discussion or row before its worktree and session; a discovery claims its row before its case and
//! worker. A head that opens on a row and finds the discussion already there claims both, both or none. A claim ends
//! when its work ends: the start gives a discovery's back itself, and each keeper run gives back what this machine
//! still holds of work that is over, so a killed process leaves nothing for good.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fgos_git::{Inspect, PathValue, RefValue};
use fgos_process::facts::{judge_here, Record, Verdict};
use fgos_supervision::portfolio::{self, ArtifactRecord, PlannerClaim, PlannerInput};
use fgos_work_item::model::view::{same_artifact, short_address};
use fgos_work_item::ClaimHolder;
use serde_json::{json, Value};

use super::backlog_door::{refusal_text, GitClaims, JUDGED_CHANGED};
use super::backlog_host;
use super::portfolio::Judged;
use super::supervision::{machine_id, DoorRecord};
use fgos_supervision::ledger::WORK_FAILED;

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

/// Whether origin holds a claim of `address`. An origin that cannot be read holds none that is known.
pub(super) fn claimed_at_origin(root: &Path, address: &str) -> bool {
    use fgos_work_item::ClaimRef;
    machine_id()
        .and_then(|me| origin_refs(&main_of(root), &me))
        .is_ok_and(|refs| matches!(refs.read_holder(address), Ok(Some(_))))
}

/// The addresses origin holds a claim ref of, read together, each with whether its claim can be read.
pub(super) struct OriginClaims(BTreeMap<String, bool>);

impl OriginClaims {
    /// Whether [`claimed_at_origin`] of `address` would answer yes: a claim under its own name, or for a discussion
    /// asked by its directory, under the short one. An unreadable claim of its own name is not passed over for the
    /// short one.
    pub(super) fn holds(&self, address: &str) -> bool {
        let readable = self
            .0
            .get(address)
            .or_else(|| self.0.get(&short_address(address)?));
        readable == Some(&true)
    }
}

/// Every claim of origin in one listing. An origin that cannot be read holds none that is known.
pub(super) fn claims_at_origin(root: &Path) -> OriginClaims {
    let listed = machine_id()
        .and_then(|me| origin_refs(&main_of(root), &me))
        .and_then(|refs| {
            refs.claim_refs_on_origin(|_| true)
                .map_err(|r| refusal_text(&r))
        });
    OriginClaims(
        listed
            .unwrap_or_default()
            .into_iter()
            .map(|(address, held)| (address, held.is_some()))
            .collect(),
    )
}

/// The claim origin holds of `address`, `None` when it holds none.
pub(super) fn origin_holder(
    root: &Path,
    machine: &str,
    address: &str,
) -> Result<Option<ClaimHolder>, String> {
    use fgos_work_item::ClaimRef;
    origin_refs(&main_of(root), machine)?
        .read_holder(address)
        .map_err(|r| refusal_text(&r))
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
    let held = origin_holder(&main, &me, &address).ok()??;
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

/// The discussions of the project as `role`'s claims say: its own, and those another holds now.
#[derive(Debug, Clone, Default)]
pub(super) struct DiscussionClaims {
    own: Vec<String>,
    others: Vec<String>,
}

// The test crates that mount the backlog door include this file without the heads that ask.
#[allow(dead_code)]
impl DiscussionClaims {
    fn names(addresses: &[String], dir: &str) -> bool {
        let address = format!("discussion:{dir}");
        addresses.iter().any(|held| same_artifact(held, &address))
    }

    /// Whether the discussion directory `dir` is the role's own: it holds the claim, or held it last and nobody holds
    /// it now.
    pub(super) fn owns(&self, dir: &str) -> bool {
        Self::names(&self.own, dir)
    }

    pub(super) fn held_by_another(&self, dir: &str) -> bool {
        Self::names(&self.others, dir)
    }
}

/// What the claims of origin and the record say about the discussions of `role`. A directory is never a head's own
/// for naming its row. `Err` when either cannot be read: doubt never reads as own, nor as free.
pub(super) fn discussion_claims(root: &Path, role: &str) -> Result<DiscussionClaims, String> {
    let main = main_of(root);
    let me = machine_id()?;
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let discussion = |address: &str| {
        address
            .strip_prefix("discussion:")
            .is_some_and(|name| !is_row_id(name))
    };
    let mut claims = DiscussionClaims::default();
    let has_origin = fgos_git::GitDriver::open_at(&main)
        .ok()
        .flatten()
        .is_some_and(|(driver, repo)| Inspect::remote_url(&driver, &repo, "origin").is_ok());
    if has_origin {
        let held = origin_refs(&main, &me)?
            .claims_on_origin(discussion)
            .map_err(|r| refusal_text(&r))?;
        for (address, held) in held {
            if held.host == me && held.holder == role {
                claims.own.push(address);
            } else {
                claims.others.push(address);
            }
        }
    }
    for address in backlog_host::discussions_last_claimed_by(&main, role, &me, &writer)? {
        if discussion(&address)
            && !claims
                .others
                .iter()
                .any(|held| same_artifact(held, &address))
        {
            claims.own.push(address);
        }
    }
    Ok(claims)
}

/// The discussion input of the head of `persona` on work of `domain`, read from the workflow it runs: `when_shaping`
/// for one whose workflow takes an open discussion, else none.
fn shaping_input(
    main: &Path,
    persona: &str,
    domain: &str,
    when_shaping: &'static PlannerInput,
) -> Option<&'static PlannerInput> {
    super::workflow_laws::runs_open_discussion(main, crate::active_payload_root, persona, domain)
        .then_some(when_shaping)
}

/// The domain the record holds for backlog row `row`, empty when it holds none.
fn row_domain(main: &Path, row: &str) -> String {
    backlog_host::view(main, "claim-domain")
        .ok()
        .and_then(|view| view.items.get(row).map(|item| item.domain.clone()))
        .unwrap_or_default()
}

/// The domain the discussion in directory `dir` belongs to, as its file says; a file this checkout does not hold yet
/// is a new one of the row the head `role` is named after.
fn discussion_domain(main: &Path, dir: &str, role: &str) -> String {
    let file = main.join(format!("plans/discussions/{dir}/DISCUSSION.md"));
    match std::fs::read_to_string(file) {
        Ok(text) => super::head_relay::frontmatter_field(&text, "domain"),
        Err(_) => role
            .len()
            .checked_sub(12)
            .and_then(|at| role.get(at..))
            .filter(|row| is_row_id(row))
            .map(|row| row_domain(main, row))
            .unwrap_or_default(),
    }
}

/// Takes the claim of the discussion in directory `dir` for the head `role`, before anything of it is published: also
/// of one its work has just settled or paused. `Err` is the refusal's code and detail.
#[allow(dead_code)]
pub(super) fn claim_discussion(
    root: &Path,
    dir: &str,
    persona: &str,
    role: &str,
) -> Result<(), (String, String)> {
    let main = main_of(root);
    let plain = |code: String| (code, String::new());
    let machine = machine_id().map_err(plain)?;
    let record = DoorRecord::resolved(&main).map_err(plain)?;
    let domain = discussion_domain(&main, dir, role);
    let Some(input) = shaping_input(&main, persona, &domain, &portfolio::PUBLISH_INPUT) else {
        return Err(plain("discussion-not-shaped-here".to_owned()));
    };
    // A start claims by the directory's name, a land by the discussion's id: asked by the name, origin answers for
    // both, so a claim another holds under either is seen and one this head holds is kept.
    if let Some(held) =
        origin_holder(&main, &machine, &format!("discussion:{dir}")).map_err(plain)?
    {
        return match not_held_as(&machine, role, &held.host, &held.holder) {
            Some(code) => Err(plain(code)),
            None => Ok(()),
        };
    }
    let id = portfolio::discussion_id(dir);
    let wanted = Wanted {
        address: format!("discussion:{}", id.as_deref().unwrap_or(dir)),
        input,
        base: None,
    };
    claim_all(&record, role, &machine, &[wanted])
        .map(drop)
        .map_err(|refused| (refused.code, refused.detail))
}

/// Who holds the claim of a backlog row, as one head asks it. `base` is what the claim says the holder's work stands
/// on: the discussion it was bound to when it took the row, `None` for the bare row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RowClaim {
    Free,
    /// Origin holds the claim for this head.
    Ours {
        base: Option<String>,
    },
    /// The record names this head and origin holds no claim: nothing is reserved until the claim is taken again. The
    /// binding still stands.
    Lapsed {
        base: Option<String>,
    },
    /// Another holds it, by the record, the pin or origin: the door's refusal text.
    Held(String),
}

impl RowClaim {
    /// The discussion directory this head was bound to when it took the row, `None` when it holds the bare row.
    pub(super) fn bound_discussion(&self) -> Option<&str> {
        match self {
            RowClaim::Ours { base } | RowClaim::Lapsed { base } => bound_to(base.as_deref()),
            RowClaim::Free | RowClaim::Held(_) => None,
        }
    }
}

fn bound_to(base: Option<&str>) -> Option<&str> {
    base?.strip_prefix("discussion:")
}

/// What the record and origin say together, each claim as `(host, holder, base)`. Either one naming another holder is
/// a refusal; only origin's makes it ours.
pub(super) fn judge_row(
    me: &str,
    role: &str,
    recorded: Option<(&str, &str, Option<&str>)>,
    on_origin: Option<(&str, &str, Option<&str>)>,
) -> RowClaim {
    for (host, held, _) in recorded.iter().chain(&on_origin) {
        if let Some(why) = not_held_as(me, role, host, held) {
            return RowClaim::Held(why);
        }
    }
    let owned = |base: Option<&str>| base.filter(|b| !b.is_empty()).map(str::to_owned);
    match (on_origin, recorded) {
        (Some((_, _, base)), _) => RowClaim::Ours { base: owned(base) },
        (None, Some((_, _, base))) => RowClaim::Lapsed { base: owned(base) },
        (None, None) => RowClaim::Free,
    }
}

/// The claim of `row` as `role` sees it, read only, from the record and from origin. Either one that cannot be read is
/// an `Err`: doubt about the holder never reads as free.
pub(super) fn row_claim(root: &Path, row: &str, role: &str) -> Result<RowClaim, String> {
    let main = main_of(root);
    let me = machine_id()?;
    let address = discovery_address(row);
    let view = backlog_host::view(&main, "row-claim").map_err(|e| e.code)?;
    let recorded = view.claim_of(&address);
    if recorded.is_none() {
        let pins = backlog_host::Pins::read(&main);
        if let Some(pin) = pins.of(&view, &address).filter(|pin| *pin != me) {
            return Ok(RowClaim::Held(fgos_work_item::held_other_machine_text(
                &pin,
            )));
        }
    }
    let on_origin = origin_holder(&main, &me, &address)?;
    Ok(judge_row(
        &me,
        role,
        recorded.map(|c| (c.host.as_str(), c.holder.as_str(), c.base.as_deref())),
        on_origin
            .as_ref()
            .map(|c| (c.host.as_str(), c.holder.as_str(), Some(c.base.as_str()))),
    ))
}

/// Gives back the claim of `address` this machine holds as `holder`: adopted into the record first when only origin
/// holds it, then released through the door.
fn release(
    record: &DoorRecord,
    address: &str,
    holder: &str,
    recorded: bool,
    reason: &str,
    judged: Option<Judged>,
) -> Result<(), String> {
    if !recorded {
        let call = super::portfolio::DoorCall {
            sub: "claim".to_owned(),
            positional: vec![address.to_owned()],
            holder: Some(holder.to_owned()),
            why: Some("release-unrecorded".to_owned()),
            judged: judged.clone(),
            ..Default::default()
        };
        record.call(&call).map_err(DoorRecord::text)?;
    }
    let call = super::portfolio::DoorCall {
        sub: "claim".to_owned(),
        positional: vec![address.to_owned()],
        holder: Some(holder.to_owned()),
        release: true,
        reason: Some(reason.to_owned()),
        judged,
        ..Default::default()
    };
    record.call(&call).map(drop).map_err(DoorRecord::text)
}

/// The reason a claim whose work ended is given back with.
const WORK_ENDED: &str = "work-ended";

/// Gives back the discovery claim of `item` this machine holds, as every end of a discovery does; `failed` when
/// the discovery did not end its work.
pub(super) fn release_discovery(root: &Path, item: &str, failed: bool) -> Result<(), String> {
    let main = main_of(root);
    let me = machine_id()?;
    let address = discovery_address(item);
    let holder = portfolio::discovery_holder(item);
    let view = backlog_host::view(&main, "discovery-release").map_err(|e| e.code)?;
    let recorded = match view.claim_of(&address) {
        Some(claim) if claim.host == me && claim.holder == holder => true,
        Some(_) => return Ok(()),
        None => {
            let held = origin_holder(&main, &me, &address)?;
            if !held.is_some_and(|held| held.host == me && held.holder == holder) {
                return Ok(());
            }
            false
        }
    };
    let reason = if failed { WORK_FAILED } else { WORK_ENDED };
    let record = DoorRecord::resolved(&main)?;
    release(&record, &address, &holder, recorded, reason, None)
}

/// The claims origin holds that the record names no claim of, under any form of the address: a write was cut off
/// between the ref and the record, or the record has not reached this machine yet.
pub(super) fn unrecorded_claims(
    root: &Path,
    recorded: &BTreeSet<String>,
) -> Result<Vec<portfolio::HeldClaim>, String> {
    Ok(unrecorded_holders(root, recorded)?
        .into_iter()
        .map(|(address, held)| portfolio::HeldClaim {
            address,
            holder: held.holder,
            host: held.host,
            pin: None,
        })
        .collect())
}

/// [`unrecorded_claims`] with all each ref says of its claim.
fn unrecorded_holders(
    root: &Path,
    recorded: &BTreeSet<String>,
) -> Result<Vec<(String, ClaimHolder)>, String> {
    origin_refs(&main_of(root), &machine_id()?)?
        .claims_on_origin(|address| !recorded.iter().any(|known| same_artifact(known, address)))
        .map_err(|r| refusal_text(&r))
}

/// Whether a head of the persona `holder` names opens on rows, as the workflows of the project say. Asked of no one
/// row: a claim taken stays judged by its discussions also after its row is retyped.
fn holds_rows_for_discussions(main: &Path, holder: &str) -> bool {
    portfolio::claim_persona(holder).is_some_and(|persona| {
        super::workflow_laws::row_opening(main, crate::active_payload_root, persona, None).is_some()
    })
}

/// The recorded status of every discussion the claim of `row` stands on: the one it was bound to and each one its
/// holder claimed while holding it.
fn row_discussion_statuses(
    main: &Path,
    machine: &str,
    address: &str,
    holder: &str,
    artifacts: &BTreeMap<String, portfolio::ArtifactFacts>,
) -> Result<Vec<Option<String>>, String> {
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let base = match origin_holder(main, machine, address)? {
        Some(held) => Some(held.base),
        None => backlog_host::view(main, "row-release")
            .map_err(|e| e.code)?
            .claim_of(address)
            .and_then(|claim| claim.base.clone()),
    };
    let mut discussions: BTreeSet<String> =
        backlog_host::discussions_claimed_since(main, address, holder, &writer)?
            .into_iter()
            .collect();
    if let Some(dir) = bound_to(base.as_deref()) {
        discussions.insert(format!("discussion:{dir}"));
    }
    Ok(discussions
        .iter()
        .map(|claimed| portfolio::discussion_status_on_record(artifacts, claimed))
        .collect())
}

/// How long one side waits for the other: the keeper holds the lock across a give-back, which reaches origin.
const CLAIM_LOCK_WAIT_MS: u64 = 120_000;

/// The lock that makes the claims of the head `role` one interval with its land: the keeper holds it from its look for
/// a running land to the end of a give-back, a land's runner while it takes its claims again. `None` for a holder that
/// is no head, which lands nothing.
pub(super) fn claim_lock(
    root: &Path,
    role: &str,
) -> Result<Option<fgos_holder_lock::Handle>, String> {
    use fgos_holder_lock::{Acquire, Mode, Resource, Wait};
    let Ok(dir) = fgos_run_supervisor::head_ticket::ticket_dir(&main_of(root), role) else {
        return Ok(None);
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("claim-lock-unwritable: {e}"))?;
    let resource = Resource::new("head-claims", dir.join("claims.lock"));
    match fgos_holder_lock::acquire(&resource, Mode::Ex, Wait::Ms(CLAIM_LOCK_WAIT_MS), 1_000) {
        Acquire::Acquired(held) => Ok(Some(held)),
        _ => Err("claim-lock-busy".to_owned()),
    }
}

/// Whether a land of the head `holder` still runs: its ticket is `running` and names a runner that is not known dead.
/// A ticket with no runner yet keeps nothing: its runner takes the claims again before it lands.
fn publishing(main: &Path, holder: &str) -> bool {
    use fgos_run_supervisor::head_ticket;
    let Ok(dir) = head_ticket::ticket_dir(main, holder) else {
        return false;
    };
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
        .filter_map(|e| head_ticket::read_file(&e.path()))
        .any(|ticket| {
            let runner = &ticket["runner"];
            ticket["verb"] == "land"
                && ticket["state"] == "running"
                && runner.is_object()
                && judge_here(&Record::from_json(runner)) != Verdict::Dead
        })
}

/// Whether no session of `role` lives or may still be starting. What cannot be judged is a head.
fn no_head(main: &Path, role: &str) -> bool {
    let pending = super::supervision::head_target(role).is_none_or(|(persona, name)| {
        super::head_session::lineage_of(main, persona, name).map_or(true, |lineage| {
            super::head_session::placement_may_be_pending(&lineage)
        })
    });
    !pending && matches!(super::head_session::identity_holder(role), Ok(None))
}

/// Settles the claims failed starts noted ([`settle_owed`]), then gives back every claim this machine holds of
/// work that is over: any holder's once its plan or discussion is done
/// or withdrawn, a shaper's once its discussion is settled or paused (also when another machine wrote that), a row's
/// held for discussions once every one of them is, a planner's once every plan naming it left the planner's hands and
/// its head is gone, a discovery's once no process runs it. `busy` are the items the keeper just started a discovery
/// of, whose process may not show yet. A claim is kept while its holder's land publishes. Answers what failed, by
/// address.
pub(super) fn release_ended_claims(
    root: &Path,
    plans: &[(Vec<String>, String)],
    busy: &BTreeSet<&str>,
) -> Result<Vec<(String, String)>, String> {
    let main = main_of(root);
    let me = machine_id()?;
    let record = DoorRecord::resolved(&main)?;
    // Before the holders are read: what this gives back is not judged again.
    let mut failed = settle_owed(&main, &me, &record);
    // Read before the holders: a claim taken between the two reads does not match what is judged, so it stays.
    let seen = backlog_host::view(&main, "claim-release").map_err(|e| e.code)?;
    let artifacts = record.artifacts()?;
    // By address: the holder, whether the record holds the claim, and its id and epoch.
    let mut own = BTreeMap::new();
    let recorded: BTreeSet<String> = artifacts
        .iter()
        .filter(|(_, facts)| facts.host.is_some())
        .map(|(address, _)| address.clone())
        .collect();
    for (address, facts) in &artifacts {
        if let (Some(holder), Some(true)) =
            (&facts.holder, facts.host.as_ref().map(|host| *host == me))
        {
            if let Some(claim) = seen.claim_of(address) {
                let identity = (claim.id.clone(), claim.epoch);
                own.insert(address.clone(), (holder.clone(), true, identity));
            }
        }
    }
    for (address, held) in unrecorded_holders(&main, &recorded)? {
        if held.host == me {
            let identity = (Some(held.id).filter(|id| !id.is_empty()), held.epoch);
            own.insert(address, (held.holder, false, identity));
        }
    }
    let plans: Vec<(&[String], &str)> = plans
        .iter()
        .map(|(source, status)| (source.as_slice(), status.as_str()))
        .collect();
    for (address, (holder, known, claim)) in own {
        let status = portfolio::discussion_status_on_record(&artifacts, &address);
        let closed = portfolio::work_closed(status.as_deref());
        let of_a_row = address.strip_prefix("discussion:").is_some_and(is_row_id);
        let ended = |artifacts: &BTreeMap<String, portfolio::ArtifactFacts>| {
            let status = portfolio::discussion_status_on_record(artifacts, &address);
            Ok(if portfolio::work_closed(status.as_deref()) {
                true
            } else if let Some(item) = holder.strip_prefix("discover:") {
                !busy.contains(item) && !super::item_discovery::discovery_running(&main, item)
            } else if of_a_row && holds_rows_for_discussions(&main, &holder) {
                // A row has no status of its own: its discussions say when it is over.
                portfolio::row_claim_ended(&row_discussion_statuses(
                    &main, &me, &address, &holder, artifacts,
                )?)
            } else if portfolio::shaper_claim_ended(&holder, status.as_deref()) {
                true
            } else {
                portfolio::planner_claim_ended(&address, &holder, &plans)
                    && matches!(super::head_session::identity_holder(&holder), Ok(None))
            })
        };
        match portfolio::still_ended(&record, &artifacts, &ended) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(why) => {
                failed.push((address, why));
                continue;
            }
        }
        let _lock = match claim_lock(&main, &holder) {
            Ok(lock) => lock,
            Err(why) => {
                failed.push((address, why));
                continue;
            }
        };
        // A claim is held for as long as its holder's land publishes: it is given back on a later pass.
        if publishing(&main, &holder) {
            continue;
        }
        // A discovery still claimed with no process was cut off.
        let reason = match !closed && holder.starts_with("discover:") {
            true => WORK_FAILED,
            false => WORK_ENDED,
        };
        let judged = Judged { claim, status };
        match release(&record, &address, &holder, known, reason, Some(judged)) {
            // Changed since it was judged: the next run judges it again.
            Err(why) if why != JUDGED_CHANGED => failed.push((address, why)),
            _ => {}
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
    // A discovery is its own process and waits out whoever is fetching.
    Ok(origin_discussions(root, None)?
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
pub(super) fn origin_discussions(
    root: &Path,
    budget: Option<std::time::Duration>,
) -> Result<Vec<(String, String)>, String> {
    let main = main_of(root);
    let writer = fgos_identity::resolve::resolve_current().id.to_string();
    let tracking = super::branch_refresh::fetch_trunk(&main, &writer, budget)?;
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

/// One claim a head's start asks for.
#[derive(Clone)]
struct Wanted {
    address: String,
    input: &'static PlannerInput,
    base: Option<String>,
}

/// The reason a claim is given back with when the start that took it failed.
const START_REFUSED: &str = "start-refused";

/// A claim refused: the code, the detail, and what the call had taken and could not give back.
struct ClaimsRefused {
    code: String,
    detail: String,
    kept: Vec<String>,
}

/// Gives back each of `addresses`, which a start of `head` took, last first. `Err` is each one that stays, with why.
fn release_taken(
    record: &DoorRecord,
    head: &str,
    addresses: &[&str],
) -> Result<(), Vec<(String, String)>> {
    let kept: Vec<(String, String)> = addresses
        .iter()
        .rev()
        .filter_map(|address| {
            let why = release(record, address, head, true, START_REFUSED, None).err()?;
            Some(((*address).to_owned(), why))
        })
        .collect();
    if kept.is_empty() {
        Ok(())
    } else {
        Err(kept)
    }
}

fn not_given_back(kept: &[(String, String)]) -> String {
    kept.iter()
        .map(|(address, why)| format!("{address} was not given back ({why})"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A claim a start took: its address and the claim's own id. A later claim of the same address has another id.
type TakenClaim = (String, String);

/// `addresses`, each with the id of the claim the record holds of it now: asked right after they were taken. The id
/// is empty when the record cannot say.
pub(super) fn taken_claims(root: &Path, addresses: &[String]) -> Vec<TakenClaim> {
    let view = backlog_host::view(&main_of(root), "claim-taken").ok();
    let id_of = |address: &str| view.as_ref()?.claim_of(address)?.id.clone();
    addresses
        .iter()
        .map(|address| (address.clone(), id_of(address).unwrap_or_default()))
        .collect()
}

/// Where the claims a failed start could not give back are noted, in the lineage folder of its head.
fn owed_file(main: &Path, role: &str) -> Option<PathBuf> {
    let (persona, name) = super::supervision::head_target(role)?;
    let lineage = super::head_session::lineage_of(main, persona, name).ok()?;
    Some(lineage.join("claims-owed.json"))
}

/// The claims of `role` a failed start still owes origin.
fn owed(main: &Path, role: &str) -> Vec<TakenClaim> {
    owed_file(main, role)
        .and_then(|file| std::fs::read(file).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Writes what `role` still owes; nothing owed leaves no note.
fn write_owed(main: &Path, role: &str, claims: &[TakenClaim]) -> Result<(), String> {
    let file = owed_file(main, role).ok_or("claim-note-unwritable")?;
    let unwritable = |e: std::io::Error| format!("claim-note-unwritable: {e}");
    if claims.is_empty() {
        return std::fs::remove_file(file).map_err(unwritable);
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(unwritable)?;
    }
    std::fs::write(file, json!(claims).to_string()).map_err(unwritable)
}

/// Notes `claims` as owed by `role`, so the keeper's next run gives them back. A claim of unknown id is not noted:
/// nothing would tell it from a later claim of its address.
fn owe(main: &Path, role: &str, claims: &[TakenClaim]) -> Result<(), String> {
    let (known, unknown): (Vec<_>, Vec<_>) =
        claims.iter().cloned().partition(|(_, id)| !id.is_empty());
    if !known.is_empty() {
        let mut all = owed(main, role);
        all.retain(|(address, _)| !known.iter().any(|(new, _)| new == address));
        all.extend(known);
        write_owed(main, role, &all)?;
    }
    match unknown.is_empty() {
        true => Ok(()),
        false => Err("claim-note-unwritable: the claim's id is not known".to_owned()),
    }
}

/// The head roles that have a note of owed claims.
fn owing_roles(main: &Path) -> Vec<String> {
    std::fs::read_dir(main.join(".fgos/runtime/session-rotation"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| Some(format!("head:{}", entry.file_name().to_str()?)))
        .filter(|role| !owed(main, role).is_empty())
        .collect()
}

/// Whether the claim standing for an address is still the claim `id` that `role` took on machine `me`: origin's
/// claim, or the record's where origin's ref is deleted and the release is still to be written. `None` when origin's
/// claim does not say its id.
fn still_owed(
    me: &str,
    role: &str,
    id: &str,
    recorded: Option<(&str, &str, Option<&str>)>,
    on_origin: Option<&ClaimHolder>,
) -> Option<bool> {
    match on_origin {
        Some(held) if held.id.is_empty() => None,
        Some(held) => Some(held.host == me && held.holder == role && held.id == id),
        None => Some(recorded == Some((me, role, Some(id)))),
    }
}

/// Gives back one claim `role` owes. `Ok(true)` when its note is settled: given back, or the standing claim is
/// another one or none. `Ok(false)` while a head of the role is there or may still be starting.
fn settle_claim(
    main: &Path,
    me: &str,
    record: &DoorRecord,
    role: &str,
    (address, id): &TakenClaim,
) -> Result<bool, String> {
    let on_origin = origin_holder(main, me, address)?;
    let artifacts = record.artifacts()?;
    let view = backlog_host::view(main, "claim-owed").map_err(|e| e.code)?;
    let recorded = view.claim_of(address);
    let stands = still_owed(
        me,
        role,
        id,
        recorded.map(|c| (c.host.as_str(), c.holder.as_str(), c.id.as_deref())),
        on_origin.as_ref(),
    );
    match stands {
        None => return Ok(false),
        Some(false) => return Ok(true),
        Some(true) => {}
    }
    if !no_head(main, role) {
        return Ok(false);
    }
    // What the door judges again before it writes: a claim that replaced this one meanwhile stays.
    let claim = match recorded {
        Some(claim) => (claim.id.clone(), claim.epoch),
        None => (
            Some(id.clone()),
            on_origin.as_ref().map_or(0, |held| held.epoch),
        ),
    };
    let judged = Judged {
        claim,
        status: portfolio::discussion_status_on_record(&artifacts, address),
    };
    let known = recorded.is_some();
    match release(record, address, role, known, START_REFUSED, Some(judged)) {
        Ok(()) => Ok(true),
        Err(why) if why == JUDGED_CHANGED => Ok(false),
        Err(why) => Err(why),
    }
}

/// Gives back what failed starts still owe, and drops each note once it is settled. A note stays while origin or the
/// record cannot be read, while a head of its role lives or may still be starting, and while its holder's land
/// publishes. Answers what failed, by address.
fn settle_owed(main: &Path, me: &str, record: &DoorRecord) -> Vec<(String, String)> {
    let mut failed = Vec::new();
    for role in owing_roles(main) {
        let _lock = match claim_lock(main, &role) {
            Ok(lock) => lock,
            Err(why) => {
                failed.push((role, why));
                continue;
            }
        };
        if publishing(main, &role) {
            continue;
        }
        let mut left = owed(main, &role);
        // Last taken first, as a start gives them back.
        for claim in left.clone().iter().rev() {
            match settle_claim(main, me, record, &role, claim) {
                Ok(true) => {
                    left.retain(|kept| kept != claim);
                    if let Err(why) = write_owed(main, &role, &left) {
                        failed.push((claim.0.clone(), why));
                    }
                }
                Ok(false) => {}
                Err(why) => failed.push((claim.0.clone(), why)),
            }
        }
    }
    failed
}

/// A new start of `role` asked for `wanted` and holds every one of them, so their notes are settled. A note that
/// names the standing claim makes that claim this start's own, added to `taken`: the start gives it back if it fails.
/// The caller holds the role's claim lock.
fn adopt_owed(
    main: &Path,
    role: &str,
    wanted: &[Wanted],
    taken: &mut Vec<String>,
) -> Result<(), String> {
    let (asked, left): (Vec<_>, Vec<_>) = owed(main, role).into_iter().partition(|(noted, _)| {
        wanted
            .iter()
            .any(|claim| same_artifact(&claim.address, noted))
    });
    if asked.is_empty() {
        return Ok(());
    }
    let addresses: Vec<String> = asked.iter().map(|(address, _)| address.clone()).collect();
    for standing in taken_claims(main, &addresses) {
        if asked.contains(&standing) && !taken.contains(&standing.0) {
            taken.push(standing.0);
        }
    }
    write_owed(main, role, &left)
}

/// Notes the claims a failed placing of `role` took and leaves standing: the keeper gives them back once no head of
/// the role is there.
pub(super) fn owe_start(root: &Path, role: &str, claims: &[TakenClaim]) -> Result<(), String> {
    let main = main_of(root);
    let _lock = claim_lock(&main, role)?;
    owe(&main, role, claims)
}

/// Gives back the claims the failed start of the head `role` took. One that stays is noted for the keeper's next run.
/// A claim whose holder's land still publishes is left to that land.
pub(super) fn give_back_start(
    root: &Path,
    role: &str,
    claims: &[TakenClaim],
) -> Result<(), String> {
    let main = main_of(root);
    let noted = |claims: &[TakenClaim], why: String| match owe(&main, role, claims) {
        Ok(()) => why,
        Err(unnoted) => format!("{why}; {unnoted}"),
    };
    let _lock = claim_lock(&main, role).map_err(|why| noted(claims, why))?;
    if publishing(&main, role) {
        return Ok(());
    }
    let record = DoorRecord::resolved(&main).map_err(|why| noted(claims, why))?;
    let taken: Vec<&str> = claims.iter().map(|(address, _)| address.as_str()).collect();
    release_taken(&record, role, &taken).map_err(|kept| {
        let stay: Vec<TakenClaim> = claims
            .iter()
            .filter(|(address, _)| kept.iter().any(|(stays, _)| stays == address))
            .cloned()
            .collect();
        noted(&stay, not_given_back(&kept))
    })
}

/// Takes every claim of `wanted`, in order, or none: when one is refused, those this call took are given back, and one
/// the head already held is kept. `Ok` names those taken now.
fn claim_all(
    record: &DoorRecord,
    head: &str,
    machine: &str,
    wanted: &[Wanted],
) -> Result<Vec<String>, ClaimsRefused> {
    let mut taken: Vec<&str> = Vec::new();
    for claim in wanted {
        let code = match portfolio::claim_head_on_record(
            record,
            &claim.address,
            head,
            machine,
            claim.input,
            claim.base.as_deref(),
        ) {
            Ok(PlannerClaim::Claim) => {
                if !taken.contains(&claim.address.as_str()) {
                    taken.push(&claim.address);
                }
                continue;
            }
            Ok(PlannerClaim::Ours) => continue,
            Ok(PlannerClaim::Refused(code)) | Err(code) => code,
        };
        let mut detail = record.take_refused_detail().unwrap_or_default();
        let mut kept = Vec::new();
        if let Err(stay) = release_taken(record, head, &taken) {
            detail.push_str(&format!("; {}", not_given_back(&stay)));
            kept = stay.into_iter().map(|(address, _)| address).collect();
        }
        return Err(ClaimsRefused { code, detail, kept });
    }
    Ok(taken.into_iter().map(str::to_owned).collect())
}

/// `fgos internal claim-head [--discussion <dir>] [--row <id>] --head <head role> [--wait-ms <n>] --json`: takes the
/// claim of a planner or shaper head through the work-item door (the record's claim fact plus its claim ref; no file
/// is written and nothing is committed). `--discussion` takes a settled discussion for a planner, an unsettled one for
/// a shaper; `--row` takes a proposed backlog row, for a planner one with its `Done when` heading, read after
/// catching up with origin's backlog rows. A head that opens on rows (its workflow says so) may name both: the row is
/// claimed first and records the discussion, and both are claimed or neither. Prints one JSON line:
/// `{"claim":"claimed","taken":["<address>", ..]}` or `{"claim":"ours"}` (exit 0), or
/// `{"code":"<refusal>","detail":"<text>"}` (exit 1). A claim held by another machine answers
/// `held-other-machine:<host>`.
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
    if dir.as_deref().is_some_and(|dir: &str| {
        dir.is_empty() || dir.contains(['/', '\\']) || dir.starts_with('.')
    }) || row.as_deref().is_some_and(|row| !is_row_id(row))
        || (dir.is_none() && row.is_none())
    {
        return refuse("claim-usage");
    }
    let main = match std::env::current_dir()
        .map_err(|_| "land-root-unreadable")
        .and_then(|cwd| fgos_git::main_checkout_root(&cwd).map_err(|_| "land-root-unreadable"))
    {
        Ok(Some(main)) => main,
        Ok(None) => return refuse("land-root-not-a-repository"),
        Err(code) => return refuse(code),
    };
    let persona = portfolio::claim_persona(&head);
    let opens_rows = persona.is_some_and(|persona| {
        super::workflow_laws::row_opening(
            &main,
            crate::active_payload_root,
            persona,
            row.as_deref(),
        )
        .is_some()
    });
    if dir.is_some() && row.is_some() && !opens_rows {
        return refuse("claim-usage");
    }
    let domain = match (&row, &dir) {
        (Some(row), _) => row_domain(&main, row),
        (None, Some(dir)) => discussion_domain(&main, dir, &head),
        (None, None) => String::new(),
    };
    let shaping = persona
        .and_then(|persona| shaping_input(&main, persona, &domain, &portfolio::SHAPER_INPUT));
    let input_of = |kind: &str| -> Option<&'static PlannerInput> {
        if opens_rows && kind == "backlog" {
            Some(&portfolio::UNSHAPED_ROW_INPUT)
        } else if let Some(shaping) = shaping {
            Some(shaping).filter(|i| i.kind == kind)
        } else {
            portfolio::PLANNER_INPUTS.iter().find(|i| i.kind == kind)
        }
    };
    let mut wanted = Vec::new();
    for (kind, item) in [("backlog", &row), ("discussion", &dir)] {
        let Some(item) = item else {
            continue;
        };
        let Some(input) = input_of(kind) else {
            return refuse("claim-usage");
        };
        wanted.push(Wanted {
            address: format!("discussion:{item}"),
            input,
            base: (kind == "backlog")
                .then(|| dir.as_ref().map(|dir| format!("discussion:{dir}")))
                .flatten(),
        });
    }
    let machine = match machine_id() {
        Ok(machine) => machine,
        Err(code) => return refuse(&code),
    };
    if let Some(row) = &row {
        // The row file name is resolved from this checkout, so read origin's rows first. A failed catch-up is
        // not fatal by itself (the edit below catches up again), but when the row file is then missing the
        // catch-up's refusal is the honest answer, not row-not-found.
        let writer = fgos_identity::resolve::resolve_current().id.to_string();
        let caught = super::session_write_publish::catch_up_main_within(&main, &writer, wait_ms);
        let path = match backlog_row_path(&main, row) {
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
        };
        // A row needs its `Done when` heading, which the record does not hold: the row file's body is read, never
        // its frontmatter. Status and claim come from the record.
        if let Some(input) = input_of("backlog") {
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
        }
    }
    let record = match DoorRecord::resolved(&main) {
        Ok(record) => record,
        Err(code) => return refuse(&code),
    };
    // A keeper pass between the two claims can give the row back while its discussion still reads paused. The claim
    // of the discussion reopened it, so asking once more for the row settles it: origin decides.
    if wanted.len() == 2 {
        wanted.push(wanted[0].clone());
    }
    // One interval with the keeper's give back: a noted claim is either given back before this asks, or this start's.
    let _lock = match claim_lock(&main, &head) {
        Ok(lock) => lock,
        Err(code) => return refuse(&code),
    };
    let claimed =
        claim_all(&record, &head, &machine, &wanted).and_then(|mut taken| {
            match adopt_owed(&main, &head, &wanted, &mut taken) {
                Ok(()) => Ok(taken),
                Err(code) => Err(ClaimsRefused {
                    code,
                    detail: String::new(),
                    kept: taken,
                }),
            }
        });
    match claimed {
        Ok(taken) if taken.is_empty() => say(json!({ "claim": "ours" }), 0),
        Ok(taken) => say(json!({ "claim": "claimed", "taken": taken }), 0),
        Err(refused) => {
            let mut detail = refused.detail;
            if !refused.kept.is_empty() {
                if let Err(why) = owe(&main, &head, &taken_claims(&main, &refused.kept)) {
                    detail.push_str(&format!("; {why}"));
                }
            }
            say(json!({ "code": refused.code, "detail": detail }), 1)
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    // Why no existing test proves it: the claim refs' own tests read one address; this is the lookup in a listing.
    #[test]
    fn a_listed_claim_under_the_short_address_answers_for_the_discussions_directory() {
        let listed = |address: &str| OriginClaims(BTreeMap::from([(address.to_owned(), true)]));
        let short = "discussion:ds-aaaaaaaaaa";
        let long = "discussion:ds-aaaaaaaaaa-door";
        assert!(listed(short).holds(short));
        assert!(listed(short).holds(long));
        assert!(listed(long).holds(long));
        assert!(!listed("discussion:p-aaaaaaaaaa").holds(long));
        let unreadable_long =
            OriginClaims(BTreeMap::from([(long.into(), false), (short.into(), true)]));
        assert!(!unreadable_long.holds(long));
        assert!(unreadable_long.holds(short));
    }

    // Why no existing test proves it: the release tests run with no land; this is what keeps a claim across one.
    #[test]
    fn a_heads_claim_is_held_while_its_land_ticket_runs_and_given_back_after_it() {
        use fgos_run_supervisor::head_ticket;
        let root = fgos_process::test_support::temp_dir()
            .join(format!("fgos-publishing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let role = "head:shaper-t-x";
        assert!(!publishing(&root, role));
        let (file, mut ticket) = head_ticket::create(
            &root,
            role,
            "l1",
            "land",
            &[],
            "fgos",
            "2026-12-29T00:00:00Z",
        )
        .unwrap();
        assert!(!publishing(&root, role), "no runner has taken the ticket");
        let runner = fgos_process::facts::self_identity().unwrap();
        ticket["runner"] = runner.to_record().to_json();
        head_ticket::write(&file, &ticket, false).unwrap();
        assert!(publishing(&root, role));
        ticket["state"] = json!("done");
        head_ticket::write(&file, &ticket, false).unwrap();
        assert!(!publishing(&root, role));
        let _ = std::fs::remove_dir_all(&root);
    }

    // Why no existing test proves it: which of record and origin makes a row's claim this head's, and where the
    // claim binds it, are one rule over the two facts; no file of any worktree enters it.
    #[test]
    fn a_rows_claim_is_ours_only_while_origin_holds_it_and_binds_the_head_where_it_says() {
        let me = "m1";
        let role = "head:shaper-t";
        let held = |base| Some((me, role, base));
        for (recorded, on_origin, expected, bound) in [
            (None, None, RowClaim::Free, None),
            (
                held(Some("discussion:d")),
                None,
                RowClaim::Lapsed {
                    base: Some("discussion:d".to_owned()),
                },
                Some("d"),
            ),
            (
                None,
                held(Some("discussion:d")),
                RowClaim::Ours {
                    base: Some("discussion:d".to_owned()),
                },
                Some("d"),
            ),
            (
                held(None),
                held(Some("")),
                RowClaim::Ours { base: None },
                None,
            ),
            (
                held(None),
                Some(("m2", role, None)),
                RowClaim::Held("held-other-machine:m2".to_owned()),
                None,
            ),
            (
                Some((me, "discover:p-x", None)),
                None,
                RowClaim::Held("held-claimed:discover:p-x".to_owned()),
                None,
            ),
        ] {
            let answer = judge_row(me, role, recorded, on_origin);
            assert_eq!(answer, expected, "{recorded:?} {on_origin:?}");
            assert_eq!(answer.bound_discussion(), bound, "{answer:?}");
        }
    }
}
