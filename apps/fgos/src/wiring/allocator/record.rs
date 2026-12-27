//! What the deciding machine keeps of its decisions: each snapshot with the answer made on it, a shadow policy's answer
//! apart from it, and which policy did not decide. `supervisor replay` reads them; nothing here reads or writes a
//! ledger, so no answer kept here can reach one. This file depends on no other file of the host.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, RecvTimeoutError};
use std::time::Duration;

use fgos_supervision::allocator::policy::Registry;
use fgos_supervision::allocator::snapshot::Snapshot;
use fgos_supervision::allocator::trial::{differences, Answer, Pair};
use fgos_supervision::allocator::{decide, digest, Notice};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Where the kept files are, under the main checkout.
const SNAPSHOTS: &str = ".fgos/runtime/allocator/snapshots";

/// The policies that did not decide in the last run, a line each.
const FELL_BACK: &str = ".fgos/runtime/allocator/fell-back";

/// The most differences one replay answers, over all its snapshots.
const DIFFERENCES: usize = 100;

fn write(dir: &Path, name: &str, value: &impl Serialize) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let bytes = serde_json::to_vec(value)?;
    fgos_durable_file::replace_durably_with_mode(dir, name, &bytes, 0o600)
        .map(drop)
        .map_err(|e| std::io::Error::other(e.to_string()))
}

/// Removes the oldest decisions, all their files together, beyond `keep_bytes`.
fn prune(dir: &Path, current: &str, keep_bytes: u64) -> std::io::Result<()> {
    let mut kept: BTreeMap<String, (std::time::SystemTime, u64, Vec<PathBuf>)> = BTreeMap::new();
    for entry in std::fs::read_dir(dir)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let (Ok(meta), Some((of, _))) = (entry.metadata(), name.split_once('.')) else {
            continue;
        };
        let group = kept
            .entry(of.to_owned())
            .or_insert((std::time::UNIX_EPOCH, 0, Vec::new()));
        group.0 = group.0.max(meta.modified()?);
        group.1 += meta.len();
        group.2.push(entry.path());
    }
    let mut kept: Vec<_> = kept.into_iter().collect();
    // Newest first, this one before any of the same instant.
    kept.sort_by_key(|(of, (at, ..))| (of != current, std::cmp::Reverse(*at)));
    let mut total = 0;
    for (_, (_, len, paths)) in kept {
        total += len;
        if total > keep_bytes {
            for path in paths {
                std::fs::remove_file(path)?;
            }
        }
    }
    Ok(())
}

/// Keeps `snapshot` and the answer made on it under the snapshot's digest.
pub fn keep(
    main: &Path,
    snapshot: &Snapshot,
    answer: &Answer,
    keep_bytes: u64,
) -> std::io::Result<()> {
    let dir = main.join(SNAPSHOTS);
    let name = digest(snapshot);
    write(&dir, &format!("{name}.json"), snapshot)?;
    write(&dir, &format!("{name}.decision.json"), answer)?;
    prune(&dir, &name, keep_bytes)
}

/// What a shadow pair answered on a snapshot the real one decided.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShadowAnswer {
    /// The configured names; empty where the real policy was run.
    pub item: String,
    pub machine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    /// Why there is no answer, or why part of it is the default's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// The configured shadow pair; an empty name is no choice.
pub struct Shadow {
    pub registry: Registry,
    pub item: String,
    pub machine: String,
    pub wait: Duration,
}

impl Shadow {
    /// Decides `snapshot` again under the shadow pair and keeps what it says apart. It runs on a thread of its own,
    /// which is left behind when it does not answer in time.
    pub fn run(
        self,
        main: &Path,
        snapshot: &Snapshot,
        real: &Answer,
        keep_bytes: u64,
    ) -> std::io::Result<()> {
        let unknown = |notices: &[Notice], kind: &str| {
            notices
                .iter()
                .any(|n| n.key.starts_with(&format!("policy-unknown:shadow {kind}:")))
        };
        let notices = self.registry.unknown_shadows(&self.item, &self.machine);
        let chosen = |name: &str, kind: &str| !name.is_empty() && !unknown(&notices, kind);
        let item = chosen(&self.item, "item");
        let machine = chosen(&self.machine, "machine");
        if !item && !machine {
            return Ok(());
        }
        let names = (
            if item {
                self.item.clone()
            } else {
                real.policies.item.name.clone()
            },
            if machine {
                self.machine.clone()
            } else {
                real.policies.machine.name.clone()
            },
        );
        let (registry, given, project) = (self.registry, snapshot.clone(), real.project.clone());
        let (send, answered) = sync_channel(1);
        std::thread::spawn(move || {
            let (policies, _) = registry.named(&names.0, &names.1);
            let decided = decide(&given, &project, &policies);
            let failed: Vec<String> = decided
                .notices
                .iter()
                .filter(|n| n.key.starts_with("policy-failed:"))
                .map(|n| n.text.clone())
                .collect();
            let _ = send.send((Answer::new(&project, &policies, &decided), failed));
        });
        let (answer, error) = match answered.recv_timeout(self.wait) {
            Ok((answer, failed)) => (Some(answer), (!failed.is_empty()).then(|| failed.join(" "))),
            Err(RecvTimeoutError::Timeout) => (
                None,
                Some(format!("no answer within {}ms", self.wait.as_millis())),
            ),
            Err(RecvTimeoutError::Disconnected) => (None, Some("it panicked".to_owned())),
        };
        let kept = ShadowAnswer {
            item: self.item,
            machine: self.machine,
            answer,
            error,
        };
        let dir = main.join(SNAPSHOTS);
        let name = digest(snapshot);
        write(&dir, &format!("{name}.shadow.json"), &kept)?;
        prune(&dir, &name, keep_bytes)
    }
}

/// Whether a notice says a policy did not decide.
pub fn is_policy(notice: &Notice) -> bool {
    notice.key.starts_with("policy-")
}

/// Records what `notices` say of the policies, replacing what an earlier run said.
pub fn note_fallback(main: &Path, notices: &[Notice]) {
    let path = main.join(FELL_BACK);
    let lines: Vec<String> = notices
        .iter()
        .filter(|n| is_policy(n))
        .map(|n| n.text.replace('\n', " "))
        .collect();
    // Only what is shown changes with this file: a failed write leaves the earlier words.
    let _ = if lines.is_empty() {
        std::fs::remove_file(path)
    } else {
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, lines.join("\n")))
    };
}

pub fn fell_back(main: &Path) -> Vec<String> {
    std::fs::read_to_string(main.join(FELL_BACK))
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Which kept snapshots a replay reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Which {
    Digest(String),
    /// The newest this many.
    Last(usize),
}

/// What `supervisor replay` asks.
#[derive(Debug, Clone)]
pub struct Replay {
    pub which: Which,
    /// Policies to decide with in place of the recorded ones.
    pub item: Option<String>,
    pub machine: Option<String>,
}

fn read<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(dir.join(name)).ok()?).ok()
}

/// The kept digests, the newest decision first.
fn kept(dir: &Path) -> Vec<String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Taken {
        taken_at: u64,
    }
    let mut all: Vec<(u64, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let of = name.strip_suffix(".decision.json")?;
            let taken: Taken = read(dir, &format!("{of}.json"))?;
            Some((taken.taken_at, of.to_owned()))
        })
        .collect();
    all.sort_by(|a, b| b.cmp(a));
    all.into_iter().map(|(_, of)| of).collect()
}

fn not_kept(of: &str) -> (&'static str, String) {
    (
        "snapshot-not-kept",
        format!(
            "the snapshot {of} is no longer kept here; only the machine that held the seat keeps one, up to \
             supervisor.allocator.snapshotKeepMb"
        ),
    )
}

/// Runs the core again on kept snapshots and answers where it says something else. Nothing is written.
pub fn replay(
    main: &Path,
    asked: &Replay,
    registry: &Registry,
) -> Result<Value, (&'static str, String)> {
    let dir = main.join(SNAPSHOTS);
    let named = |item: &str, machine: &str| {
        let (policies, unknown) = registry.named(item, machine);
        match unknown.first() {
            Some(notice) => Err(("unknown-policy", notice.text.clone())),
            None => Ok(policies),
        }
    };
    // A name asked for is refused before anything is read.
    let base = Pair::of(&Default::default());
    named(
        asked.item.as_deref().unwrap_or(&base.item.name),
        asked.machine.as_deref().unwrap_or(&base.machine.name),
    )?;
    let chosen = match &asked.which {
        Which::Digest(of) if of.bytes().all(|b| b.is_ascii_hexdigit()) => vec![of.clone()],
        Which::Digest(of) => return Err(not_kept(of)),
        Which::Last(n) => kept(&dir).into_iter().take(*n).collect(),
    };
    let mut room = DIFFERENCES;
    let mut answers = Vec::new();
    for of in chosen {
        let (Some(snapshot), Some(recorded)) = (
            read::<Snapshot>(&dir, &format!("{of}.json")),
            read::<Answer>(&dir, &format!("{of}.decision.json")),
        ) else {
            return Err(not_kept(&of));
        };
        let policies = named(
            asked
                .item
                .as_deref()
                .unwrap_or(&recorded.policies.item.name),
            asked
                .machine
                .as_deref()
                .unwrap_or(&recorded.policies.machine.name),
        )?;
        let decided = decide(&snapshot, &recorded.project, &policies);
        let replayed = Answer::new(&recorded.project, &policies, &decided);
        let same =
            serde_json::to_vec(&recorded.bodies).ok() == serde_json::to_vec(&replayed.bodies).ok();
        let mut cut = |all: Vec<fgos_supervision::allocator::trial::Difference>| {
            let left_out = all.len().saturating_sub(room);
            let shown: Vec<_> = all.into_iter().take(room).collect();
            room -= shown.len();
            (shown, left_out)
        };
        let (shown, left_out) = cut(differences(&recorded.bodies, &replayed.bodies));
        let mut answer = json!({
            "snapshot": of,
            "takenAt": snapshot.taken_at,
            "recorded": recorded.policies,
            "replayed": replayed.policies,
            "same": same,
            "differences": shown,
            "leftOut": left_out,
        });
        if let Some(shadow) = read::<ShadowAnswer>(&dir, &format!("{of}.shadow.json")) {
            let mut said = json!({ "item": shadow.item, "machine": shadow.machine });
            if let Some(other) = shadow.answer {
                let (shown, left_out) = cut(differences(&recorded.bodies, &other.bodies));
                said["differences"] = json!(shown);
                said["leftOut"] = json!(left_out);
            }
            if let Some(error) = shadow.error {
                said["error"] = json!(error);
            }
            answer["shadow"] = said;
        }
        answers.push(answer);
    }
    Ok(json!({ "snapshots": answers }))
}
