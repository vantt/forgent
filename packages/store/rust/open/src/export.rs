//! `events export`: the events of some ledgers as one `events.jsonl` in their order, from a position a caller gave.

use crate::{door::OpenStore, files::io_error, history::legacy_events};
use fgos_store_core::{
    envelope::{is_digest, line, sha256, valid_seen_key},
    error::{invalid, Error},
    ledger::{stream_key, LedgerId},
    order::Positions,
    ports::local::LocalStorage,
};
use fgos_store_git::legacy::LegacyEvent;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

/// How far an export reached. The shape of the older releases, so a cursor one of them wrote is taken as `since`;
/// only `cover` and `legacyDigest` say where the next export starts.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Cursor {
    streams: BTreeSet<String>,
    project_order: bool,
    cover: Positions,
    certified: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    verified_tips: BTreeMap<String, String>,
    mirror_tips: BTreeMap<String, String>,
    legacy_tips: BTreeMap<String, String>,
    legacy_digest: Option<String>,
    deferred: BTreeSet<String>,
}

fn parse_cursor(text: &str) -> Result<Cursor, Error> {
    let value: Value = serde_json::from_str(text).map_err(|e| invalid(e.to_string()))?;
    let bytes = line(&value)?;
    let cursor: Cursor = serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
    let bad_cover = cursor
        .cover
        .iter()
        .any(|(key, n)| !valid_seen_key(key) || *n == 0 || *n >= (1u64 << 53));
    if line(&cursor)? != bytes
        || bad_cover
        || cursor.legacy_digest.as_ref().is_some_and(|h| !is_digest(h))
    {
        return Err(invalid("invalid cursor coverage, query or identifiers"));
    }
    Ok(cursor)
}

/// Never overwrite an existing destination, a dangling symlink included.
fn destination(out: &Path) -> Result<(), Error> {
    if !out.is_absolute()
        || out
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(invalid(
            "absolute export destination without dot components required",
        ));
    }
    let mut parent = out.parent();
    while let Some(p) = parent {
        let m = fs::symlink_metadata(p).map_err(|e| io_error(p, e))?;
        if !m.is_dir() || m.file_type().is_symlink() {
            return Err(invalid("export parent must be a real directory"));
        }
        parent = p.parent();
    }
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder
    };
    #[cfg(not(unix))]
    let builder = fs::DirBuilder::new();
    builder.create(out).map_err(|e| io_error(out, e))
}

impl OpenStore {
    /// Writes `out/events.jsonl` with what `ledgers` hold beyond `since`, the sealed history first when the cursor
    /// does not have it. `ledgers` of `None` is every ledger. Answers `{out, cursor, deferred, missing}`, and
    /// `eventsGoneBelowFloor` naming the ledgers whose older events are no longer here.
    pub fn export(
        &self,
        ledgers: Option<&[LedgerId]>,
        since: Option<&str>,
        out: &Path,
    ) -> Result<Value, Error> {
        let since = since.map(parse_cursor).transpose()?.unwrap_or_default();
        let ledgers = match ledgers {
            Some(ledgers) => ledgers.to_vec(),
            None => self.ledgers()?,
        };
        let legacy = if ledgers.iter().any(|l| l.as_str() == "project") {
            legacy_events(&self.dir, self.state_root.as_deref())?
        } else {
            Vec::new()
        };
        let digest = if legacy.is_empty() {
            None
        } else {
            let identities: Vec<_> = legacy.iter().map(LegacyEvent::identity).collect();
            Some(sha256(&line(&identities)?))
        };
        let ordered = self.ordered(&ledgers)?;
        let mut bytes = Vec::new();
        if since.legacy_digest != digest {
            for event in &legacy {
                bytes.extend_from_slice(event.raw.as_bytes());
                bytes.push(b'\n');
            }
        }
        let mut cover = Positions::new();
        for event in &ordered.events {
            let writer = stream_key(event);
            if event.seq > since.cover.get(&writer).copied().unwrap_or(0) {
                bytes.extend(event.canonical_line()?);
            }
            let high = cover.entry(writer).or_default();
            *high = (*high).max(event.seq);
        }
        let cursor = Cursor {
            streams: ledgers.iter().map(|l| l.as_str().to_owned()).collect(),
            project_order: true,
            cover,
            legacy_digest: digest,
            deferred: ordered.deferred.iter().map(|e| e.h.clone()).collect(),
            ..Cursor::default()
        };
        destination(out)?;
        if fgos_durable_file::install_once_with_mode(out, "events.jsonl", &bytes, 0o600)
            .map_err(|e| io_error(&out.join("events.jsonl"), e.source))?
            != fgos_durable_file::Installed::Created
        {
            return Err(invalid("export file already exists"));
        }
        let mut answer = json!({"out":out,"cursor":cursor,"deferred":ordered.deferred,"missing":ordered.missing});
        // What was pruned or taken in as a snapshot is state here, not events: the file cannot hold it.
        let mut floored = Vec::new();
        if let Some(db) = self.local.database()? {
            for ledger in &ledgers {
                if db.floor(ledger)?.is_some() {
                    floored.push(ledger.as_str());
                }
            }
        }
        if !floored.is_empty() {
            answer["eventsGoneBelowFloor"] = json!(floored);
        }
        Ok(answer)
    }
}
