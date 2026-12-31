//! The standing owner order as a scheduling source: it names the current step, the first one of the newest dated
//! section of `plans/standing-orders.md` that is not planned. It starts nothing: a step's items take their place in
//! the value order, and the allocator starts them.
//!
//! Only the newest dated section is read; an older one is superseded. A step is a numbered line. Each reference a step
//! carries is a backlog row id (`p-` and ten base32 characters), a discussion (`ds-` and ten base32 characters) or a
//! plan directory (`yymmdd-hhmm-slug`). A reference is planned when a plan's `source` names it (a plan at any status
//! but `withdrawn`), its backlog row is `done`, or it is a plan that is not a `draft`; it is an input, what a planner
//! binds to, when it is a settled discussion, an existing backlog row, or a `draft` plan; any other reference names
//! nothing to bind to. A step with no input is held for judgement (the keeper raises it once; no work is invented).

use crate::{
    keeper::Record,
    portfolio::Plan,
    sources::{Source, SourceError},
};
use std::collections::BTreeMap;

const STEP: &str = "plan";

/// What one tick of the source reads in the order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The current step and the first input it names. `stamp` is its section, `number` its step.
    Current { number: usize, item: String },
    /// The current step names no input: needs judgement.
    Hold { stamp: String, number: usize },
    /// No current step, and why.
    Idle(Idle),
}

/// Why there is no current step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Idle {
    /// The file has no dated section with numbered steps.
    NoOrder,
    /// Every step is planned.
    Exhausted,
}

impl Idle {
    pub fn reason(&self) -> &'static str {
        match self {
            Idle::NoOrder => "no-order",
            Idle::Exhausted => "standing-order-exhausted",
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
/// trunk's settled discussion directories.
pub struct StandingOrders<'a> {
    pub order: &'a str,
    pub plans: &'a [Plan],
    pub rows: &'a BTreeMap<String, String>,
    pub settled: &'a [String],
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
        let item = points.into_iter().find_map(|p| match p {
            Standpoint::Bindable(item) => Some(item),
            _ => None,
        });
        match item {
            Some(item) => Standing::Current { number, item },
            None => Standing::Hold { stamp, number },
        }
    }
}

impl Source for StandingOrders<'_> {
    fn records(&self) -> Result<Vec<Record>, SourceError> {
        Ok(match self.verdict() {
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
            Standing::Current { .. } | Standing::Idle(_) => vec![],
        })
    }

    fn closed(&self, item: &str) -> bool {
        self.item_planned(item)
    }

    fn status(&self) -> Option<String> {
        match self.verdict() {
            Standing::Current { number, item } => Some(format!("step-{number}:{item}")),
            Standing::Idle(idle) => Some(idle.reason().into()),
            Standing::Hold { .. } => None,
        }
    }
}
