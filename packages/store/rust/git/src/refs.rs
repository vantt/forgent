//! Everything the event refs of a clone hold, its own and the mirrors of any remote, read for a caller that needs all
//! of it at once and then only what was added. No call here contacts anybody or takes a lock.
use crate::{list_refs, record, walk, walk::Events, walk::Identity, EVENT_REF_PREFIX};
use fgos_git::{GitDriver, Oid, RefPrefix, RefValue, RepoHandle};
use fgos_store_core::{
    envelope::Envelope,
    error::{invalid, Error, ErrorCode},
};
use std::collections::{BTreeMap, HashMap};

const MIRRORS: &str = "refs/fgos/remotes/";

/// A mirror of another machine that could not be read; what it holds is not in the answer.
#[derive(Debug)]
pub struct SkippedRef {
    pub name: String,
    pub error: Error,
}

/// What one [`EventRefs::advance`] added.
#[derive(Debug, Default)]
pub struct Advance {
    pub added: Vec<Envelope>,
    pub skipped: Vec<SkippedRef>,
}

#[derive(Default)]
pub struct EventRefs {
    tips: BTreeMap<String, Oid>,
    /// By ref, what each commit read so far was verified as.
    verified: BTreeMap<String, HashMap<String, Identity>>,
    events: Events,
    /// The events behind the local ref of this machine.
    own: Events,
}

impl EventRefs {
    pub fn events(&self) -> impl Iterator<Item = &Envelope> {
        self.events.values()
    }

    /// The highest number of `writer` behind the local ref of this machine.
    pub fn own_high(&self, writer: &str) -> u64 {
        self.own
            .range((writer.to_owned(), 0)..=(writer.to_owned(), u64::MAX))
            .next_back()
            .map_or(0, |(key, _)| key.1)
    }

    /// Reads what the refs hold beyond what was read before. A local ref or a mirror of `machine`, this machine, that
    /// cannot be read is an error; another machine's is named and left out.
    pub fn advance(
        &mut self,
        driver: &GitDriver,
        repo: &RepoHandle,
        machine: &str,
    ) -> Result<Advance, Error> {
        let prefixes = [EVENT_REF_PREFIX, MIRRORS]
            .iter()
            .map(|p| RefPrefix::parse(p).map_err(|e| invalid(e.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        let mut advance = Advance::default();
        for entry in list_refs(driver, repo, &prefixes)? {
            let name = entry.name.as_str();
            let (from, mirror) = match name.strip_prefix(MIRRORS) {
                Some(rest) => match rest.split_once("/events/") {
                    Some((_, from)) => (from, true),
                    None => continue,
                },
                None => match name.strip_prefix(EVENT_REF_PREFIX) {
                    Some(from) => (from, false),
                    None => continue,
                },
            };
            match self.read_ref(
                driver,
                repo,
                name,
                &entry.value,
                from,
                !mirror && from == machine,
            ) {
                Ok(added) => advance.added.extend(added),
                Err(error) if mirror && from != machine => advance.skipped.push(SkippedRef {
                    name: name.into(),
                    error,
                }),
                Err(error) => return Err(error),
            }
        }
        Ok(advance)
    }

    fn read_ref(
        &mut self,
        driver: &GitDriver,
        repo: &RepoHandle,
        name: &str,
        value: &RefValue,
        machine: &str,
        own: bool,
    ) -> Result<Vec<Envelope>, Error> {
        let RefValue::Direct(tip) = value else {
            return Err(invalid(format!("{name} is symbolic")));
        };
        if !record::valid_machine_id(machine) {
            return Err(invalid(format!("{name} names no machine")));
        }
        let known = self.tips.get(name);
        if known == Some(tip) {
            return Ok(Vec::new());
        }
        let verified = self.verified.get(name);
        let walked = walk::walk(
            driver,
            repo,
            tip,
            known.map(std::slice::from_ref).unwrap_or_default(),
            &|oid| verified.and_then(|v| v.get(oid)).cloned(),
            machine,
        )?;
        // All of the ref is compared before any of it is kept: an event kept from a ref that is then refused would
        // never be answered as added.
        for (key, event) in &walked.events {
            let own_held = if own { self.own.get(key) } else { None };
            if [self.events.get(key), own_held]
                .into_iter()
                .flatten()
                .any(|held| held.h != event.h)
            {
                return Err(Error::new(
                    ErrorCode::StoreSeqConflict,
                    "conflicting stream position",
                ));
            }
        }
        let mut added = Vec::new();
        for (key, event) in walked.events {
            if own {
                walk::insert(&mut self.own, event.clone())?;
            }
            if !self.events.contains_key(&key) {
                added.push(event.clone());
            }
            walk::insert(&mut self.events, event)?;
        }
        self.verified.entry(name.into()).or_default().extend(
            walked
                .commits
                .into_iter()
                .map(|c| (c.oid, (c.sealed_by, c.scope))),
        );
        self.tips.insert(name.into(), tip.clone());
        Ok(added)
    }
}

/// The events behind the local event ref of `machine`, this machine: what was sealed here, pushed or not.
pub fn local_events(
    driver: &GitDriver,
    repo: &RepoHandle,
    machine: &str,
) -> Result<Vec<Envelope>, Error> {
    Ok(match local_tip(driver, repo, machine)? {
        Some(tip) => walk::walk(driver, repo, &tip, &[], &|_| None, machine)?
            .events
            .into_values()
            .collect(),
        None => Vec::new(),
    })
}

/// The name of the local event ref of `machine`.
pub fn local_ref(machine: &str) -> String {
    format!("{EVENT_REF_PREFIX}{machine}")
}

/// The commit the local event ref of `machine` points at; `None` when it has none.
pub fn local_tip(
    driver: &GitDriver,
    repo: &RepoHandle,
    machine: &str,
) -> Result<Option<Oid>, Error> {
    let name = local_ref(machine);
    let prefix = RefPrefix::parse(&name).map_err(|e| invalid(e.to_string()))?;
    let found = list_refs(driver, repo, &[prefix])?
        .into_iter()
        .find(|e| e.name.as_str() == name);
    match found.map(|e| e.value) {
        None | Some(RefValue::Absent) => Ok(None),
        Some(RefValue::Direct(oid)) => Ok(Some(oid)),
        Some(RefValue::Symbolic(_)) => Err(invalid(format!("{name} is symbolic"))),
    }
}
