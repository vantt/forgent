//! The host's side of the allocator: the adapters of its ports, one file each, the run a keeper makes of it and the
//! entries of running work. Here the facts the adapters share are read once, through the doors that exist; the
//! seat's adapter is `allocator_seat`.

pub mod board;
pub mod conditions;
pub mod entries;
pub mod holds;
pub mod items;
pub mod ledger;
pub mod pause;
pub mod person;
pub mod phases;
pub mod record;
pub mod relay;
pub mod rooms;
pub mod run;
pub mod words;

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use fgos_identity::presence::Offer;
use fgos_supervision::allocator::ports::{Conditions, Items, Person, Phases, PortError, Rooms};
use fgos_supervision::allocator::snapshot::{
    HeavyQueue, Item, Judged, Machine, PersonLoad, Phase, Project,
};
use fgos_supervision::allocator::Decisions;
use fgos_supervision::ledger::{PhaseKey, Wait};
use fgos_supervision::portfolio::{self, HeldClaim, Plan};
use fgos_supervision::pull_order::{self, Work};
use fgos_supervision::{pull_notice, wake};
use fgos_work_item::model::vocabulary::vocabulary;
use fgos_work_item::query::{owner_lens, Filter, LensFacts, OwnerOrder, ValueProjection};

use super::supervision;

/// The work-item record and the plans of one project, read once.
struct Record {
    plans: Vec<Plan>,
    work: Work,
    /// The owner lens over every open item.
    order: OwnerOrder,
}

impl Record {
    fn read(main: &Path) -> Result<Record, String> {
        let (plans, work, incidents) = supervision::plans_and_work(main)?;
        let targets = pull_order::flow_targets(&plans, &work);
        let order = owner_lens(
            &ValueProjection::from_view(work.view.clone(), work.signals.iter().cloned()),
            &LensFacts {
                now: &work.now,
                flow_targets: &targets,
                incidents: &incidents,
            },
            &Filter::default(),
        );
        Ok(Record { plans, work, order })
    }

    /// The items, with the claims origin holds: asked only here, so a reader of the queues asks origin nothing.
    fn items(&self, main: &Path, looking: bool) -> Result<Vec<Item>, PortError> {
        let recorded = self
            .work
            .view
            .artifacts
            .iter()
            .filter(|(_, artifact)| artifact.claim.is_some())
            .map(|(address, _)| address.clone())
            .collect();
        let unrecorded: Vec<HeldClaim> = match super::head_claim::unrecorded_claims(main, &recorded)
        {
            Ok(claims) => claims,
            // A view shows what this clone knows when origin does not answer.
            Err(_) if looking => Vec::new(),
            Err(e) => return Err(port_error("items", e)),
        };
        let pins = super::backlog_host::Pins::read(main);
        let pin_of = |address: &str| pins.of(&self.work.view, address);
        items::Listing {
            plans: &self.plans,
            work: &self.work,
            order: &self.order,
            unrecorded: &unrecorded,
            pin_of: &pin_of,
        }
        .open_items()
    }

    /// What the workflow seam is fed, each with the item it stands for.
    fn fed(&self, main: &Path) -> Vec<phases::Fed> {
        let pull = &self.order;
        let done: Vec<String> = self
            .plans
            .iter()
            .filter(|p| p.status == "done")
            .map(|p| p.dir.clone())
            .collect();
        let verdict = portfolio::admission_verdict(&self.plans, &[]);
        // A ready plan admission would hold for the portfolio or a dependency takes no place in a list.
        let mut of_record: BTreeMap<String, String> = self
            .plans
            .iter()
            .filter(|p| {
                p.status == "ready" && portfolio::admission_hold(p, &done, &verdict).is_none()
            })
            .filter_map(|p| {
                let items = pull_order::plan_items(p, &self.work);
                let item = items
                    .iter()
                    .find(|i| pull_order::reaches(i, pull_order::EXECUTE))
                    .or_else(|| items.first())?;
                Some((p.dir.clone(), item.id.clone()))
            })
            .collect();
        of_record.extend(
            pull_order::open_records(&self.plans, &self.work, pull)
                .into_iter()
                .map(|record| (record.key, record.item)),
        );
        supervision::seam_items(main, &self.plans, &self.work, pull)
            .into_iter()
            .filter_map(|facts| {
                let item = of_record.get(&facts.item)?.clone();
                Some(phases::Fed { item, facts })
            })
            .collect()
    }

    /// Raises what a decision has to tell the owner, then what it says of the items that go ahead of the goal order
    /// and the reminders that follow.
    fn report(&self, main: &Path, decided: &Decisions) {
        let (reports, held) = pull_notice::decision_jumps(&self.order, decided, &self.work.now);
        if reports.is_empty() && decided.notices.is_empty() {
            return;
        }
        let Ok(queue) = supervision::open_queue(main) else {
            return;
        };
        // One event per key: the queue keeps a notice still true from being raised twice. A raise that fails is
        // raised again by the next run.
        let notices = decided.notices.iter().map(|notice| {
            let subject = notice.item.as_deref().unwrap_or("allocator");
            pull_notice::Notice {
                subject: format!("work:{subject}#allocator"),
                reason: notice.text.clone(),
                key: notice.key.clone(),
            }
            .event(&self.work.now)
        });
        let _ = queue.raise(notices.collect());
        if reports.is_empty() {
            return;
        }
        let Ok(limits) = supervision::goal_limits(main) else {
            return;
        };
        let targets = pull_order::flow_targets(&self.plans, &self.work);
        let incidents = wake::incident_items(&queue, &self.work);
        // A raise that fails is raised again by the next run: the queue keeps one per subject.
        wake::report_pull(
            &queue, &limits, &self.work, &targets, &incidents, reports, &held,
        );
    }

    /// The plans, of any status, that name `item`.
    fn plans_of(&self, item: &str) -> Vec<&Plan> {
        let source = self.work.view.items.get(item).map(|i| &i.links.source);
        self.plans
            .iter()
            .filter(|plan| {
                let named = [
                    plan.dir.clone(),
                    format!("plan:{}", plan.dir),
                    format!("plans/{}", plan.dir),
                    format!("plans/{}/plan.md", plan.dir),
                ];
                source.is_some_and(|s| s.iter().any(|s| named.contains(s)))
                    || plan.source.iter().any(|entry| {
                        entry == item
                            || fgos_supervision::discussion_source::discussion_dir(entry)
                                .and_then(|dir| self.work.discussions.get(dir))
                                .is_some_and(|ids| ids.iter().any(|id| id == item))
                    })
            })
            .collect()
    }

    /// The items a plan directory works for.
    fn items_of_plan(&self, dir: &str) -> Vec<String> {
        self.plans
            .iter()
            .filter(|plan| plan.dir == dir)
            .flat_map(|plan| pull_order::plan_items(plan, &self.work))
            .map(|item| item.id.clone())
            .collect()
    }
}

/// The directory of the plan among `dirs` that a land of `branch` serves.
fn plan_of_branch(branch: &str, dirs: &[String]) -> Option<String> {
    let command = fgos_land::land::LandCommand {
        branch: Some(branch.to_owned()),
        ..Default::default()
    };
    let plan = super::land::land_plan(&command, &|| dirs.to_vec())?;
    let dir = plan.strip_prefix("plans/")?;
    dirs.iter().find(|d| *d == dir).cloned()
}

fn project_of(main: &Path) -> Option<fgos_identity::ProjectInfo> {
    let (state, _) = fgos_holder_lock::state_root();
    fgos_identity::project_info(&state, main).ok()
}

/// Who queues at this machine's heavy steps.
fn heavy_queues(main: &Path, record: &Record, machine: &str) -> Vec<HeavyQueue> {
    let running: Vec<String> = record
        .plans
        .iter()
        .filter(|p| p.status == "running")
        .map(|p| p.dir.clone())
        .collect();
    queues_of(main, &running, machine, &|dir| record.items_of_plan(dir))
}

/// The queues of the heavy steps, each holder named by what `of_plan` answers for the running plan it serves.
fn queues_of(
    main: &Path,
    running: &[String],
    machine: &str,
    of_plan: &dyn Fn(&str) -> Vec<String>,
) -> Vec<HeavyQueue> {
    let handle = project_of(main).map(|p| p.handle).unwrap_or_default();
    let of_role = |role: &str| {
        running
            .iter()
            .find(|dir| role == format!("head:lead-{}", portfolio::head_name(&handle, dir)))
            .map(|dir| of_plan(dir))
            .unwrap_or_default()
    };
    let of_branch = |branch: &str| {
        plan_of_branch(branch, running)
            .map(|dir| of_plan(&dir))
            .unwrap_or_default()
    };
    let gate =
        fgos_run_supervisor::head_request::gate_queue(&fgos_holder_lock::state_root::lock_root());
    let state = fgos_holder_lock::state_root().0;
    conditions::heavy_queues(machine, main, &state, &gate, &of_role, &of_branch)
}

/// The plan directories among `running` that wait behind another at a heavy step of this machine.
pub fn queued_behind(main: &Path, running: &[String]) -> BTreeSet<String> {
    queues_of(main, running, "", &|dir| vec![dir.to_owned()])
        .into_iter()
        .flat_map(|queue| queue.items.into_iter().skip(1))
        .collect()
}

/// What this machine publishes it can take: `free_leads` as the record already carried it, and its rooms. A fact
/// that cannot be read leaves the rooms out.
pub fn offer(main: &Path, free_leads: Option<u32>) -> Offer {
    match supervision::room_facts(main) {
        Some(measured) => measured.offer(free_leads),
        None => Offer {
            free_leads,
            ..Offer::default()
        },
    }
}

#[derive(Clone, Copy)]
struct Looking {
    neighbours: bool,
}

/// One run's adapters of the project at `main`.
pub struct Adapters {
    main: PathBuf,
    machine: String,
    /// The phases of the ledger's running and paused entries.
    entries: Vec<PhaseKey>,
    /// Set for a view, which decides nothing: what cannot be reached is shown as unknown.
    looking: Option<Looking>,
    record: OnceCell<Record>,
    /// Asked once: listing the claims asks origin.
    items: OnceCell<Vec<Item>>,
}

fn port_error(port: &'static str, detail: impl ToString) -> PortError {
    PortError {
        port,
        detail: detail.to_string(),
    }
}

impl Adapters {
    /// See [`Record::report`].
    pub fn report(&self, decided: &Decisions) {
        if let Ok(record) = self.record("items") {
            record.report(&self.main, decided);
        }
    }

    pub fn new(main: &Path, entries: Vec<PhaseKey>) -> Result<Adapters, PortError> {
        Ok(Adapters {
            main: main.to_path_buf(),
            machine: supervision::machine_id().map_err(|e| port_error("rooms", e))?,
            entries,
            looking: None,
            record: OnceCell::new(),
            items: OnceCell::new(),
        })
    }

    /// Adapters that only look; `neighbours` asks the other projects of this machine too.
    pub fn viewing(
        main: &Path,
        entries: Vec<PhaseKey>,
        neighbours: bool,
    ) -> Result<Adapters, PortError> {
        Ok(Adapters {
            looking: Some(Looking { neighbours }),
            ..Adapters::new(main, entries)?
        })
    }

    fn record(&self, port: &'static str) -> Result<&Record, PortError> {
        if let Some(record) = self.record.get() {
            return Ok(record);
        }
        let record = Record::read(&self.main).map_err(|e| port_error(port, e))?;
        Ok(self.record.get_or_init(|| record))
    }
}

impl Items for Adapters {
    fn open_items(&self) -> Result<Vec<Item>, PortError> {
        if let Some(items) = self.items.get() {
            return Ok(items.clone());
        }
        let items = self
            .record("items")?
            .items(&self.main, self.looking.is_some())?;
        Ok(self.items.get_or_init(|| items).clone())
    }
}

impl Phases for Adapters {
    fn phases(&self, items: &[Item]) -> Result<Vec<Phase>, PortError> {
        let record = self.record("phases")?;
        let fed = record.fed(&self.main);
        let decisions = OnceCell::new();
        let rounds = |key: &str, step: &str| -> Result<usize, String> {
            if decisions.get().is_none() {
                let _ = decisions.set(supervision::keeper_decisions(&self.main)?);
            }
            let past = decisions.get().map_or(&[][..], Vec::as_slice);
            Ok(fgos_supervision::keeper::rounds(past, key, step))
        };
        let routes_of = |domain: &str| match supervision::domain_routes(&self.main, domain) {
            Ok((routes, catalog)) => Ok(Some(Rc::new(phases::Routes { routes, catalog }))),
            Err(e) if e == format!("{domain}-registry-missing") => Ok(None),
            Err(e) => Err(e),
        };
        phases::Seam {
            fed: &fed,
            entries: &self.entries,
            routes_of: &routes_of,
            step_of_role: supervision::seam_step,
            rounds: &rounds,
        }
        .phases(items)
    }
}

impl Rooms for Adapters {
    fn machines(&self) -> Result<Vec<Machine>, PortError> {
        let (state, _) = fgos_holder_lock::state_root();
        let lines = match super::presence::standings(&self.main, &state) {
            Ok(lines) => lines,
            Err(_) if self.looking.is_some() => Vec::new(),
            Err(e) => return Err(port_error("rooms", format!("{}: {}", e.reason, e.detail))),
        };
        rooms::Surveyed {
            machine: self.machine.clone(),
            name: fgos_identity::current::machine_info(&state)
                .ok()
                .map(|m| m.handle),
            measured: supervision::room_facts(&self.main),
            lines,
        }
        .machines()
    }
}

impl Person for Adapters {
    fn projects(&self) -> Result<Vec<Project>, PortError> {
        let own =
            project_of(&self.main).ok_or_else(|| port_error("person", "project-id-missing"))?;
        let waiting = super::backlog_host::owner_questions(&self.main)
            .map_err(|e| port_error("person", e))?
            .questions()
            .filter(|q| q.state == fgos_questions::store::State::Open)
            .count();
        person::Neighbours {
            own: Project {
                id: own.id,
                load: Some(PersonLoad {
                    working: 0,
                    waiting: u32::try_from(waiting).unwrap_or(u32::MAX),
                }),
                place_request: None,
            },
            main: self.main.clone(),
            home: fgos_process::facts::account_home()
                .filter(|_| self.looking.is_none_or(|l| l.neighbours)),
            releases: fgos_holder_lock::state_root::release_root(),
            state: fgos_holder_lock::state_root().0,
            timeout: person::ASK_TIMEOUT,
        }
        .projects()
    }
}

impl Conditions for Adapters {
    fn judge(&self, waits: &[Wait]) -> Result<Judged, PortError> {
        let record = self.record("conditions")?;
        let items = self.open_items()?;
        let done = |id: &str| {
            record
                .work
                .view
                .items
                .get(id)
                .is_some_and(|i| vocabulary().category(&i.status).as_str() == "completed")
        };
        let held_elsewhere = |id: &str| {
            items.iter().find(|i| i.id == id).is_some_and(|item| {
                item.pin.as_ref().is_some_and(|pin| *pin != self.machine)
                    || item.claims.iter().any(|c| c.machine != self.machine)
            })
        };
        let lands = |id: &str, branch: &str| {
            let dirs: Vec<String> = record.plans_of(id).iter().map(|p| p.dir.clone()).collect();
            plan_of_branch(branch, &dirs).is_some()
        };
        conditions::Trunk {
            done: &done,
            held_elsewhere: &held_elsewhere,
            lands: &lands,
            release: conditions::Release::of(
                &self.main,
                &fgos_holder_lock::state_root::release_root(),
            ),
            heavy_queues: heavy_queues(&self.main, record, &self.machine),
        }
        .judge(waits)
    }
}
