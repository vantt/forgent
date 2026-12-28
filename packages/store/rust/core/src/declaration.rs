//! What the store is told about event types and ledgers. The form is
//! `packages/store/contracts/ledger-declaration.schema.v1.json`: a component keeps its declaration in its own
//! contract file and the program that opens the store hands the text in. The store names no component and embeds no
//! component's file.
//!
//! A document with `types` and no `ledgers` was written before the form had ledgers. It stands for the ledger
//! `project` and one `project:<domain>` per domain of its types, each with [`LedgerPolicy::TODAY`].
//!
//! A `git-window` ledger has the policy of a mergeable ledger kept for ever without a durable place: that is what
//! the store records, so a program that knows nothing of windows neither pushes nor prunes it. The [`Window`] stands
//! only in the declaration.
use crate::{
    error::{invalid, Error, ErrorCode},
    ids::MAX_SAFE_COUNTER,
    ledger::LedgerId,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Whether a ledger travels to other machines.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Peers,
    Machine,
}
/// The durable place of a ledger, outside this machine's disk.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Durable {
    Git,
    None,
}
/// The durable place as a document names it. `git-window` is no [`Durable`]: no store records it.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum DeclaredDurable {
    Git,
    None,
    GitWindow,
}
/// What git keeps of a `git-window` ledger: at least `days` days of events and under `days` + `period`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub days: u32,
    /// From 1 to `days`.
    pub period: u32,
}
/// How long a ledger's events are kept: the text `forever`, or a number of days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Forever,
    Days(u32),
}
impl Serialize for Keep {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Forever => s.serialize_str("forever"),
            Self::Days(days) => s.serialize_u32(*days),
        }
    }
}
impl<'de> Deserialize<'de> for Keep {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(d)?;
        if value == "forever" {
            return Ok(Self::Forever);
        }
        value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n > 0)
            .map(Self::Days)
            .ok_or_else(|| serde::de::Error::custom("keep is \"forever\" or a number of days"))
    }
}
/// What a ledger's state allows. A `mergeable` state comes out the same for the same set of events in any order,
/// and applying one event twice changes nothing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Ordered,
    Mergeable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LedgerPolicy {
    pub sync: Reach,
    pub durable: Durable,
    pub keep: Keep,
    pub state: Shape,
}
impl LedgerPolicy {
    /// What every ledger does before it declares anything else.
    pub const TODAY: Self = Self {
        sync: Reach::Peers,
        durable: Durable::Git,
        keep: Keep::Forever,
        state: Shape::Ordered,
    };
    /// A ledger nothing declares: kept and passed to other machines, never put in a durable place, never pruned,
    /// so a program that knows few ledgers cannot push one that left the durable place.
    pub const UNDECLARED: Self = Self {
        durable: Durable::None,
        ..Self::TODAY
    };
    /// A pruned ledger must be mergeable and can have no durable place.
    pub fn check(&self) -> Result<(), Error> {
        if matches!(self.keep, Keep::Days(_)) {
            if self.state != Shape::Mergeable {
                return Err(invalid("a pruned ledger must be mergeable"));
            }
            if self.durable != Durable::None {
                return Err(invalid("a pruned ledger can have no durable place"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    Text,
    Integer,
    Boolean,
}
/// A field of a kept row that rows can be filtered and sorted by.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: FieldKind,
}
/// One kept state of a ledger, with its own fields and rule version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FoldDeclaration {
    pub name: String,
    pub rule_version: u32,
    #[serde(default)]
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventType {
    #[serde(rename = "type")]
    pub event_type: String,
    pub domain: String,
    pub schema_version: u64,
    /// Written by older documents; the only scope a declaration can express is `project`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// The writer of such an event wants it in the durable place without waiting.
    pub seal_on_write: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerEntry {
    ledger: String,
    #[serde(default)]
    sync: Option<Reach>,
    #[serde(default)]
    durable: Option<DeclaredDurable>,
    #[serde(default)]
    keep: Option<Keep>,
    #[serde(default)]
    state: Option<Shape>,
    #[serde(default)]
    period: Option<u32>,
    #[serde(default)]
    folds: Vec<FoldDeclaration>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    v: u32,
    types: Vec<EventType>,
    #[serde(default)]
    ledgers: Option<Vec<LedgerEntry>>,
}

/// The rule a type name obeys: a domain is its own namespace, so a dotted type starts with its domain. A name
/// without a dot is a bare name; only its uniqueness guards it. `store` is the store's own domain.
pub fn check_type_name(event_type: &str, domain: &str, schema_version: u64) -> Result<(), Error> {
    let domain_ok = !domain.is_empty()
        && domain
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    if !domain_ok || schema_version == 0 || schema_version > MAX_SAFE_COUNTER {
        return Err(invalid("invalid domain or schemaVersion"));
    }
    if domain == "store" {
        return Err(invalid("reserved namespace"));
    }
    let grammar = !event_type.is_empty()
        && event_type
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b".-_".contains(&c));
    let owned = !event_type.contains('.')
        || event_type
            .strip_prefix(domain)
            .and_then(|rest| rest.strip_prefix('.'))
            .is_some_and(|rest| !rest.is_empty());
    if !grammar || !owned {
        return Err(invalid("type must belong to its domain"));
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    name.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

#[derive(Debug, Clone, Default)]
struct Declared {
    /// From a document that names its ledgers.
    explicit: Option<LedgerPolicy>,
    window: Option<Window>,
    /// From a document written before the form had ledgers.
    implied: bool,
    folds: Vec<FoldDeclaration>,
}

/// A new value of durable place and retention for one ledger; the two only change together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Override {
    pub durable: Durable,
    pub keep: Keep,
}

/// The window of an entry, when it declares `git-window`.
fn window_of(id: &LedgerId, entry: &LedgerEntry) -> Result<Option<Window>, Error> {
    if entry.durable != Some(DeclaredDurable::GitWindow) {
        return match entry.period {
            Some(_) => Err(invalid("only a git-window ledger has a period")),
            None => Ok(None),
        };
    }
    let Some(Keep::Days(days)) = entry.keep else {
        return Err(invalid("a git-window ledger is kept a number of days"));
    };
    let period = entry.period.unwrap_or(days);
    if !(1..=days).contains(&period) {
        return Err(invalid("a period is from 1 to the days kept"));
    }
    if entry.state != Some(Shape::Mergeable) {
        return Err(invalid("a git-window ledger must be mergeable"));
    }
    if entry.folds.is_empty() {
        return Err(invalid("a git-window ledger has a fold"));
    }
    if !id.as_str().starts_with("project:") {
        return Err(invalid("a git-window ledger is a project:<name> ledger"));
    }
    Ok(Some(Window { days, period }))
}

/// Everything declared to one opened store.
#[derive(Debug, Clone, Default)]
pub struct Declarations {
    types: BTreeMap<String, EventType>,
    ledgers: BTreeMap<LedgerId, Declared>,
    overrides: BTreeMap<LedgerId, Override>,
}

impl Declarations {
    pub fn new() -> Self {
        let mut declarations = Self::default();
        for own in crate::sync::event_types() {
            declarations.types.insert(own.event_type.clone(), own);
        }
        declarations
    }

    /// Adds one document, whole or not at all.
    pub fn add_document(&mut self, text: &str) -> Result<(), Error> {
        let document: Document = serde_json::from_str(text).map_err(|e| invalid(e.to_string()))?;
        if document.v != 1 {
            return Err(invalid("unsupported declaration version"));
        }
        let mut next = self.clone();
        for item in &document.types {
            check_type_name(&item.event_type, &item.domain, item.schema_version)?;
            if item
                .scope
                .as_deref()
                .is_some_and(|scope| scope != "project")
            {
                return Err(invalid("a declared type can only have the project scope"));
            }
            if next
                .types
                .insert(item.event_type.clone(), item.clone())
                .is_some()
            {
                return Err(invalid(
                    "type already declared; scope and ownership are immutable",
                ));
            }
        }
        match document.ledgers {
            None => {
                let mut implied = vec!["project".to_string()];
                implied.extend(
                    document
                        .types
                        .iter()
                        .map(|t| format!("project:{}", t.domain)),
                );
                for name in implied {
                    next.ledgers
                        .entry(LedgerId::parse(&name)?)
                        .or_default()
                        .implied = true;
                }
            }
            Some(entries) => {
                for entry in entries {
                    next.add_ledger(entry)?;
                }
            }
        }
        *self = next;
        Ok(())
    }

    fn add_ledger(&mut self, entry: LedgerEntry) -> Result<(), Error> {
        let id = LedgerId::parse(&entry.ledger)?;
        if !id.is_project() {
            return Err(invalid("only a project ledger can be declared"));
        }
        let today = LedgerPolicy::TODAY;
        let window = window_of(&id, &entry)?;
        let policy = LedgerPolicy {
            sync: entry.sync.unwrap_or(today.sync),
            durable: match entry.durable {
                Some(DeclaredDurable::Git) => Durable::Git,
                Some(DeclaredDurable::None | DeclaredDurable::GitWindow) => Durable::None,
                None => today.durable,
            },
            keep: match window {
                Some(_) => Keep::Forever,
                None => entry.keep.unwrap_or(today.keep),
            },
            state: entry.state.unwrap_or(today.state),
        };
        policy.check()?;
        let declared = self.ledgers.entry(id).or_default();
        if declared
            .explicit
            .is_some_and(|other| (other, declared.window) != (policy, window))
        {
            return Err(invalid("two declarations of one ledger disagree"));
        }
        declared.explicit = Some(policy);
        declared.window = window;
        for fold in entry.folds {
            let mut names: Vec<_> = fold.fields.iter().map(|f| f.name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            if !valid_name(&fold.name)
                || fold.rule_version == 0
                || names.len() != fold.fields.len()
                || !names.iter().all(|name| valid_name(name))
            {
                return Err(invalid("invalid fold declaration"));
            }
            if declared.folds.iter().any(|f| f.name == fold.name) {
                return Err(invalid("fold already declared for this ledger"));
            }
            declared.folds.push(fold);
        }
        Ok(())
    }

    /// The project's own durable place and retention for one ledger.
    pub fn override_ledger(&mut self, ledger: LedgerId, to: Override) -> Result<(), Error> {
        // An older program reads the override too and would prune what it does not know to be a window ledger.
        if self.window(&ledger).is_some() {
            return Err(invalid("a window ledger takes no override"));
        }
        let base = self
            .ledgers
            .get(&ledger)
            .and_then(|d| d.explicit)
            .unwrap_or(LedgerPolicy::TODAY);
        LedgerPolicy {
            durable: to.durable,
            keep: to.keep,
            ..base
        }
        .check()?;
        self.overrides.insert(ledger, to);
        Ok(())
    }

    /// The policy of `ledger`: what this program declares, else what the store recorded, else today's values for a
    /// ledger an older document stands for, else [`LedgerPolicy::UNDECLARED`]. An override is applied last.
    pub fn policy(&self, ledger: &LedgerId, recorded: Option<LedgerPolicy>) -> LedgerPolicy {
        let declared = self.ledgers.get(ledger);
        let base = declared
            .and_then(|d| d.explicit)
            .or(recorded)
            .unwrap_or(match declared {
                Some(d) if d.implied => LedgerPolicy::TODAY,
                _ => LedgerPolicy::UNDECLARED,
            });
        match self.overrides.get(ledger) {
            Some(o) => LedgerPolicy {
                durable: o.durable,
                keep: o.keep,
                ..base
            },
            None => base,
        }
    }

    /// The ledgers whose policy the store records: the ones this program names or overrides.
    pub fn to_record(&self) -> impl Iterator<Item = &LedgerId> {
        self.ledgers
            .iter()
            .filter(|(id, d)| d.explicit.is_some() || self.overrides.contains_key(id))
            .map(|(id, _)| id)
    }

    /// The window of a `git-window` ledger this program declares.
    pub fn window(&self, ledger: &LedgerId) -> Option<Window> {
        self.ledgers.get(ledger)?.window
    }

    /// Every `git-window` ledger this program declares.
    pub fn windows(&self) -> impl Iterator<Item = &LedgerId> {
        self.ledgers
            .iter()
            .filter(|(_, declared)| declared.window.is_some())
            .map(|(id, _)| id)
    }

    /// The folds declared for `ledger`.
    pub fn folds(&self, ledger: &LedgerId) -> &[FoldDeclaration] {
        self.ledgers.get(ledger).map_or(&[], |d| &d.folds)
    }

    pub fn fold(&self, ledger: &LedgerId, name: &str) -> Option<&FoldDeclaration> {
        self.ledgers
            .get(ledger)?
            .folds
            .iter()
            .find(|f| f.name == name)
    }

    pub fn event_type(&self, event_type: &str) -> Result<&EventType, Error> {
        self.types
            .get(event_type)
            .ok_or_else(|| Error::new(ErrorCode::StoreUnregisteredType, event_type))
    }

    /// The check an event passes before it is written.
    pub fn check_event(&self, event_type: &str, schema_version: u64) -> Result<(), Error> {
        if self.event_type(event_type)?.schema_version != schema_version {
            return Err(invalid("schemaVersion differs from the declaration"));
        }
        Ok(())
    }
}
