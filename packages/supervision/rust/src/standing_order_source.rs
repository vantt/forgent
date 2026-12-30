//! The standing owner order as a scheduling source: the next unplanned step of the newest dated section of
//! `plans/standing-orders.md` becomes one planner record of the keeper, so a freed lane is filled with no wake.
//!
//! Only the newest dated section is read; an older one is superseded. A step is a numbered line. Each reference a step
//! carries is a backlog row id (`p-` and ten base32 characters), a discussion (`ds-` and ten base32 characters) or a
//! plan directory (`yymmdd-hhmm-slug`). A reference is planned when a plan's `source` names it (a plan at any status
//! but `withdrawn`), its backlog row is `done`, or it is a plan that is not a `draft`; it is bindable, a planner input,
//! when it is a settled discussion, an existing backlog row, or a `draft` plan; any other reference names nothing a
//! planner can bind to. The first step that is not planned is the next step: it starts the planner of its first
//! bindable reference, or, when it has none, is held for judgement (the keeper raises it once; no work is invented).
//!
//! The record has the shape of the workflow seam's planner record (step `plan`, role `head:planner-<name>`; the
//! planner start goes through the same claim door), so a settled discussion that both sources name is one record. The cap is the tighter of `maxLeads` and two, counted as
//! the lead load plus the live planners, less those waiting for the owner's approval of an end state (the host leaves
//! them out and drops the record of their own item); a live planner for the item starts nothing.

use crate::{
    keeper::{Need, NeedKind, Record},
    portfolio::{head_name, Plan},
    sources::{Source, SourceError},
};
use std::collections::{BTreeMap, BTreeSet};

/// The owner's cap on running plans, whatever `supervisor.maxLeads` says (order of 2026-12-01 12:50).
pub const PLAN_CAP: usize = 2;

const STEP: &str = "plan";

/// What one tick of the source decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// Start the planner of `item`.
    Start { item: String },
    /// The next step names no item a planner can bind to: needs judgement. `stamp` is its section, `number` its step.
    Hold { stamp: String, number: usize },
    /// Nothing to start, and why.
    Idle(Idle),
}

/// Why the source starts nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Idle {
    /// The file has no dated section with numbered steps.
    NoOrder,
    /// Every step is planned.
    Exhausted,
    /// The lead load and the live planners already reach the cap.
    AtCap,
    /// A planner for `item` is already live under any name.
    PlannerLive(String),
    /// The router starts no head for `item`.
    NotRouted(String),
}

impl Idle {
    pub fn reason(&self) -> &'static str {
        match self {
            Idle::NoOrder => "no-order",
            Idle::Exhausted => "standing-order-exhausted",
            Idle::AtCap => "at-cap",
            Idle::PlannerLive(_) => "planner-live",
            Idle::NotRouted(_) => "not-routed",
        }
    }
}

/// The newest dated section's stamp (`yyyy-mm-dd hh:mm`) and its numbered steps, each step's text on one line.
pub fn newest_steps(text: &str) -> Option<(String, Vec<String>)> {
    let mut newest: Option<(String, Vec<String>)> = None;
    let mut current: Option<(String, Vec<String>)> = None;
    let mut open_step = false;
    let mut close = |current: &mut Option<(String, Vec<String>)>| {
        if let Some(section) = current.take() {
            if newest.as_ref().is_none_or(|n| section.0 > n.0) {
                newest = Some(section);
            }
        }
    };
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            close(&mut current);
            open_step = false;
            current = dated_stamp(heading).map(|stamp| (stamp, Vec::new()));
        } else if let Some((_, steps)) = current.as_mut() {
            if numbered(line) {
                steps.push(line.trim().to_owned());
                open_step = true;
            } else if line.trim().is_empty() {
                open_step = false;
            } else if open_step && line.starts_with(char::is_whitespace) {
                if let Some(last) = steps.last_mut() {
                    last.push(' ');
                    last.push_str(line.trim());
                }
            } else {
                open_step = false;
            }
        }
    }
    close(&mut current);
    newest.filter(|(_, steps)| !steps.is_empty())
}

fn dated_stamp(heading: &str) -> Option<String> {
    let b = heading.as_bytes();
    let shape = b"dddd-dd-dd dd:dd";
    (b.len() >= shape.len()
        && shape.iter().zip(b).all(|(s, c)| match s {
            b'd' => c.is_ascii_digit(),
            other => c == other,
        }))
    .then(|| heading[..shape.len()].to_owned())
}

fn numbered(line: &str) -> bool {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0 && line[digits..].starts_with(". ")
}

/// A thing a step names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Ref {
    Row(String),
    Discussion(String),
    PlanDir(String),
}

fn base32(s: &str) -> bool {
    s.len() == 10 && s.bytes().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7'))
}

fn refs(step: &str) -> Vec<Ref> {
    let mut found: Vec<Ref> = Vec::new();
    for word in step.split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
        let word = word.trim_matches('-');
        let parsed = if let Some(id) = word.strip_prefix("p-").filter(|id| base32(id)) {
            Some(Ref::Row(format!("p-{id}")))
        } else if word.starts_with("ds-") && word.len() >= 13 && base32(&word[3..13]) {
            Some(Ref::Discussion(word.to_owned()))
        } else if is_plan_dir(word) {
            Some(Ref::PlanDir(word.to_owned()))
        } else {
            None
        };
        if let Some(r) = parsed.filter(|r| !found.contains(r)) {
            found.push(r);
        }
    }
    found
}

fn is_plan_dir(word: &str) -> bool {
    let b = word.as_bytes();
    b.len() > 12
        && b[..6].iter().all(u8::is_ascii_digit)
        && b[6] == b'-'
        && b[7..11].iter().all(u8::is_ascii_digit)
        && b[11] == b'-'
}

/// The backlog rows the newest section names, so a reader fetches only those rows.
pub fn named_rows(text: &str) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for step in newest_steps(text).map(|(_, s)| s).unwrap_or_default() {
        for r in refs(&step) {
            if let Ref::Row(id) = r {
                if !rows.contains(&id) {
                    rows.push(id);
                }
            }
        }
    }
    rows
}

/// What a reference is to the portfolio.
#[derive(Debug, PartialEq, Eq)]
enum Standpoint {
    Planned,
    /// A planner input: the item to start the planner on.
    Bindable(String),
    Nothing,
}

/// The facts one tick reads. `rows` maps each existing backlog row the order names to its status; `settled` holds the
/// trunk's settled discussion directories; `live_planners` the Identity roles of live planner heads of this project
/// that count toward the cap (not one waiting for the owner's approval) plus any planners already started or emitted earlier in the same keeper pass.
pub struct StandingOrders<'a> {
    pub order: &'a str,
    pub plans: &'a [Plan],
    pub rows: &'a BTreeMap<String, String>,
    pub settled: &'a [String],
    pub live_planners: &'a [String],
    pub lead_load: usize,
    pub max_leads: usize,
    pub project_handle: &'a str,
    /// The persona the router starts for a bound item; `None` when it starts none, as when the owner's recorded intent
    /// sends the item another way.
    pub persona_of: &'a dyn Fn(&str) -> Option<String>,
}

impl StandingOrders<'_> {
    fn named_by_plan(&self, token: &str) -> bool {
        self.plans
            .iter()
            .any(|p| p.status != "withdrawn" && p.source.iter().any(|s| s.contains(token)))
    }

    fn standpoint(&self, r: &Ref) -> Standpoint {
        match r {
            Ref::Row(id) => match self.rows.get(id) {
                Some(status) if status == "done" => Standpoint::Planned,
                _ if self.named_by_plan(id) => Standpoint::Planned,
                Some(_) => Standpoint::Bindable(id.clone()),
                None => Standpoint::Nothing,
            },
            Ref::Discussion(token) => {
                let id = &token[..13];
                match self.settled.iter().find(|d| d.starts_with(id)) {
                    _ if self.named_by_plan(id) => Standpoint::Planned,
                    Some(dir) => Standpoint::Bindable(dir.clone()),
                    None => Standpoint::Nothing,
                }
            }
            Ref::PlanDir(dir) => match self.plans.iter().find(|p| &p.dir == dir) {
                Some(p) if p.status == "draft" => Standpoint::Bindable(dir.clone()),
                Some(_) => Standpoint::Planned,
                None => Standpoint::Nothing,
            },
        }
    }

    /// Whether `item` (a record's item) is planned: the record is then closed.
    fn item_planned(&self, item: &str) -> bool {
        refs(item)
            .iter()
            .any(|r| self.standpoint(r) == Standpoint::Planned)
    }

    pub fn verdict(&self) -> Standing {
        let Some((stamp, steps)) = newest_steps(self.order) else {
            return Standing::Idle(Idle::NoOrder);
        };
        let mut next: Option<(usize, Vec<Standpoint>)> = None;
        for (index, step) in steps.iter().enumerate() {
            let points: Vec<Standpoint> = refs(step).iter().map(|r| self.standpoint(r)).collect();
            let planned = !points.is_empty()
                && points.contains(&Standpoint::Planned)
                && !points.iter().any(|p| matches!(p, Standpoint::Bindable(_)));
            if !planned {
                next = Some((index + 1, points));
                break;
            }
        }
        let Some((number, points)) = next else {
            return Standing::Idle(Idle::Exhausted);
        };
        let cap = self.max_leads.min(PLAN_CAP);
        let live_planners = self.live_planners.iter().collect::<BTreeSet<_>>().len();
        if self.lead_load + live_planners >= cap {
            return Standing::Idle(Idle::AtCap);
        }
        let item = points.into_iter().find_map(|p| match p {
            Standpoint::Bindable(item) => Some(item),
            _ => None,
        });
        match item {
            Some(item) => match self.role(&item) {
                Some(role) if self.live_planners.contains(&role) => {
                    Standing::Idle(Idle::PlannerLive(item))
                }
                Some(_) => Standing::Start { item },
                None => Standing::Idle(Idle::NotRouted(item)),
            },
            None => Standing::Hold { stamp, number },
        }
    }

    fn role(&self, item: &str) -> Option<String> {
        let persona = (self.persona_of)(item)?;
        Some(format!(
            "head:{persona}-{}",
            head_name(self.project_handle, item)
        ))
    }
}

impl Source for StandingOrders<'_> {
    fn records(&self) -> Result<Vec<Record>, SourceError> {
        Ok(match self.verdict() {
            Standing::Start { item } => vec![Record {
                needs: self.role(&item).map(|reference| Need {
                    kind: NeedKind::Role,
                    reference,
                    // One planner round: a planner that ends without landing a plan is judged, not restarted.
                    max_rounds: Some(1),
                }),
                item,
                step: STEP.into(),
                waiting_on: None,
                hold: None,
                outcome: None,
                reason: None,
            }],
            Standing::Hold { stamp, number } => vec![Record {
                item: format!(
                    "standing-order-{}-step-{number}",
                    stamp.replace([' ', ':'], "-")
                ),
                step: STEP.into(),
                waiting_on: None,
                needs: None,
                hold: None,
                outcome: None,
                reason: None,
            }],
            Standing::Idle(_) => vec![],
        })
    }

    fn closed(&self, item: &str) -> bool {
        self.item_planned(item)
    }

    fn status(&self) -> Option<String> {
        match self.verdict() {
            Standing::Idle(idle) => Some(idle.reason().into()),
            _ => None,
        }
    }
}
