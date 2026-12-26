//! The one door to the history written before the store: the sealed tree on `refs/fgos/legacy`, pinned by the
//! tracked fence, holding files in the old layout. Only a reader that asks for it comes here; the durable place never
//! does. The order and identity rules are the frozen ones of that history: raw lines survive unchanged, and
//! provenance belongs to the reader, not the event.
use crate::{git_error, record::Seal};
use fgos_git::{
    GitDriver, HeadFact, Inspect, ListedTreeEntry, ObjectType, Oid, PathValue, RefPrefix, RefValue,
    RepoHandle, ResolveRepo, TreeEntry,
};
use fgos_store_core::{
    envelope::sha256,
    error::{invalid, Error, ErrorCode},
    ids::lowercase_hex,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Provenance {
    pub file: String,
    pub line: usize,
}
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyEvent {
    pub event: Value,
    pub raw: String,
    pub provenance: Provenance,
    timestamp: String,
    sort_file: String,
}
impl LegacyEvent {
    /// Verify the raw historical suffix without re-encoding the event.
    pub fn verify(&self) -> Result<(), Error> {
        if let Some(h) = self
            .event
            .get("h")
            .and_then(Value::as_str)
            .filter(|h| !h.is_empty())
        {
            let suffix = format!(",\"h\":\"{h}\"}}");
            let raw = self.raw.strip_suffix('\r').unwrap_or(&self.raw);
            let prefix = raw
                .strip_suffix(&suffix)
                .ok_or_else(|| invalid("legacy hash suffix missing"))?;
            if !lowercase_hex(h, 16) || sha256(format!("{prefix}}}").as_bytes())[..16] != *h {
                return Err(invalid("legacy hash mismatch"));
            }
        }
        Ok(())
    }
    /// Historical `h` remains the identity; absent or empty `h` uses the raw line.
    pub fn identity(&self) -> String {
        match self
            .event
            .get("h")
            .and_then(Value::as_str)
            .filter(|h| !h.is_empty())
        {
            Some(h) => format!("h:{h}"),
            None => format!("line:{}", self.raw),
        }
    }
}
pub fn parse_file(file: &str, raw: &str) -> Result<Vec<LegacyEvent>, Error> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut lines: Vec<_> = raw.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            let event: Value = serde_json::from_str(line).map_err(|e| {
                Error::new(
                    ErrorCode::StoreIntegrity,
                    format!("{file}:{}: {e}", index + 1),
                )
            })?;
            if !event.is_object()
                || !event["ts"].is_string()
                || event
                    .get("seq")
                    .is_some_and(|seq| !seq.is_null() && !seq.is_number())
            {
                return Err(Error::new(
                    ErrorCode::StoreIntegrity,
                    format!("invalid legacy event {file}:{}", index + 1),
                ));
            }
            let parsed = LegacyEvent {
                timestamp: event["ts"].as_str().unwrap().to_owned(),
                sort_file: file.to_owned(),
                event,
                raw: line.to_owned(),
                provenance: Provenance {
                    file: file.to_owned(),
                    line: index + 1,
                },
            };
            parsed.verify()?;
            Ok(parsed)
        })
        .collect()
}
/// Stable `(ts, file, seq ?? 0)` sort, followed by first-identity-wins dedupe.
/// Baseline uses file tag "". Caller supplies files in discovery order.
pub fn order(mut events: Vec<LegacyEvent>) -> Vec<LegacyEvent> {
    events.sort_by(|a, b| {
        a.timestamp
            .encode_utf16()
            .cmp(b.timestamp.encode_utf16())
            .then_with(|| a.sort_file.encode_utf16().cmp(b.sort_file.encode_utf16()))
            .then_with(|| {
                let seq =
                    |e: &LegacyEvent| e.event.get("seq").and_then(Value::as_f64).unwrap_or(0.0);
                seq(a)
                    .partial_cmp(&seq(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    let mut seen = HashSet::new();
    events
        .into_iter()
        .filter(|e| seen.insert(e.identity()))
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Fence {
    legacy_ref_oid: String,
    seal_digest: String,
    from_commit: String,
}

/// Reads the legacy history of one repository. It writes nothing and takes no lock.
pub struct LegacyDoor<'a> {
    driver: &'a GitDriver,
    repo: &'a RepoHandle,
}

impl<'a> LegacyDoor<'a> {
    pub fn new(driver: &'a GitDriver, repo: &'a RepoHandle) -> Self {
        Self { driver, repo }
    }

    /// Every event of the pinned history, in its historical order. A repository whose main checkout carries no fence
    /// has no legacy history.
    pub fn read(&self) -> Result<Vec<LegacyEvent>, Error> {
        let Some(pin) = self.pin()? else {
            return Ok(Vec::new());
        };
        let mut paths = Vec::new();
        for entry in self.entries(&pin)? {
            let file =
                std::str::from_utf8(&entry.path).map_err(|_| invalid("legacy provenance UTF8"))?;
            let work = file == "events.jsonl"
                || file
                    .strip_prefix("events/")
                    .is_some_and(|p| !p.contains('/') && p.ends_with(".jsonl"));
            if !work {
                continue;
            }
            if entry.kind != ObjectType::Blob || entry.mode != 0o100644 {
                return Err(invalid("unsafe legacy event entry"));
            }
            paths.push(entry.path.clone());
        }
        let mut events = Vec::new();
        for (path, bytes) in paths.iter().zip(self.blobs(&pin, &paths)?) {
            let file = std::str::from_utf8(path).map_err(|_| invalid("legacy provenance UTF8"))?;
            let bytes = bytes.ok_or_else(|| invalid("listed legacy path missing"))?;
            let tag = if file == "events.jsonl" {
                ""
            } else {
                file.rsplit('/').next().unwrap_or(file)
            };
            let mut parsed = parse_file(
                tag,
                std::str::from_utf8(&bytes).map_err(|_| invalid("legacy UTF8"))?,
            )?;
            for event in &mut parsed {
                event.provenance.file = file.into();
            }
            events.extend(parsed);
        }
        Ok(order(events))
    }

    /// The commit the fence pins, when there is a fence and every legacy ref here is that commit.
    pub fn pin(&self) -> Result<Option<Oid>, Error> {
        let Some(pin) = self.fenced()? else {
            return Ok(None);
        };
        let refs = self.legacy_refs()?;
        if refs.is_empty() {
            return Err(Error::new(
                ErrorCode::StoreRefspecMissing,
                "tracked legacy fence requires fetching legacy ref",
            ));
        }
        if refs.iter().any(|oid| *oid != pin) {
            return Err(Error::new(
                ErrorCode::StoreLegacyMismatch,
                "legacy ref does not match tracked fence",
            ));
        }
        Ok(Some(pin))
    }

    /// The commit the fence pins, with its seal checked against the fence; what the refs here point at is not looked
    /// at.
    pub fn fenced(&self) -> Result<Option<Oid>, Error> {
        // One fence for every linked worktree: the one at the HEAD of the trusted main checkout.
        let main = match self
            .driver
            .resolve_repo(self.repo.trusted_main_root(), self.repo.trusted_main_root())
            .map_err(git_error)?
        {
            ResolveRepo::Repository(main) if main.common_dir() == self.repo.common_dir() => main,
            _ => return Err(invalid("fence authority repository mismatch")),
        };
        let head = match self.driver.resolve_head(&main).map_err(git_error)? {
            HeadFact::Attached { commit, .. } | HeadFact::Detached { commit } => commit,
            HeadFact::Unborn { .. } => return Ok(None),
        };
        let fence = match self
            .driver
            .read_paths_at(&main, &head, &[b".fgos/events".to_vec()], 32 * 1024 * 1024)
            .map_err(git_error)?
            .pop()
            .map(|p| p.value)
        {
            Some(PathValue::Blob(bytes)) => bytes,
            Some(PathValue::Absent | PathValue::NotABlob(ObjectType::Tree)) => return Ok(None),
            Some(PathValue::Error(e)) => return Err(git_error(e)),
            _ => return Err(invalid("invalid fence observation")),
        };
        let fence: Fence = serde_json::from_slice(&fence).map_err(|e| invalid(e.to_string()))?;
        let pin = Oid::parse(&fence.legacy_ref_oid, self.repo.object_format())
            .map_err(|e| invalid(e.to_string()))?;
        let seal = self.seal(&pin)?;
        if fence.seal_digest != sha256(&seal.canonical_line()?)
            || !matches!(&seal, Seal::Legacy { from_commit, .. } if fence.from_commit == *from_commit)
        {
            return Err(Error::new(
                ErrorCode::StoreLegacyMismatch,
                "legacy seal differs from tracked fence",
            ));
        }
        Ok(Some(pin))
    }

    /// Whether the pinned tree holds exactly the data its seal names.
    pub fn verify(&self) -> Result<(), Error> {
        match self.pin()? {
            Some(pin) => self.verify_tree(&pin),
            None => Ok(()),
        }
    }

    /// [`Self::verify`] of a commit the fence already named.
    pub fn verify_tree(&self, pin: &Oid) -> Result<(), Error> {
        let Seal::Legacy {
            tree_of_fgos_events,
            ..
        } = self.seal(pin)?
        else {
            return Err(invalid("expected legacy seal"));
        };
        // The listing is recursive: blobs carry full paths, directories appear as their own rows.
        let mut blobs = BTreeMap::new();
        for e in self.entries(pin)? {
            let p = std::str::from_utf8(&e.path).map_err(|_| invalid("legacy path UTF8"))?;
            if p == "seal.json" {
                continue;
            }
            let directory = e.mode == 0o040000
                && e.kind == ObjectType::Tree
                && (p == "events" || p == "porting" || allowed(&format!("{p}/events.jsonl")));
            if directory {
                continue;
            }
            if e.mode != 0o100644 || e.kind != ObjectType::Blob || !allowed(p) {
                return Err(invalid("unsafe legacy tree entry"));
            }
            blobs.insert(e.path, e.oid);
        }
        // The seal names the data tree by id only: that tree object exists only in the clone that ran the import, so
        // every other clone recomputes the id from the published commit's own entries.
        if self.tree_id(&blobs)?.as_str() != tree_of_fgos_events {
            return Err(invalid("legacy tree differs from seal.treeOfFgosEvents"));
        }
        Ok(())
    }

    /// The local legacy ref and the one mirrored from each remote.
    pub fn legacy_refs(&self) -> Result<Vec<Oid>, Error> {
        let prefixes = ["refs/fgos/legacy", "refs/fgos/remotes/"]
            .map(|p| RefPrefix::parse(p).map_err(|e| invalid(e.to_string())));
        let [local, remotes] = prefixes;
        let listed = crate::list_refs(self.driver, self.repo, &[local?, remotes?])?;
        let mut found = Vec::new();
        for entry in listed {
            let name = entry.name.as_str();
            let mirrored = name
                .strip_prefix("refs/fgos/remotes/")
                .and_then(|rest| rest.split_once('/'))
                .is_some_and(|(_, rest)| rest == "legacy");
            if name == "refs/fgos/legacy" || mirrored {
                match entry.value {
                    RefValue::Direct(oid) => found.push(oid),
                    _ => return Err(invalid("symbolic legacy ref")),
                }
            }
        }
        Ok(found)
    }

    fn seal(&self, commit: &Oid) -> Result<Seal, Error> {
        let bytes = self
            .blobs(commit, &[b"seal.json".to_vec()])?
            .pop()
            .flatten()
            .ok_or_else(|| Error::new(ErrorCode::StoreGap, "seal.json missing"))?;
        Seal::parse(&bytes)
    }

    fn blobs(&self, commit: &Oid, paths: &[Vec<u8>]) -> Result<Vec<Option<Vec<u8>>>, Error> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        self.driver
            .read_paths_at(self.repo, commit, paths, 32 * 1024 * 1024)
            .map_err(git_error)?
            .into_iter()
            .map(|read| match read.value {
                PathValue::Blob(b) => Ok(Some(b)),
                PathValue::Absent => Ok(None),
                PathValue::Error(e) => Err(git_error(e)),
                PathValue::NotABlob(_) => Err(invalid("expected blob")),
            })
            .collect()
    }

    fn entries(&self, commit: &Oid) -> Result<Vec<ListedTreeEntry>, Error> {
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .driver
                .list_tree(self.repo, commit, b"", cursor, 100_000)
                .map_err(git_error)?;
            out.extend(page.entries);
            if page.complete {
                return Ok(out);
            }
            cursor = Some(
                page.next_cursor
                    .ok_or_else(|| invalid("tree continuation missing"))?,
            );
        }
    }

    /// The id of the tree these full-path blobs form, nested by directory, without writing objects.
    fn tree_id(&self, blobs: &BTreeMap<Vec<u8>, Oid>) -> Result<Oid, Error> {
        let mut dirs = BTreeMap::<Vec<u8>, BTreeMap<Vec<u8>, Oid>>::new();
        let mut entries = Vec::new();
        for (path, oid) in blobs {
            match path.iter().position(|b| *b == b'/') {
                Some(i) => {
                    dirs.entry(path[..i].to_vec())
                        .or_default()
                        .insert(path[i + 1..].to_vec(), oid.clone());
                }
                None => entries.push(TreeEntry {
                    name: path.clone(),
                    mode: 0o100644,
                    oid: oid.clone(),
                }),
            }
        }
        for (name, children) in dirs {
            entries.push(TreeEntry {
                name,
                mode: 0o040000,
                oid: self.tree_id(&children)?,
            });
        }
        entries.sort_by_key(|e| {
            let mut key = e.name.clone();
            if e.mode == 0o040000 {
                key.push(b'/');
            }
            key
        });
        let mut bytes = Vec::new();
        for e in &entries {
            bytes.extend_from_slice(format!("{:o} ", e.mode).as_bytes());
            bytes.extend_from_slice(&e.name);
            bytes.push(0);
            for pair in e.oid.as_str().as_bytes().as_chunks::<2>().0 {
                let hex = std::str::from_utf8(pair).map_err(|e| invalid(e.to_string()))?;
                bytes.push(u8::from_str_radix(hex, 16).map_err(|e| invalid(e.to_string()))?);
            }
        }
        self.driver
            .hash_object(self.repo, ObjectType::Tree, &bytes)
            .map_err(git_error)
    }
}

/// The paths a sealed legacy tree may hold, safe on every platform.
fn allowed(path: &str) -> bool {
    let p: Vec<_> = path.split('/').collect();
    let safe = |s: &str| {
        let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || stem
                .strip_prefix("COM")
                .or_else(|| stem.strip_prefix("LPT"))
                .is_some_and(|n| n.len() == 1 && "123456789".contains(n));
        !s.is_empty()
            && s != "."
            && s != ".."
            && !device
            && !s.ends_with(['.', ' '])
            && !s
                .chars()
                .any(|c| c.is_control() || "\\:<>\"|?*".contains(c))
    };
    p.iter().all(|s| safe(s))
        && (path == "events.jsonl"
            || path == "seal.json"
            || (p.len() == 2 && p[0] == "events" && p[1].strip_suffix(".jsonl").is_some_and(safe))
            // Porting events are read by nothing, but a sealed legacy tree may still hold them.
            || (p.len() >= 2 && p[0] == "porting" && p.last() == Some(&"events.jsonl")))
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn legacy_tree_paths_are_portable_to_windows() {
        for p in [
            "events/CON.jsonl",
            "events/a:b.jsonl",
            "events/Lpt1.jsonl",
            "events/trailing..jsonl",
            "porting/CON/events.jsonl",
        ] {
            assert!(!allowed(p), "{p}");
        }
        assert!(allowed("events/work.jsonl"));
        assert!(allowed("porting/docs/state/events.jsonl"));
    }
}
