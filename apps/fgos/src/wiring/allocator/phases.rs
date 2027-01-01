//! The phases port: for each item the phase it stands in front of, or is in, read from its domain's own route table
//! and catalog. Every domain with a route table is read the same way.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use fgos_supervision::allocator::ports::{Phases, PortError};
use fgos_supervision::allocator::snapshot::{Item, Phase, RoomKind, WithPerson};
use fgos_supervision::ledger::PhaseKey;
use fgos_workflow::definition::CatalogEntry;
use fgos_workflow::records::{phase_of, ItemFacts, Person, PhaseRead};
use serde_json::Value;

/// The workflow named for work whose domain declares no route for it.
pub(super) const UNROUTED: &str = "unrouted";

/// The phase of a ready plan in a domain with no route table: a lead delivers it, whatever the domain.
fn unrouted_plan(key: PhaseKey, fast: bool) -> Phase {
    Phase {
        room: if fast {
            RoomKind::FastLead
        } else {
            RoomKind::Lead
        },
        person: None,
        may_reach_person: false,
        hops_left: 1,
        next: Vec::new(),
        rounds_left: true,
        key,
    }
}

/// One domain's route table and the catalog it routes into.
pub struct Routes {
    pub routes: Value,
    pub catalog: Vec<CatalogEntry>,
}

/// What the workflow seam is fed for one item: `facts.item` is the key its record is kept under (a plan or discussion
/// directory, or the item's own id), `item` the item it stands for.
pub struct Fed {
    pub item: String,
    pub facts: ItemFacts,
}

/// The routes of a domain; `None` for a domain that declares none.
pub type RoutesOf<'a> = dyn Fn(&str) -> Result<Option<Rc<Routes>>, String> + 'a;

pub struct Seam<'a> {
    pub fed: &'a [Fed],
    /// The phases of the entries now running or paused.
    pub entries: &'a [PhaseKey],
    pub routes_of: &'a RoutesOf<'a>,
    /// The step the keeper counts a role's rounds under.
    pub step_of_role: fn(&str) -> &str,
    /// The rounds used by a record at a step.
    pub rounds: &'a dyn Fn(&str, &str) -> Result<usize, String>,
}

fn port_error(detail: String) -> PortError {
    PortError {
        port: "phases",
        detail,
    }
}

/// The address a claim of the record's phase is held on.
fn address(facts: &ItemFacts, item: &str) -> String {
    match facts.artifact.as_str() {
        "plan" => format!("plan:{}", facts.item),
        "discussion" => format!("discussion:{}", facts.item),
        _ => format!("discussion:{item}"),
    }
}

/// A domain's route table and Workflow catalog, as `supervision::domain_routes` answered.
pub(super) type DomainRoutes = Result<(Value, Vec<CatalogEntry>), String>;

/// The row of one phase of the domain `domain`, read off its routes; a domain or workflow that declares none gives
/// a row that needs no person.
pub(super) fn row_of(read: &DomainRoutes, domain: &str, key: PhaseKey) -> Result<Phase, PortError> {
    let seam = Seam {
        fed: &[],
        entries: &[],
        routes_of: &|_| Ok(None),
        step_of_role: |role| role,
        rounds: &|_, _| Ok(0),
    };
    let row = match read {
        Ok((routes, catalog)) => seam.entry_row(
            &key,
            &Routes {
                routes: routes.clone(),
                catalog: catalog.clone(),
            },
        )?,
        Err(e) if *e == format!("{domain}-registry-missing") => None,
        Err(e) => return Err(port_error(e.clone())),
    };
    Ok(row.unwrap_or_else(|| unrouted_plan(key, false)))
}

/// The record key and artifact kind an address stands for.
pub(super) fn record_of(key: &PhaseKey) -> (&str, &'static str) {
    match key.artifact.split_once(':') {
        Some(("plan", dir)) => (dir, "plan"),
        Some((_, name)) if name != key.item => (name, "discussion"),
        _ => (&key.item, "item"),
    }
}

fn room(runner: Option<&Value>, work_type: &str) -> RoomKind {
    let of = |key: &str| runner.and_then(|r| r[key].as_str());
    match (of("kind"), of("ref")) {
        (Some("case"), _) => RoomKind::Worker,
        (_, Some("lead")) if work_type == "fast" => RoomKind::FastLead,
        (_, Some("lead")) => RoomKind::Lead,
        (_, Some("planner")) => RoomKind::Planner,
        _ => RoomKind::Session,
    }
}

fn person_of(workflow: &Value) -> Option<Person> {
    match workflow["person"].as_str() {
        Some("during") => Some(Person::During),
        Some("after") => Some(Person::After),
        _ => None,
    }
}

impl Seam<'_> {
    fn phase(&self, facts: &ItemFacts, key: PhaseKey, read: PhaseRead) -> Result<Phase, PortError> {
        let runner = read.runner.as_ref();
        let rounds_left = match runner.and_then(|r| r["maxRounds"].as_u64()) {
            Some(cap) => {
                let step = match runner.map(|r| (r["kind"].as_str(), r["ref"].as_str())) {
                    Some((Some("role"), Some(role))) => (self.step_of_role)(role),
                    _ => &key.workflow,
                };
                ((self.rounds)(&facts.item, step).map_err(port_error)? as u64) < cap
            }
            None => true,
        };
        Ok(Phase {
            room: room(runner, &facts.work_type),
            person: read.person.map(|person| match person {
                Person::During => WithPerson::During,
                Person::After => WithPerson::After,
            }),
            may_reach_person: read.to_person,
            hops_left: u32::try_from(read.hops).unwrap_or(u32::MAX),
            next: read.next,
            rounds_left,
            key,
        })
    }

    /// The row of an entry's phase when the seam no longer names it: the entry entered the workflow already, so its
    /// facts are the workflow's own input, and what the routes no longer say is read off the workflow itself.
    fn entry_row(&self, key: &PhaseKey, routes: &Routes) -> Result<Option<Phase>, PortError> {
        let Some(entry) = routes.catalog.iter().find(|e| e.id == key.workflow) else {
            return Ok(None);
        };
        let (record, artifact) = record_of(key);
        let fed = self
            .fed
            .iter()
            .find(|fed| fed.item == key.item && fed.facts.item == record)
            .map(|fed| &fed.facts);
        let input = &entry.workflow["input"];
        let facts = ItemFacts {
            item: record.to_owned(),
            work_type: fed.map(|f| f.work_type.clone()).unwrap_or_default(),
            artifact: artifact.to_owned(),
            status: input["status"].as_str().unwrap_or_default().to_owned(),
            intent: fed.and_then(|f| f.intent.clone()),
            missing_input: fed.and_then(|f| f.missing_input.clone()),
            ceiling: None,
        };
        let mut read = phase_of(&facts, &routes.routes, &routes.catalog);
        if read.phase.as_deref() != Some(key.workflow.as_str()) {
            let person = person_of(&entry.workflow);
            read = PhaseRead {
                phase: Some(key.workflow.clone()),
                runner: entry.workflow.get("runner").cloned(),
                person,
                hops: 1,
                next: Vec::new(),
                to_person: person == Some(Person::After),
            };
        }
        self.phase(&facts, key.clone(), read).map(Some)
    }
}

impl Phases for Seam<'_> {
    fn phases(&self, items: &[Item]) -> Result<Vec<Phase>, PortError> {
        let by_id: BTreeMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
        let loaded: RefCell<BTreeMap<String, Option<Rc<Routes>>>> = RefCell::default();
        let routes_of = |domain: &str| -> Result<Option<Rc<Routes>>, PortError> {
            if let Some(routes) = loaded.borrow().get(domain) {
                return Ok(routes.clone());
            }
            let routes = (self.routes_of)(domain).map_err(port_error)?;
            loaded
                .borrow_mut()
                .insert(domain.to_owned(), routes.clone());
            Ok(routes)
        };
        let mut rows: BTreeMap<PhaseKey, Phase> = BTreeMap::new();
        for fed in self.fed {
            let Some(item) = by_id.get(fed.item.as_str()) else {
                continue;
            };
            let Some(routes) = routes_of(&item.domain)? else {
                if fed.facts.artifact == "plan" && fed.facts.status == "ready" {
                    let key = PhaseKey {
                        item: fed.item.clone(),
                        workflow: UNROUTED.to_owned(),
                        artifact: address(&fed.facts, &fed.item),
                    };
                    let fast = fed.facts.work_type == "fast";
                    rows.insert(key.clone(), unrouted_plan(key, fast));
                }
                continue;
            };
            let read = phase_of(&fed.facts, &routes.routes, &routes.catalog);
            let Some(workflow) = read.phase.clone() else {
                continue;
            };
            let key = PhaseKey {
                item: fed.item.clone(),
                workflow,
                artifact: address(&fed.facts, &fed.item),
            };
            rows.insert(key.clone(), self.phase(&fed.facts, key, read)?);
        }
        for key in self.entries {
            if rows.contains_key(key) {
                continue;
            }
            let Some(item) = by_id.get(key.item.as_str()) else {
                continue;
            };
            let Some(routes) = routes_of(&item.domain)? else {
                if key.workflow == UNROUTED && key.artifact.starts_with("plan:") {
                    rows.insert(key.clone(), unrouted_plan(key.clone(), false));
                }
                continue;
            };
            if let Some(row) = self.entry_row(key, &routes)? {
                rows.insert(key.clone(), row);
            }
        }
        Ok(rows.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_workflow::definition::{CatalogSource, RootLabel};
    use serde_json::json;

    fn entry(id: &str, workflow: Value) -> CatalogEntry {
        CatalogEntry {
            id: id.to_owned(),
            raw: workflow.clone(),
            workflow,
            source: CatalogSource {
                root: RootLabel::Project,
                source_path: Default::default(),
                workflow_dir: None,
                owning_domain: Some("prose".into()),
            },
            overrides_shipped: false,
            refusal: None,
        }
    }

    fn item(id: &str, domain: &str) -> Item {
        Item {
            id: id.to_owned(),
            domain: domain.to_owned(),
            goal: None,
            value_class: 1,
            triaged: true,
            approved: true,
            blocked_by: Vec::new(),
            pin: None,
            pin_on: None,
            hint: None,
            claims: Vec::new(),
        }
    }

    /// A domain of its own words, so nothing here can rest on the coding tables.
    fn prose() -> Rc<Routes> {
        Rc::new(Routes {
            routes: json!({ "*": { "item:init": { "should": ["prose/draft"] } } }),
            catalog: vec![
                entry(
                    "prose/draft",
                    json!({
                        "input": { "artifact": "item", "status": "init", "stage": "plan" },
                        "output": [],
                        "runner": { "kind": "role", "ref": "planner", "maxRounds": 2 },
                        "person": "during",
                    }),
                ),
                entry(
                    "prose/print",
                    json!({
                        "input": { "artifact": "plan", "status": "ready", "stage": "execute" },
                        "output": [],
                        "runner": { "kind": "case", "ref": "prose/print" },
                        "person": "after",
                    }),
                ),
            ],
        })
    }

    #[test]
    fn every_domain_is_read_from_its_own_table_and_a_paused_entry_keeps_a_row() {
        let fed = vec![
            Fed {
                item: "i-1".into(),
                facts: ItemFacts {
                    item: "i-1".into(),
                    artifact: "item".into(),
                    status: "init".into(),
                    ..ItemFacts::default()
                },
            },
            // A ready plan of a domain with no route table still waits for its lead.
            Fed {
                item: "i-3".into(),
                facts: ItemFacts {
                    item: "261201-0000-flyer".into(),
                    artifact: "plan".into(),
                    status: "ready".into(),
                    ..ItemFacts::default()
                },
            },
        ];
        // The second item's plan is past what the seam feeds: only its entry says where it is.
        let paused = PhaseKey {
            item: "i-2".into(),
            workflow: "prose/print".into(),
            artifact: "plan:261201-0000-book".into(),
        };
        let routes = |domain: &str| Ok((domain == "prose").then(prose));
        let rounds = |record: &str, step: &str| {
            assert_eq!((record, step), ("i-1", "plan"));
            Ok(2)
        };
        let seam = Seam {
            fed: &fed,
            entries: std::slice::from_ref(&paused),
            routes_of: &routes,
            step_of_role: |role| if role == "planner" { "plan" } else { "other" },
            rounds: &rounds,
        };
        let rows = seam
            .phases(&[
                item("i-1", "prose"),
                item("i-2", "prose"),
                item("i-3", "other"),
            ])
            .unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2].key.artifact, "plan:261201-0000-flyer");
        assert_eq!(
            (rows[2].key.workflow.as_str(), rows[2].room),
            (UNROUTED, RoomKind::Lead)
        );
        assert_eq!(rows[0].key.workflow, "prose/draft");
        assert_eq!(rows[0].key.artifact, "discussion:i-1");
        assert_eq!(rows[0].room, RoomKind::Planner);
        assert_eq!(rows[0].person, Some(WithPerson::During));
        assert!(!rows[0].rounds_left);
        assert_eq!(rows[1].key, paused);
        assert_eq!(rows[1].room, RoomKind::Worker);
        assert_eq!(rows[1].person, Some(WithPerson::After));
        assert!(rows[1].may_reach_person && rows[1].rounds_left);
    }
}
