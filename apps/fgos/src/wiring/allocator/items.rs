//! The items port: the open items in value order, as the work-item record holds them. The order is the owner lens's
//! and no other is computed here.

use std::collections::{BTreeMap, BTreeSet};

use fgos_supervision::allocator::ports::{Items, PortError};
use fgos_supervision::allocator::snapshot::{Claim, Item};
use fgos_supervision::ledger::ClaimRef;
use fgos_supervision::portfolio::{HeldClaim, Plan};
use fgos_supervision::pull_order::{self, Work};
use fgos_work_item::model::item::Item as Row;
use fgos_work_item::model::view::View;
use fgos_work_item::query::{Bucket, Ordered, OwnerOrder, ValueProjection};

/// The domain of an item the record names none for.
pub const DEFAULT_DOMAIN: &str = "coding";

/// The claim of the record as the ledger names it: by its own id, and for one written before ids by what the record
/// holds of it.
pub fn claim_ref(claim: &fgos_work_item::model::item::Claim) -> ClaimRef {
    let id = claim.id.as_ref().or(claim.claim_ref.as_ref());
    ClaimRef {
        id: id.unwrap_or(&claim.holder).clone(),
        epoch: claim.epoch.max(1),
    }
}

/// Whether a plan still stands for its items.
fn live(plan: &Plan) -> bool {
    !matches!(plan.status.as_str(), "done" | "withdrawn")
}

/// The live plans answering each item.
pub fn answered<'a>(plans: &'a [Plan], work: &Work) -> BTreeMap<String, Vec<&'a Plan>> {
    let mut answered: BTreeMap<String, Vec<&Plan>> = BTreeMap::new();
    for plan in plans.iter().filter(|p| live(p)) {
        for item in pull_order::plan_items(plan, work) {
            answered.entry(item.id.clone()).or_default().push(plan);
        }
    }
    answered
}

/// The open items `row` depends on or waits for.
pub fn blocked_by(view: &View, row: &Row) -> Vec<String> {
    row.links
        .depends_on
        .iter()
        .chain(&row.links.waits_for)
        .filter(|id| view.items.get(*id).is_some_and(pull_order::is_open))
        .cloned()
        .collect()
}

/// The addresses whose claim origin is not asked for: the record names one already, or the work is closed and no
/// claim of it is read. Each claim asked for costs a signature check.
pub(super) fn unasked(view: &View) -> BTreeSet<String> {
    view.artifacts
        .iter()
        .filter(|(_, artifact)| {
            artifact.claim.is_some()
                || fgos_supervision::portfolio::work_closed(artifact.status.as_deref())
        })
        .map(|(address, _)| address.clone())
        .collect()
}

/// The record as this port reads it.
pub struct Listing<'a> {
    pub plans: &'a [Plan],
    pub work: &'a Work,
    /// The owner lens over every open item.
    pub order: &'a OwnerOrder,
    /// Claims origin holds that the record does not name.
    pub unrecorded: &'a [HeldClaim],
    /// The pin in force of an address.
    pub pin_of: &'a dyn Fn(&str) -> Option<String>,
}

impl Listing<'_> {
    /// The addresses a claim of `id` may be held on, the one it is worked on at last.
    fn addresses(&self, id: &str, plans: &[&Plan]) -> Vec<String> {
        let mut addresses = vec![format!("discussion:{id}")];
        addresses.extend(
            self.work
                .discussions
                .iter()
                .filter(|(_, ids)| ids.iter().any(|named| named == id))
                .map(|(dir, _)| format!("discussion:{dir}")),
        );
        addresses.extend(plans.iter().map(|plan| format!("plan:{}", plan.dir)));
        addresses
    }

    fn claims(&self, addresses: &[String]) -> Vec<Claim> {
        let mut claims: Vec<Claim> = Vec::new();
        for address in addresses {
            let artifact = self.work.view.artifact(address);
            if fgos_supervision::portfolio::work_closed(artifact.and_then(|a| a.status.as_deref()))
            {
                continue;
            }
            let recorded = self.work.view.claim_of(address).map(|claim| {
                let holder = claim.holder.clone();
                (claim.host.clone(), holder, claim_ref(claim))
            });
            let held = recorded.or_else(|| {
                let held = self.unrecorded.iter().find(|h| h.address == *address)?;
                let claim = ClaimRef {
                    id: held.holder.clone(),
                    epoch: 1,
                };
                Some((held.host.clone(), held.holder.clone(), claim))
            });
            if let Some((machine, holder, claim)) = held {
                // Two forms of one address name one claim.
                if !claims.iter().any(|c| c.claim == claim) {
                    claims.push(Claim {
                        artifact: address.clone(),
                        machine,
                        claim,
                        holder: Some(holder),
                    });
                }
            }
        }
        claims
    }

    fn item(&self, row: &Row, value_class: u32, plans: &[&Plan]) -> Item {
        let addresses = self.addresses(&row.id, plans);
        let current = addresses.last().cloned().unwrap_or_default();
        let fast = plans.iter().any(|p| p.is_fast());
        // A plan waiting or running is carried out; before one, the item is only prepared.
        let carried_out = plans
            .iter()
            .any(|p| matches!(p.status.as_str(), "ready" | "running"));
        let stage = if carried_out {
            pull_order::EXECUTE
        } else {
            pull_order::PLAN
        };
        // The pin in force of the address it is worked on at: that address's own, else the row's.
        let pin = (self.pin_of)(&current).or_else(|| row.host.clone());
        let own_pin = self
            .work
            .view
            .artifact(&current)
            .is_some_and(|artifact| artifact.host.is_some());
        Item {
            id: row.id.clone(),
            domain: if row.domain.is_empty() {
                DEFAULT_DOMAIN.to_owned()
            } else {
                row.domain.clone()
            },
            goal: row.goal.clone(),
            value_class,
            triaged: fast || row.ceiling.is_some(),
            approved: fast || pull_order::reaches(row, stage),
            blocked_by: blocked_by(&self.work.view, row),
            pin_on: own_pin.then(|| current.clone()),
            pin,
            hint: row.prefer_host.clone().or_else(|| {
                let artifact = self.work.view.artifact(&current)?;
                artifact.prefer_host.clone()
            }),
            claims: self.claims(&addresses),
        }
    }
}

/// What makes two neighbours of the order equal in value: the same tier of the lens and the same criteria, age aside.
/// `None` for a tier that jumps the order: it places each item on its own.
fn value_key(ordered: &Ordered, risk: Option<&str>) -> Option<String> {
    if !matches!(ordered.bucket, Bucket::Goal { .. } | Bucket::Tail) {
        return None;
    }
    let criteria: Vec<String> = ordered
        .reasons
        .iter()
        .filter(|reason| reason.code != "age")
        .map(|reason| reason.text())
        .collect();
    Some(format!(
        "{}|{}|{}",
        ordered.bucket.detail(),
        criteria.join("|"),
        risk.unwrap_or_default()
    ))
}

impl Items for Listing<'_> {
    fn open_items(&self) -> Result<Vec<Item>, PortError> {
        let answered = answered(self.plans, self.work);
        let signals = self.work.signals.iter().cloned();
        let projection = ValueProjection::from_view(self.work.view.clone(), signals);
        let mut class = 0;
        let mut last: Option<String> = None;
        Ok(self
            .order
            .ordered
            .iter()
            .filter_map(|ordered| {
                let row = self.work.view.items.get(&ordered.id)?;
                let vector = projection.vector(&ordered.id);
                let key = value_key(ordered, vector.and_then(|v| v.risk.as_deref()));
                if key.is_none() || key != last {
                    class += 1;
                }
                last = key;
                let plans = answered.get(&row.id).map_or(&[][..], Vec::as_slice);
                Some(self.item(row, class, plans))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_work_item::query::{owner_lens, Filter, LensFacts};
    use serde_json::{json, Value};

    fn row(id: &str, created: &str, extra: Value) -> (String, Row) {
        let mut doc = json!({
            "id": id, "title": id, "domain": "", "work_type": "feature", "priority": "P2", "area": "a",
            "status": "todo", "status_category": "unstarted", "links": {}, "created": created,
        });
        for (key, value) in extra.as_object().unwrap() {
            doc[key] = value.clone();
        }
        (id.to_owned(), serde_json::from_value(doc).unwrap())
    }

    #[test]
    fn origin_is_not_asked_for_the_leftover_claim_of_closed_work_and_is_for_open_work() {
        let artifacts = [
            ("plan:over", "done"),
            ("discussion:gone", "withdrawn"),
            ("plan:open", "running"),
            // Opened again after it was done.
            ("plan:again", "draft"),
        ]
        .map(|(address, status)| {
            let doc = json!({ "address": address, "status": status });
            (address.to_owned(), serde_json::from_value(doc).unwrap())
        });
        let view = View {
            artifacts: artifacts.into(),
            ..View::default()
        };
        assert_eq!(
            unasked(&view),
            ["plan:over", "discussion:gone"].map(str::to_owned).into()
        );
    }

    #[test]
    fn open_items_come_in_the_lens_order_with_their_commitment_waits_and_claims() {
        let mut work = Work::default();
        work.view.items = [
            // The pin of the address it is worked on at holds over the row's.
            row("p-1", "2026-01-01T00:00:00Z", json!({ "host": "m1" })),
            row(
                "p-2",
                "2026-01-02T00:00:00Z",
                json!({ "ceiling": "plan", "links": { "dependsOn": ["p-1", "p-gone"] }, "preferHost": "m2" }),
            ),
        ]
        .into();
        let projection = ValueProjection::from_view(work.view.clone(), []);
        let facts = LensFacts {
            now: "2026-02-01T00:00:00Z",
            flow_targets: &[],
            incidents: &[],
        };
        let order = owner_lens(&projection, &facts, &Filter::default());
        let unrecorded = [HeldClaim {
            address: "discussion:p-2".into(),
            holder: "discover:p-2".into(),
            host: "m2".into(),
            pin: None,
        }];
        let pin_of = |address: &str| (address == "discussion:p-1").then(|| "m3".to_owned());
        let items = Listing {
            plans: &[],
            work: &work,
            order: &order,
            unrecorded: &unrecorded,
            pin_of: &pin_of,
        }
        .open_items()
        .unwrap();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        let lens: Vec<&str> = order.ordered.iter().map(|o| o.id.as_str()).collect();
        assert_eq!(ids, lens);
        let of = |id: &str| items.iter().find(|i| i.id == id).unwrap();
        assert!(!of("p-1").triaged && !of("p-1").approved);
        assert_eq!(of("p-1").pin.as_deref(), Some("m3"));
        assert_eq!(of("p-1").domain, DEFAULT_DOMAIN);
        let second = of("p-2");
        assert!(second.triaged && second.approved);
        assert_eq!(second.blocked_by, ["p-1"]);
        assert_eq!(second.hint.as_deref(), Some("m2"));
        assert_eq!(second.claims.len(), 1);
        assert_eq!(second.claims[0].machine, "m2");
        assert_eq!(second.claims[0].claim.epoch, 1);
    }
}
