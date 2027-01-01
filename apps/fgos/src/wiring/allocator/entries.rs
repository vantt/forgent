//! The host's side of supervision's `allocator::entries`: the claims as the record holds them, and the phase a
//! claim is taken for. The claim door calls this after each claim it serves, so no start path writes entries of its
//! own; each keeper run calls it again and adopts what a killed process or a failed write left out.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use fgos_supervision::allocator::entries::{self, Held};
use fgos_supervision::allocator::ports::{Ledger, PortError};
use fgos_supervision::allocator::snapshot::Phase;
use fgos_supervision::ledger::{FailReason, PhaseKey, WORK_FAILED};
use fgos_supervision::portfolio::{self, Plan};
use fgos_supervision::pull_order::{self, Work};
use fgos_work_item::model::view::{same_artifact, View};
use fgos_workflow::definition::CatalogEntry;
use fgos_workflow::records::phase_of;

use super::super::{backlog_host, supervision};
use super::items::{claim_ref, DEFAULT_DOMAIN};
use super::ledger::AllocationLedger;
use super::phases::{self, UNROUTED};

/// The claims of the record on phase addresses, each with its holder. A claim of closed work is left out: the machine
/// that took it may never give it back.
pub(super) fn claims(view: &View) -> (Vec<Held>, Vec<String>) {
    let mut claims: Vec<Held> = Vec::new();
    let mut holders = Vec::new();
    for (address, artifact) in &view.artifacts {
        let Some(claim) = &artifact.claim else {
            continue;
        };
        if !(address.starts_with("plan:") || address.starts_with("discussion:"))
            || portfolio::work_closed(artifact.status.as_deref())
        {
            continue;
        }
        let held = claim_ref(claim);
        // Two forms of one address name one claim.
        if !claims
            .iter()
            .any(|c| c.claim == held && same_artifact(&c.artifact, address))
        {
            claims.push(Held {
                artifact: address.clone(),
                claim: held,
                machine: claim.host.clone(),
            });
            holders.push(claim.holder.clone());
        }
    }
    (claims, holders)
}

/// What names the phase of a claim: the plans and work items, read once, and the routes of each domain asked for.
pub(super) struct Named {
    plans: Vec<Plan>,
    work: Work,
    routes: RefCell<BTreeMap<String, Rc<phases::DomainRoutes>>>,
}

/// The workflow a domain's routes name for the artifact under claim. A head whose persona runs another workflow of
/// the domain than the route's, and only one, is in that one.
fn workflow_of(
    read: &phases::DomainRoutes,
    domain: &str,
    facts: fgos_workflow::records::ItemFacts,
    holder: &str,
) -> String {
    let Ok((routes, catalog)) = read else {
        return UNROUTED.to_owned();
    };
    let read = phase_of(&facts, routes, catalog);
    let persona = portfolio::claim_persona(holder);
    let runs =
        |runner: &serde_json::Value| runner["kind"] == "role" && runner["ref"].as_str() == persona;
    if persona.is_some() && !read.runner.as_ref().is_some_and(runs) {
        let of_persona: Vec<&CatalogEntry> = catalog
            .iter()
            .filter(|e| e.source.owning_domain.as_deref() == Some(domain))
            .filter(|e| e.workflow.get("runner").is_some_and(runs))
            .collect();
        if let [only] = of_persona[..] {
            return only.id.clone();
        }
    }
    read.phase.unwrap_or_else(|| UNROUTED.to_owned())
}

impl Named {
    pub(super) fn read(main: &Path) -> Result<Self, String> {
        let (plans, work, _) = supervision::plans_and_work(main)?;
        Ok(Self {
            plans,
            work,
            routes: RefCell::default(),
        })
    }

    fn routes(&self, main: &Path, domain: &str) -> Rc<phases::DomainRoutes> {
        self.routes
            .borrow_mut()
            .entry(domain.to_owned())
            .or_insert_with(|| Rc::new(supervision::domain_routes(main, domain)))
            .clone()
    }

    fn phase(&self, main: &Path, address: &str, holder: &str) -> PhaseKey {
        let (kind, name) = address.split_once(':').unwrap_or(("", address));
        let row = |id: &str| self.work.view.items.get(id);
        let (item, key, artifact, status, fast) = if kind == "plan" {
            let plan = self.plans.iter().find(|p| p.dir == name);
            let item = plan
                .and_then(|p| pull_order::plan_items(p, &self.work).into_iter().next())
                .map_or(name.to_owned(), |i| i.id.clone());
            // A running plan is in the phase a ready one stands in front of.
            let status = match plan.map(|p| p.status.as_str()) {
                Some("running") | None => "ready",
                Some(status) => status,
            };
            let fast = plan.is_some_and(Plan::is_fast);
            (item, name.to_owned(), "plan", status.to_owned(), fast)
        } else if row(name).is_some() {
            (
                name.to_owned(),
                name.to_owned(),
                "item",
                "init".to_owned(),
                false,
            )
        } else {
            let dir = self
                .work
                .discussions
                .keys()
                .find(|dir| {
                    *dir == name
                        || super::super::portfolio::discussion_id(dir).as_deref() == Some(name)
                })
                .map_or(name, String::as_str);
            let item = self
                .work
                .discussions
                .get(dir)
                .and_then(|ids| ids.first())
                .map_or(name, String::as_str);
            let status = self
                .work
                .discussion_status
                .get(dir)
                .map_or("open", String::as_str);
            (
                item.to_owned(),
                dir.to_owned(),
                "discussion",
                status.to_owned(),
                false,
            )
        };
        let found = row(&item);
        let domain = found
            .map(|i| i.domain.as_str())
            .filter(|d| !d.is_empty())
            .unwrap_or(DEFAULT_DOMAIN);
        let mut facts = supervision::seam_item(&key, artifact, &status, found);
        // The claim is won: a ceiling no longer stands in front of this phase.
        facts.ceiling = None;
        if fast {
            facts.work_type = "fast".to_owned();
        }
        PhaseKey {
            item,
            workflow: workflow_of(&self.routes(main, domain), domain, facts, holder),
            artifact: address.to_owned(),
        }
    }

    /// Every item the claim of `address` stands for: a plan answers each of its rows.
    fn items_of<'a>(&'a self, address: &str, phase: &'a PhaseKey) -> Vec<&'a str> {
        let plan = address.strip_prefix("plan:");
        let items: Vec<&str> = self
            .plans
            .iter()
            .filter(|p| Some(p.dir.as_str()) == plan)
            .flat_map(|p| pull_order::plan_items(p, &self.work))
            .map(|item| item.id.as_str())
            .collect();
        match items.is_empty() {
            true => vec![&phase.item],
            false => items,
        }
    }
}

/// An item as `(id, domain, goal)`.
pub(super) type Row = (String, String, Option<String>);

impl Named {
    /// The phase a claim of `address` by `holder` would stand for, read as an adopted one is, with the items it works
    /// for. A name the record holds no row of is its own item, in the default domain.
    pub(super) fn phase_of_claim(
        &self,
        main: &Path,
        address: &str,
        holder: &str,
    ) -> Result<(Phase, Vec<Row>), PortError> {
        let key = self.phase(main, address, holder);
        let row = |id: &str| {
            let found = self.work.view.items.get(id);
            let domain = found
                .map(|i| i.domain.clone())
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| DEFAULT_DOMAIN.to_owned());
            (id.to_owned(), domain, found.and_then(|i| i.goal.clone()))
        };
        let items: Vec<Row> = self.items_of(address, &key).into_iter().map(row).collect();
        let domain = row(&key.item).1;
        let routes = self.routes(main, &domain);
        Ok((phases::row_of(&routes, &domain, key.clone())?, items))
    }
}

/// Makes the ledger's open entries agree with the claims of the record, for the machine `machine`. `adopted` marks
/// an entry opened for a claim found held with none; `failed` is the address whose claim was just given back because
/// its work failed. Answers how many records were written.
pub fn settle(
    ledger: &AllocationLedger,
    main: &Path,
    machine: &str,
    adopted: bool,
    failed: Option<&str>,
) -> Result<usize, PortError> {
    let view = backlog_host::view(main, "allocation-entries").map_err(|e| PortError {
        port: "items",
        detail: e.code,
    })?;
    let (claims, holders) = claims(&view);
    let failure = |address: &str| {
        if failed.is_some_and(|f| same_artifact(f, address)) {
            return Some(FailReason::Error);
        }
        let status = view.artifact(address).and_then(|a| a.status.as_deref());
        (status == Some("withdrawn")).then_some(FailReason::Cancelled)
    };
    let facts = entries::Facts {
        machine,
        claims: &claims,
        same: &same_artifact,
        failure: &failure,
        adopted,
    };
    let named: OnceCell<Named> = OnceCell::new();
    let mut unreadable = None;
    let written = ledger.append(&mut |state| {
        entries::settle(state, &facts, &mut |held| {
            if named.get().is_none() {
                match Named::read(main) {
                    Ok(read) => {
                        let _ = named.set(read);
                    }
                    Err(why) => unreadable = Some(why),
                }
            }
            let at = claims.iter().position(|c| c == held)?;
            Some(named.get()?.phase(main, &held.artifact, &holders[at]))
        })
    })?;
    match unreadable {
        Some(detail) => Err(PortError {
            port: "items",
            detail,
        }),
        None => Ok(written.len()),
    }
}

/// After the claim door served `address`: `released` is the reason of a release. A write that fails is left to the
/// next keeper run, which settles again; the claim stands either way.
pub fn after_claim(root: &Path, state: &Path, address: &str, released: Option<&str>) {
    let main = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let Ok(machine) = supervision::machine_id() else {
        return;
    };
    let Ok(Some(ledger)) = AllocationLedger::open(&main, state, &supervision::writer()) else {
        return;
    };
    let failed = released
        .filter(|reason| reason.starts_with(WORK_FAILED))
        .map(|_| address);
    let _ = settle(&ledger, &main, &machine, false, failed);
}
