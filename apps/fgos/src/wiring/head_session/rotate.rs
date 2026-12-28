//! `session rotate`, `session answered` and the rotation executor (were the Node `requestRotation`,
//! `markSuccessorAnswered` and `rotateHeadSession` of `src/session-host/`).
//!
//! A rotation replaces a long-lived head by a fresh one in two steps, never one. The request is checked
//! (`fgos_session_host::rotation::request`), written beside the lineage as `request-<id>.json` and handed to one
//! detached executor (`fgos internal session-rotate --request <file>`), and the caller gets its answer at once. The
//! executor starts the successor next to the old head while the old one still holds the role; the successor takes the
//! role only by answering (`session answered`, checked here and nowhere else), and the old head is ended only after
//! the answer is on disk and Identity names the successor the holder. Any failure ends the successor and leaves the
//! old head alone, with one incident line in the lineage; a role nobody holds afterwards is given back to the old
//! head. One rotation runs per lineage (the `session-rotation` lock); an executor that died is resolved by the next
//! rotation or answer from Identity (`resolve_orphan`). Files: `packages/session-host/contracts/rotation-files.v1.json`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Map, Value};

use fgos_session_host::placement;
use fgos_session_host::rotation::conversation::Talk;
use fgos_session_host::rotation::handoff_writer::{self, HandoffContent, HandoffWrite};
use fgos_session_host::rotation::request::{
    self as rq, check_measure, check_reason, check_stop_facts, incident, is_rotation_id,
    log_rotation, read_json, record_stop_trace, rotation_id_line, write_json, MAX_LIST, MAX_TEXT,
    NO_ROTATION_REASON,
};

use super::{check_head_args, head_key, head_role, iso, lineage_of, HeadRefusal};

const ROTATION_FILE: &str = "rotation.json";
const ANSWERED_FILE: &str = "answered.json";
const DEFAULT_ANSWER_WAIT_MS: i64 = 120_000;
const CLOSE_WAIT_MS: i64 = 60_000;
/// How long a manual rotation waits for the old head to end the turn it asked in, so the message it writes after the
/// request (where a head batches its open questions) is the one handed over.
const FINAL_TURN_WAIT_MS: i64 = 60_000;
const CUT_MARKER: &str = "…(earlier text cut)\n";

/// What the transcript of the old head says, for a manual rotation's handoff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LastRead {
    /// The old launch recorded no session folder.
    NoFolder,
    /// The folder is not readable yet (a run copy still to appear): looked at again until the wait ends.
    NotYet(String),
    Failed(String),
    Found {
        text: Option<String>,
        turn_ended: bool,
    },
}

/// The `sessionRotation` settings a rotation reads.
#[derive(Debug, Clone, Default)]
pub struct RotateConfig {
    pub answer_wait_ms: Option<i64>,
    pub keep: usize,
    pub reload: Vec<String>,
}

/// What the rotation needs from the machine; [`HostRotate`] is the real one.
pub trait RotatePorts {
    fn now_ms(&self) -> i64;
    fn sleep(&self, how_long: Duration);
    /// The pause between two looks at a file or at Identity.
    fn poll(&self) -> Duration;
    /// Identity's record of the live holder of `role`, or `None`.
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal>;
    /// Takes the lineage lock without waiting: a guard, or `None` while a rotation holds it.
    fn lock(&self, persona: &str, name: &str) -> Option<Box<dyn std::any::Any>>;
    /// Whether a rotation holds the lineage lock right now (nothing is taken).
    fn holds(&self, persona: &str, name: &str) -> bool;
    /// `alive`, `dead` or `unknown` for an executor's process record.
    fn judge(&self, record: &Value) -> &'static str;
    fn self_record(&self) -> Value;
    /// Asks the supervisor of the attempt in `run_dir` to end it; false when no request could be written.
    fn end(&self, run_dir: &str) -> bool;
    fn closed(&self, run_dir: &str) -> bool;
    /// The attempt was asked to stop or has closed.
    fn stopped(&self, run_dir: &str) -> bool;
    /// The host's one activity classifier calls the head's pane logged out.
    fn logged_out(&self, role: &str) -> bool;
    fn last_message(&self, run_dir: &str, key: Option<&str>) -> LastRead;
    fn final_turn_wait_ms(&self) -> i64;
    /// The talk with a person the successor is told of.
    fn talk(&self, _persona: &str, _name: &str) -> Option<Talk> {
        None
    }
    /// The project-relative path of the head's task file.
    fn task_path(&self, persona: &str, name: &str) -> Result<Option<String>, HeadRefusal>;
    /// The persona's `sessionRotation` settings.
    fn config(&self, persona: &str) -> Result<RotateConfig, HeadRefusal>;
    /// The project has the relative path `rel`.
    fn exists(&self, rel: &str) -> bool;
    fn next_gen(&self, persona: &str, name: &str) -> u64;
    /// Starts the successor next to the slot `beside`: `{ key, placement, runDir, persona, ... }`.
    fn place(
        &self,
        persona: &str,
        name: &str,
        beside: Option<&str>,
        gen: u64,
    ) -> Result<Value, HeadRefusal>;
    /// Asks the old head's own supervisor to register its role again.
    fn restore_role(&self, old_run_dir: &str, persona: &str, name: &str) -> Result<(), String>;
    /// The provider and account the old generation leased.
    fn lease(&self, persona: &str, name: &str, gen: Option<u64>) -> Option<(String, String)>;
    fn quarantine(&self, provider: &str, account: &str, until: &str) -> Result<(), String>;
    /// The newest supervised run of the successor `key` (an executor that died before it saved the placement).
    fn orphan_successor(&self, key: &str, persona: &str) -> Option<Value>;
    fn activation_id(&self) -> Option<String>;
    /// Starts the detached executor on `request_file`, its output appended to `log`: its pid.
    fn spawn_executor(&self, request_file: &Path, log: &Path) -> Result<u32, String>;
    fn random_hex(&self, bytes: usize) -> String;
}

fn fail(code: &str, message: impl Into<String>) -> HeadRefusal {
    HeadRefusal::new(code, message)
}

fn from_rq(r: rq::Refused) -> HeadRefusal {
    HeadRefusal::new(r.code, r.message)
}

/// A request as the executor reads it back.
#[derive(Debug, Clone)]
pub struct Checked {
    pub persona: String,
    pub name: String,
    pub reason: String,
    pub stop_facts: Map<String, Value>,
    pub measure: Option<Value>,
}

/// `{ persona, name, reason, stopFacts?, measure? }` checked: the lineage names, the reason (`none` only beside a
/// measure), the stop facts and the measure.
pub fn check_request(request: &Value) -> Result<Checked, HeadRefusal> {
    let persona = request["persona"].as_str().unwrap_or_default();
    let name = request["name"].as_str().unwrap_or_default();
    check_head_args(persona, name, None)?;
    let measure = check_measure(request.get("measure")).map_err(from_rq)?;
    let reason = check_reason(request.get("reason"), measure.is_some()).map_err(from_rq)?;
    let stop_facts = check_stop_facts(request.get("stopFacts")).map_err(from_rq)?;
    Ok(Checked {
        persona: persona.into(),
        name: name.into(),
        reason,
        stop_facts,
        measure,
    })
}

fn checked_json(root: &Path, c: &Checked) -> Value {
    let mut value = json!({
        "persona": c.persona, "name": c.name, "reason": c.reason, "projectRoot": root.display().to_string(), "stopFacts": c.stop_facts,
    });
    if let Some(m) = &c.measure {
        value["measure"] = m.clone();
    }
    value
}

/// The one entry that asks for a rotation, for every caller (`fgos session rotate`, the request socket's `session
/// rotate`): checks the request, writes it under the lineage folder and starts the detached executor, then answers at
/// once `{ started: true, pid }` or `{ started: false, reason }` (`below-threshold`, `rotation-in-progress`,
/// `spawn-failed`). A request that carries a measure leaves one stop-trace line; a refused one, one incident line.
pub fn request_rotation(
    root: &Path,
    request: &Value,
    ports: &dyn RotatePorts,
) -> Result<Value, HeadRefusal> {
    let checked = match check_request(request) {
        Ok(c) => c,
        Err(r) => {
            // A malformed measure still belongs to a Stop, but an invalid lineage never becomes a write path.
            if request.get("measure").is_some() {
                let names = (request["persona"].as_str(), request["name"].as_str());
                if let (Some(p), Some(n)) = names {
                    if check_head_args(p, n, None).is_ok() {
                        if let Ok(dir) = lineage_of(root, p, n) {
                            incident(
                                &dir,
                                &iso(ports.now_ms()),
                                &json!({ "event": "stop-failed", "code": r.code, "detail": cut(&r.message, 300) }),
                            );
                        }
                    }
                }
            }
            return Err(r);
        }
    };
    let dir = lineage_of(root, &checked.persona, &checked.name)?;
    let outcome = start_rotation(root, &checked, &dir, ports);
    if let Some(m) = &checked.measure {
        let ended = if outcome["started"] == json!(true) {
            json!("started")
        } else {
            outcome["reason"].clone()
        };
        record_stop_trace(
            &dir,
            &iso(ports.now_ms()),
            &json!({
                "fraction": m["fraction"], "source": m["source"], "stale": m["stale"], "decision": m["decision"],
                "reason": checked.reason, "outcome": ended,
            }),
        );
    }
    Ok(outcome)
}

fn start_rotation(root: &Path, checked: &Checked, dir: &Path, ports: &dyn RotatePorts) -> Value {
    if checked.reason == NO_ROTATION_REASON {
        return json!({ "started": false, "reason": "below-threshold" });
    }
    if ports.holds(&checked.persona, &checked.name) {
        return json!({ "started": false, "reason": "rotation-in-progress" });
    }
    let name = format!("request-{}.json", ports.random_hex(6));
    let mut request = checked_json(root, checked);
    request["requestedAt"] = json!(iso(ports.now_ms()));
    let file = dir.join(&name);
    let at = iso(ports.now_ms());
    if let Err(e) = write_json(dir, &name, &request) {
        incident(
            dir,
            &at,
            &json!({ "event": "rotation-not-started", "code": "request-unwritable", "detail": cut(&e.to_string(), 300) }),
        );
        return json!({ "started": false, "reason": "request-unwritable" });
    }
    match ports.spawn_executor(&file, &dir.join("rotation.log")) {
        Ok(pid) => json!({ "started": true, "pid": pid }),
        Err(why) => {
            let _ = std::fs::remove_file(&file);
            incident(
                dir,
                &at,
                &json!({ "event": "rotation-not-started", "code": "spawn-failed", "detail": why }),
            );
            json!({ "started": false, "reason": "spawn-failed" })
        }
    }
}

/// What `session answered` carries.
#[derive(Debug, Clone, Default)]
#[cfg_attr(not(unix), allow(dead_code))]
pub struct Answer {
    pub persona: String,
    pub name: String,
    /// The successor's own attempt key (its envelope's unit run id), never an argument.
    pub key: String,
    pub session_id: String,
    pub rotation_id: String,
    pub message: String,
}

/// Records the first answer of the successor, the one fact the executor waits for: refused `no-rotation-pending`
/// when the lineage has no rotation waiting for that key, `answer-mismatch` when the rotation id is not exactly the
/// pending one, `rotation-in-progress` while an orphan rotation is being resolved. Answers `{ accepted, gen }`.
#[cfg_attr(not(unix), allow(dead_code))]
pub fn mark_answered(
    root: &Path,
    a: &Answer,
    ports: &dyn RotatePorts,
) -> Result<Value, HeadRefusal> {
    check_head_args(&a.persona, &a.name, None)?;
    if a.session_id.is_empty() || units(&a.session_id) > 200 {
        return Err(fail("bad-args", "sessionId must be a non-empty string"));
    }
    if !is_rotation_id(&a.rotation_id) {
        return Err(fail(
            "bad-args",
            "rotationId must be the 16 hex characters of the handoff's rotation id line",
        ));
    }
    if a.message.trim().is_empty() || units(&a.message) > MAX_TEXT {
        return Err(fail(
            "bad-args",
            format!("message must be a non-empty string of at most {MAX_TEXT} characters"),
        ));
    }
    let dir = lineage_of(root, &a.persona, &a.name)?;
    if resolve_orphan(root, &a.persona, &a.name, ports)? == Some(false) {
        return Err(fail(
            "rotation-in-progress",
            "the orphan rotation is being resolved",
        ));
    }
    let pending = read_json(&dir.join(ROTATION_FILE)).filter(|p| p["successorKey"] == json!(a.key));
    let Some(pending) = pending else {
        return Err(fail(
            "no-rotation-pending",
            format!(
                "{} has no rotation waiting for {}",
                head_role(&a.persona, &a.name),
                a.key
            ),
        ));
    };
    if pending["id"] != json!(a.rotation_id) {
        return Err(fail(
            "answer-mismatch",
            "rotationId is not the id of the pending rotation",
        ));
    }
    let record = json!({
        "gen": pending["gen"], "key": a.key, "sessionId": a.session_id,
        "message": handoff_writer::redact_text(&a.message), "answeredAt": iso(ports.now_ms()),
    });
    write_json(&dir, ANSWERED_FILE, &record)
        .map_err(|e| fail("answer-unwritable", e.to_string()))?;
    Ok(json!({ "accepted": true, "gen": pending["gen"] }))
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

fn cut(text: &str, chars: usize) -> String {
    text.chars().take(chars).collect()
}

/// The terminal slot key of an Identity record (`ids.terminal.key`).
fn slot_key(record: &Value) -> Option<&str> {
    record["ids"]["terminal"]["key"]
        .as_str()
        .filter(|k| !k.is_empty())
}

fn session_of(record: &Value) -> Value {
    record.get("id").cloned().unwrap_or(Value::Null)
}

fn executor_verdict(pending: Option<&Value>, ports: &dyn RotatePorts) -> &'static str {
    // A malformed or legacy record is not a process identity and never reaches the judge.
    let Some(record) = pending.map(|p| &p["executor"]) else {
        return "unknown";
    };
    let pid_ok = record["pid"].as_u64().is_some_and(|p| p > 0);
    let start_ok = record["startTime"].as_str().is_some_and(|s| !s.is_empty());
    if !pid_ok || !start_ok {
        return "unknown";
    }
    ports.judge(record)
}

fn placement_record(
    role: &str,
    gen: &Value,
    successor: &Value,
    started_at: &str,
    ports: &dyn RotatePorts,
) -> Value {
    let mut record = json!({
        "role": role, "gen": gen, "placement": successor["placement"], "runDir": successor["runDir"],
        "persona": successor["persona"], "startedAt": started_at,
    });
    if let Some(id) = ports.activation_id() {
        record["activationId"] = json!(id);
    }
    record
}

/// Resolves the rotation of a proven-dead executor from Identity: completed when the successor holds the role,
/// abandoned otherwise. `None`: nothing to resolve; `Some(false)`: the lock was busy; `Some(true)`: resolved.
pub fn resolve_orphan(
    root: &Path,
    persona: &str,
    name: &str,
    ports: &dyn RotatePorts,
) -> Result<Option<bool>, HeadRefusal> {
    let dir = lineage_of(root, persona, name)?;
    let file = dir.join(ROTATION_FILE);
    if executor_verdict(read_json(&file).as_ref(), ports) != "dead" {
        return Ok(None);
    }
    let Some(_lock) = ports.lock(persona, name) else {
        return Ok(Some(false));
    };
    let Some(pending) = read_json(&file).filter(|p| executor_verdict(Some(p), ports) == "dead")
    else {
        return Ok(None);
    };
    let role = head_role(persona, name);
    let holder = ports.holder(&role)?;
    let successor = match pending.get("successor").filter(|s| !s.is_null()) {
        Some(s) => Some(s.clone()),
        None => pending["successorKey"]
            .as_str()
            .and_then(|k| ports.orphan_successor(k, persona)),
    };
    let answered = read_json(&dir.join(ANSWERED_FILE));
    let holds = holder.as_ref().is_some_and(|h| {
        let head = &h["ids"]["head"];
        answered.as_ref().is_some_and(|a| {
            a["gen"] == pending["gen"]
                && a["key"] == pending["successorKey"]
                && session_of(h) == a["sessionId"]
        }) || (head["persona"] == json!(persona)
            && head["name"] == json!(name)
            && head["gen"] == pending["gen"])
            || successor
                .as_ref()
                .and_then(|s| s["placement"]["key"].as_str())
                .is_some_and(|k| slot_key(h) == Some(k))
    });
    let succ_run = successor.as_ref().and_then(|s| s["runDir"].as_str());
    let old = pending
        .get("old")
        .filter(|o| !o.is_null())
        .cloned()
        .or_else(|| placement::read(&dir).ok().flatten());
    let complete = holds && succ_run.is_some();
    if complete {
        let successor = successor
            .as_ref()
            .expect("a run directory names a successor");
        if successor["placement"]["key"].as_str().is_none() {
            return Err(fail(
                "placement-unknown",
                "the orphan rotation has no recorded successor placement",
            ));
        }
        let Some(old_run) = old.as_ref().and_then(|o| o["runDir"].as_str()) else {
            return Err(fail(
                "placement-unknown",
                "the orphan rotation has no recorded head placement",
            ));
        };
        let started = pending["startedAt"].as_str().unwrap_or_default();
        placement::write(
            &dir,
            &placement_record(&role, &pending["gen"], successor, started, ports),
        )
        .map_err(|e| fail("placement-unwritable", e.to_string()))?;
        if !ports.end(old_run) {
            return Err(fail(
                "cancel-unwritable",
                "the orphan rotation could not request the old head to stop",
            ));
        }
    } else if let Some(run) = succ_run {
        if !ports.end(run) {
            return Err(fail(
                "cancel-unwritable",
                "the orphan rotation could not request the successor to stop",
            ));
        }
    }
    let _ = std::fs::remove_file(&file);
    incident(
        &dir,
        &iso(ports.now_ms()),
        &json!({
            "event": "resolved-orphan", "role": role, "id": pending["id"], "outcome": if complete { "completed" } else { "abandoned" },
        }),
    );
    Ok(Some(true))
}

/// `text` within [`MAX_TEXT`] UTF-16 units, keeping its END (a head batches its open questions there), the cut marked.
fn bounded(text: &str) -> String {
    if units(text) <= MAX_TEXT {
        return text.to_owned();
    }
    let keep = MAX_TEXT - units(CUT_MARKER);
    let mut tail: Vec<char> = Vec::new();
    let mut used = 0;
    for c in text.chars().rev() {
        if used + c.len_utf16() > keep {
            break;
        }
        used += c.len_utf16();
        tail.push(c);
    }
    format!("{CUT_MARKER}{}", tail.into_iter().rev().collect::<String>())
}

fn last_message_of_old(old: &Value, ports: &dyn RotatePorts) -> String {
    let until = ports.now_ms() + ports.final_turn_wait_ms();
    let run_dir = old["runDir"].as_str().unwrap_or_default();
    let key = old["placement"]["key"].as_str();
    loop {
        match ports.last_message(run_dir, key) {
            LastRead::NoFolder => {
                return "(not found: the old session's launch recorded no session folder)".into()
            }
            LastRead::NotYet(_) if ports.now_ms() < until => {}
            LastRead::NotYet(why) | LastRead::Failed(why) => return format!("(not found: {why})"),
            LastRead::Found { text, turn_ended } if turn_ended || ports.now_ms() >= until => {
                return match text.filter(|t| !t.is_empty()) {
                    Some(t) => bounded(&t),
                    None => "(the old session wrote no assistant message)".into(),
                };
            }
            LastRead::Found { .. } => {}
        }
        ports.sleep(ports.poll());
    }
}

/// One rotation in flight: what the steps after the successor started share.
struct Run<'a> {
    root: &'a Path,
    dir: PathBuf,
    role: String,
    persona: String,
    name: String,
    ports: &'a dyn RotatePorts,
    old: Value,
    gen: Option<u64>,
    successor_key: Option<String>,
    successor: Option<Value>,
}

impl Run<'_> {
    fn at(&self) -> String {
        iso(self.ports.now_ms())
    }
    fn incident(&self, line: Value) {
        incident(&self.dir, &self.at(), &line);
    }
    fn old_run(&self) -> &str {
        self.old["runDir"].as_str().unwrap_or_default()
    }
    fn successor_run(&self) -> String {
        self.successor
            .as_ref()
            .and_then(|s| s["runDir"].as_str())
            .unwrap_or_default()
            .to_owned()
    }

    /// The successor holds the role from here on and is never ended by this path: each step reports its own failure.
    fn complete(&self, answered: &Value, how: Option<&str>) -> Value {
        let successor = self
            .successor
            .as_ref()
            .expect("a completed rotation has a successor");
        let record = placement_record(
            &self.role,
            &json!(self.gen),
            successor,
            &self.at(),
            self.ports,
        );
        if let Err(e) = placement::write(&self.dir, &record) {
            self.incident(json!({ "event": "step-failed", "step": "record-placement", "role": self.role, "detail": cut(&e.to_string(), 300) }));
        }
        let _ = std::fs::remove_file(self.dir.join(ROTATION_FILE));
        let old_ended = self.ports.end(self.old_run());
        if !old_ended {
            self.incident(json!({ "event": "old-not-ended", "role": self.role, "code": "cancel-unwritable", "detail": format!("no stop request could be written for {}", self.old_run()) }));
        }
        if let Some(how) = how {
            self.incident(json!({ "event": "rotation-completed", "role": self.role, "how": how, "session": answered["sessionId"] }));
        }
        json!({ "rotated": true, "key": successor["key"], "gen": self.gen, "oldEnded": old_ended })
    }

    /// After an ended successor exactly one live head holds the role: a late take that landed on it leaves nobody,
    /// so the old head registers the role again through its own supervisor.
    fn keep_one_holder(&self) {
        let until = self.ports.now_ms() + CLOSE_WAIT_MS;
        let run = self.successor_run();
        while !self.ports.closed(&run) && self.ports.now_ms() < until {
            self.ports.sleep(self.ports.poll());
        }
        if !self.ports.closed(&run) {
            self.incident(json!({ "event": "successor-not-closed", "role": self.role, "detail": format!("{run} has no closed record after {CLOSE_WAIT_MS} ms") }));
        }
        match self.ports.holder(&self.role) {
            Err(e) => self.incident(json!({ "event": "role-unchecked", "role": self.role, "detail": format!("Identity could not say who holds the role ({})", e.code) })),
            Ok(Some(_)) => {}
            Ok(None) => match self.ports.restore_role(self.old_run(), &self.persona, &self.name) {
                Ok(()) => self.incident(json!({ "event": "role-restored", "role": self.role, "detail": "a late take landed on the ended successor; the old head registered the role again" })),
                Err(why) => self.incident(json!({ "event": "no-live-head", "role": self.role, "detail": format!("nobody holds the role and the old head could not take it back ({why})") })),
            },
        }
    }

    /// Identity is the authority on who holds the role: a deadline that passed while the role was moving finishes
    /// the rotation instead of ending the holder. `rotation.json` goes first, so no later answer is accepted.
    fn abandon(&self, code: &str, detail: &str) -> Value {
        let _ = std::fs::remove_file(self.dir.join(ROTATION_FILE));
        if self.successor.is_some() {
            let holder = match self.ports.holder(&self.role) {
                Ok(h) => h,
                Err(e) => {
                    self.incident(json!({ "event": "rotation-failed", "role": self.role, "code": code, "detail": detail, "successor": "kept",
                        "why": format!("Identity could not say who holds the role ({}), so nothing was ended", e.code) }));
                    return json!({ "rotated": false, "reason": code, "detail": detail, "successor": "kept" });
                }
            };
            let answered = read_json(&self.dir.join(ANSWERED_FILE));
            if let (Some(h), Some(a)) = (&holder, &answered) {
                if a["gen"] == json!(self.gen)
                    && a["key"] == json!(self.successor_key)
                    && session_of(h) == a["sessionId"]
                {
                    return self.complete(
                        a,
                        Some(&format!(
                            "{code}, but Identity already named the successor holder"
                        )),
                    );
                }
            }
            if !self.ports.end(&self.successor_run()) {
                self.incident(json!({ "event": "successor-not-ended", "code": code, "detail": format!("no stop request could be written for {}", self.successor_run()) }));
            } else {
                self.keep_one_holder();
            }
        }
        let ended = if self.successor.is_some() {
            "ended"
        } else {
            "none"
        };
        self.incident(json!({ "event": "rotation-failed", "role": self.role, "code": code, "detail": detail, "successor": ended }));
        json!({ "rotated": false, "reason": code, "detail": detail })
    }
}

/// Rotates the head of the request into a successor: `{ rotated: true, key, gen, oldEnded }`, or `{ rotated: false,
/// reason, ... }` with the old head still alive. A rotation already running for the lineage is a no-op
/// (`rotation-in-progress`).
pub fn rotate(root: &Path, request: &Value, ports: &dyn RotatePorts) -> Value {
    let checked = match check_request(request) {
        Ok(c) => c,
        Err(r) => return json!({ "rotated": false, "reason": r.code, "detail": r.message }),
    };
    let (persona, name) = (checked.persona.clone(), checked.name.clone());
    let dir = match lineage_of(root, &persona, &name) {
        Ok(d) => d,
        Err(r) => return json!({ "rotated": false, "reason": r.code, "detail": r.message }),
    };
    let busy = json!({ "rotated": false, "reason": "rotation-in-progress" });
    match resolve_orphan(root, &persona, &name, ports) {
        Ok(Some(false)) => return busy,
        Ok(_) => {}
        Err(r) => return json!({ "rotated": false, "reason": r.code, "detail": r.message }),
    }
    let Some(_lock) = ports.lock(&persona, &name) else {
        return busy;
    };
    if executor_verdict(read_json(&dir.join(ROTATION_FILE)).as_ref(), ports) == "alive" {
        return busy;
    }
    let mut run = Run {
        root,
        dir,
        role: head_role(&persona, &name),
        persona,
        name,
        ports,
        old: Value::Null,
        gen: None,
        successor_key: None,
        successor: None,
    };
    match rotate_steps(&mut run, &checked) {
        Ok(v) => v,
        Err(r) => run.abandon(&r.code, &cut(&r.message, 500)),
    }
}

fn rotate_steps(run: &mut Run<'_>, c: &Checked) -> Result<Value, HeadRefusal> {
    let ports = run.ports;
    let (persona, name, role) = (run.persona.clone(), run.name.clone(), run.role.clone());
    let old = placement::read(&run.dir)
        .ok()
        .flatten()
        .filter(|o| o["runDir"].is_string());
    let Some(old) = old else {
        return Ok(run.abandon(
            "placement-unknown",
            &format!(
                "{role} has no recorded placement with its run directory under {}",
                run.dir.display()
            ),
        ));
    };
    run.old = old.clone();
    let Some(holder) = ports.holder(&role)? else {
        return Ok(run.abandon(
            "old-not-live",
            &format!("{role} is not held by a live session, there is nothing to rotate"),
        ));
    };
    let config = ports.config(&persona)?;
    let bound = config.answer_wait_ms.unwrap_or(DEFAULT_ANSWER_WAIT_MS);
    if ports.stopped(run.old_run()) {
        return Ok(run.abandon(
            "old-not-live",
            &format!(
                "{role}: the old run was asked to stop or had closed, there is nothing to rotate"
            ),
        ));
    }
    // A head whose login is gone cannot finish a turn: it is stopped here and its successor starts. The fact comes
    // only from the host's one classifier; any doubt is "not logged out", so a head is never stopped on doubt.
    let logged_out = ports.logged_out(&role);
    if logged_out {
        run.incident(json!({ "event": "old-logged-out", "role": role, "detail": format!("{role}'s pane shows an expired login; it is stopped without waiting for its final turn") }));
        if !ports.end(run.old_run()) {
            run.incident(json!({ "event": "old-not-ended", "role": role, "code": "cancel-unwritable", "detail": format!("no stop request could be written for {}", run.old_run()) }));
        }
    }
    let id = ports.random_hex(8);
    let facts = &c.stop_facts;
    let text = |k: &str| facts.get(k).and_then(Value::as_str).map(str::to_owned);
    let last = match text("lastAssistantMessage") {
        Some(m) => Some(m),
        None if logged_out => Some("(not found: the old session's login had expired)".into()),
        None if c.reason == "manual" => Some(last_message_of_old(&old, ports)),
        None => None,
    };
    let task = ports.task_path(&persona, &name).unwrap_or_else(|e| {
        run.incident(json!({ "event": "task-failed", "role": role, "code": e.code, "detail": cut(&e.message, 300) }));
        None
    });
    let base: Vec<String> = match facts.get("portfolio").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .filter_map(|p| p.as_str().map(str::to_owned))
            .collect(),
        None => config
            .reload
            .iter()
            .filter(|p| !p.is_empty() && units(p) <= 300)
            .take(MAX_LIST)
            .cloned()
            .collect(),
    };
    let candidates: Vec<String> = match &task {
        Some(t) => std::iter::once(t.clone())
            .chain(base.into_iter().filter(|p| p != t))
            .collect(),
        None => base,
    };
    let portfolio = candidates
        .into_iter()
        .filter(|p| !Path::new(p).is_absolute() && ports.exists(p))
        .collect();
    let old_key = old["placement"]["key"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let session_id = text("sessionId").unwrap_or_else(|| old_key.clone());
    let list = |k: &str| {
        facts
            .get(k)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let handoff = handoff_writer::write_handoff(
        &run.root.join(".fgos"),
        &HandoffWrite {
            persona: &persona,
            name: &name,
            session_id: &session_id,
            rotate: &c.reason,
            keep: config.keep,
            now_ms: ports.now_ms(),
            content: HandoffContent {
                portfolio,
                delta: format!(
                    "{}\n{}",
                    rotation_id_line(&id),
                    text("delta").unwrap_or_default()
                ),
                last_assistant_message: last,
                pending_question: text("pendingQuestion"),
                session_crons: list("sessionCrons"),
                background_tasks: list("backgroundTasks"),
                talk: ports.talk(&persona, &name),
                ..Default::default()
            },
        },
    )
    .map_err(|e| fail(e.code(), e.to_string()))?;
    let gen = ports.next_gen(&persona, &name);
    let successor_key = head_key(&persona, &name, gen);
    run.gen = Some(gen);
    run.successor_key = Some(successor_key.clone());
    let _ = std::fs::remove_file(run.dir.join(ANSWERED_FILE));
    let pending = json!({
        "id": id, "successorKey": successor_key, "gen": gen, "reason": c.reason,
        "handoff": handoff.file_name().map(|f| f.to_string_lossy().into_owned()),
        "oldKey": old_key, "oldSession": session_of(&holder), "pendingQuestion": text("pendingQuestion"),
        "startedAt": run.at(), "executor": ports.self_record(), "old": old,
    });
    write_json(&run.dir, ROTATION_FILE, &pending)
        .map_err(|e| fail("rotation-unwritable", e.to_string()))?;
    if let Some(quota) = facts.get("quota") {
        quarantine_old_account(run, quota, old["gen"].as_u64());
    }
    // The successor's tab opens beside the slot the role holder's Identity record names.
    match ports.place(&persona, &name, slot_key(&holder), gen) {
        Ok(successor) => {
            let mut with = read_json(&run.dir.join(ROTATION_FILE)).unwrap_or(pending);
            with["successor"] = successor.clone();
            run.successor = Some(successor);
            let _ = write_json(&run.dir, ROTATION_FILE, &with);
        }
        Err(e) => {
            if !logged_out && ports.stopped(run.old_run()) {
                return Ok(run.abandon("old-not-live", &format!("{role}: the old run was asked to stop or had closed ({}), there is nothing to rotate", e.code)));
            }
            return Ok(run.abandon(&e.code, &e.message));
        }
    }
    let deadline = ports.now_ms() + bound;
    loop {
        if let Some(record) = read_json(&run.dir.join(ANSWERED_FILE)) {
            if record["gen"] == json!(gen) && record["key"] == json!(successor_key) {
                // Two holders seen while the role is being taken is transient: looked at again until the deadline.
                let now = match ports.holder(&role) {
                    Ok(h) => h,
                    Err(e) if e.code == "identity-ambiguous" => None,
                    Err(e) => return Err(e),
                };
                if now
                    .as_ref()
                    .is_some_and(|h| session_of(h) == record["sessionId"])
                {
                    return Ok(run.complete(&record, None));
                }
            }
        }
        if ports.now_ms() >= deadline {
            return Ok(run.abandon(
                "no-answer",
                &format!("no valid answer from {successor_key} within {bound} ms"),
            ));
        }
        ports.sleep(ports.poll());
    }
}

/// A rotation for a spent weekly quota quarantines the account the old generation leased until its reset, so the
/// successor binds another; a missing lease or reset time is one `rotation.log` line and the rotation goes on.
fn quarantine_old_account(run: &Run<'_>, quota: &Value, old_gen: Option<u64>) {
    let lease = run.ports.lease(&run.persona, &run.name, old_gen);
    let resets = quota["resetsAt"].as_str().filter(|r| !r.trim().is_empty());
    if lease.is_none() {
        log_rotation(
            &run.dir,
            &run.at(),
            &format!("missing lease record for quota rotation of {}", run.role),
        );
    }
    if resets.is_none() {
        log_rotation(
            &run.dir,
            &run.at(),
            &format!("missing reset time for quota rotation of {}", run.role),
        );
    }
    if let (Some((provider, account)), Some(until)) = (lease, resets) {
        if let Err(why) = run.ports.quarantine(&provider, &account, until) {
            log_rotation(
                &run.dir,
                &run.at(),
                &format!("failed to quarantine account {provider}/{account}: {why}"),
            );
        }
    }
}

/// `fgos internal session-rotate --request <file>`: the detached executor. Reads its request file (and removes it),
/// rotates, prints one result line; exits 0 when rotated or another rotation runs, 1 otherwise, 2 on bad usage.
pub fn executor_main(args: &[String]) -> i32 {
    let [flag, file] = args else {
        eprintln!("usage: fgos internal session-rotate --request <file>");
        return 2;
    };
    if flag != "--request" {
        eprintln!("usage: fgos internal session-rotate --request <file>");
        return 2;
    }
    let read = std::fs::read(file);
    let _ = std::fs::remove_file(file);
    let request: Value = match read
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
    {
        Ok(r) => r,
        Err(why) => {
            println!(
                "{}",
                json!({ "rotated": false, "reason": "bad-request", "detail": why })
            );
            return 1;
        }
    };
    let Some(root) = request["projectRoot"]
        .as_str()
        .filter(|r| Path::new(r).is_absolute())
        .map(PathBuf::from)
    else {
        println!(
            "{}",
            json!({ "rotated": false, "reason": "bad-request", "detail": "the request names no absolute project root" })
        );
        return 1;
    };
    let result = rotate(&root, &request, &HostRotate { root: &root });
    println!("{result}");
    i32::from(
        !(result["rotated"] == json!(true) || result["reason"] == json!("rotation-in-progress")),
    )
}

// ---- the machine's ports ------------------------------------------------------------------------

/// The machine's own ports.
pub struct HostRotate<'a> {
    pub root: &'a Path,
}

const POLL: Duration = Duration::from_secs(1);

impl HostRotate<'_> {
    fn lock_resource(&self, persona: &str, name: &str) -> fgos_holder_lock::Resource {
        let path = self
            .root
            .join(".fgos")
            .join("locks")
            .join(format!("session-rotation--{persona}-{name}.lock"));
        fgos_holder_lock::Resource::new("session-rotation", path)
    }
}

impl RotatePorts for HostRotate<'_> {
    fn now_ms(&self) -> i64 {
        super::now_ms()
    }
    fn sleep(&self, how_long: Duration) {
        std::thread::sleep(how_long);
    }
    fn poll(&self) -> Duration {
        POLL
    }
    fn holder(&self, role: &str) -> Result<Option<Value>, HeadRefusal> {
        super::identity_holder(role)
    }
    fn lock(&self, persona: &str, name: &str) -> Option<Box<dyn std::any::Any>> {
        let mut scope = fgos_holder_lock::LockScope::seeded(Vec::new()).ok()?;
        let params = std::collections::BTreeMap::from([
            (
                "fgosDir".to_owned(),
                self.root.join(".fgos").to_string_lossy().into_owned(),
            ),
            ("id".to_owned(), format!("{persona}-{name}")),
        ]);
        scope
            .acquire("session-rotation", &params, fgos_holder_lock::Wait::Try)
            .ok()?;
        Some(Box::new(scope))
    }
    fn holds(&self, persona: &str, name: &str) -> bool {
        // A probe that cannot be made proves no rotation; the executor takes the lock itself before it acts.
        matches!(
            fgos_holder_lock::probe(&self.lock_resource(persona, name)),
            Ok(fgos_holder_lock::Probe::Held)
        )
    }
    fn judge(&self, record: &Value) -> &'static str {
        use fgos_process::facts::{judge_here, Record, Verdict};
        match judge_here(&Record::from_json(record)) {
            Verdict::Alive => "alive",
            Verdict::Dead => "dead",
            Verdict::Unknown => "unknown",
        }
    }
    fn self_record(&self) -> Value {
        fgos_process::facts::self_identity().map_or(Value::Null, |t| t.to_record().to_json())
    }
    fn end(&self, run_dir: &str) -> bool {
        fgos_run_supervisor::controller::cancel::request_cancel(
            Path::new(run_dir),
            "session-rotation",
        )
    }
    fn closed(&self, run_dir: &str) -> bool {
        Path::new(run_dir).join("closed.json").exists()
    }
    fn stopped(&self, run_dir: &str) -> bool {
        let dir = Path::new(run_dir);
        dir.join("cancel-requested.json").exists() || dir.join("closed.json").exists()
    }
    fn logged_out(&self, role: &str) -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let mut command = std::process::Command::new(exe);
        command
            .args(["session", "read", role, "--lines", "1", "--json"])
            .current_dir(self.root)
            .stdin(std::process::Stdio::null());
        let Ok(fgos_process::spawn::Outcome::Exited(out)) =
            fgos_process::spawn::run_bounded_command(
                command,
                None,
                Duration::from_secs(20),
                |_| (),
            )
        else {
            return false;
        };
        says_logged_out(out.status.success(), &out.stdout)
    }
    fn last_message(&self, run_dir: &str, key: Option<&str>) -> LastRead {
        use fgos_session_host::rotation::last_message::{last_message, LastMessageError};
        let Some(folder) = fgos_execution::seat_session::seat_session_dir(Path::new(run_dir), key)
        else {
            return LastRead::NoFolder;
        };
        match last_message(&folder) {
            Ok(m) => LastRead::Found {
                text: m.text,
                turn_ended: m.turn_ended,
            },
            Err(e @ LastMessageError::NoSessionFolder(_)) => LastRead::NotYet(e.to_string()),
            Err(e) => LastRead::Failed(e.to_string()),
        }
    }
    fn talk(&self, persona: &str, name: &str) -> Option<Talk> {
        crate::wiring::conversation::recall(self.root, persona, name)
    }
    fn final_turn_wait_ms(&self) -> i64 {
        FINAL_TURN_WAIT_MS
    }
    fn task_path(&self, persona: &str, name: &str) -> Result<Option<String>, HeadRefusal> {
        crate::wiring::head_relay::task_of_head(self.root, persona, name)
            .map(|t| t.map(|t| t.path))
            .map_err(|r| HeadRefusal::new(r.code, r.message))
    }
    fn config(&self, persona: &str) -> Result<RotateConfig, HeadRefusal> {
        let invalid = |why: String| HeadRefusal::new("config-invalid", why);
        let section = super::rotation_section(self.root).map_err(invalid)?;
        let parsed = fgos_session_host::rotation::decide::RotationConfig::from_section(&section)
            .map_err(|e| invalid(e.to_string()))?;
        Ok(RotateConfig {
            answer_wait_ms: section["answerWaitMs"].as_i64(),
            keep: section["keep"].as_u64().map_or(10, |k| k as usize),
            reload: parsed.reload_of(persona).to_vec(),
        })
    }
    fn exists(&self, rel: &str) -> bool {
        self.root.join(rel).exists()
    }
    fn next_gen(&self, persona: &str, name: &str) -> u64 {
        super::start::StartPorts::next_gen(
            &super::start::HostStart { root: self.root },
            persona,
            name,
        )
    }
    fn place(
        &self,
        persona: &str,
        name: &str,
        beside: Option<&str>,
        gen: u64,
    ) -> Result<Value, HeadRefusal> {
        let args = super::start::StartArgs {
            persona: persona.into(),
            name: name.into(),
            for_question: None,
            beside: beside.map(str::to_owned),
        };
        let host = super::start::HostStart { root: self.root };
        // The successor replaces a head that ends once it answered, so it is seated even over the level.
        let placed = super::start::place_head(self.root, &args, Some(gen), None, true, &host)?;
        Ok(json!({
            "role": head_role(persona, name), "gen": placed.gen, "key": placed.placement["key"], "placement": placed.placement,
            "runDir": placed.run_dir, "cli": placed.cli, "persona": persona, "provider": placed.provider,
        }))
    }
    #[cfg(not(unix))]
    fn restore_role(&self, _old_run_dir: &str, _persona: &str, _name: &str) -> Result<(), String> {
        Err("head-request-unsupported".to_owned())
    }
    #[cfg(unix)]
    fn restore_role(&self, old_run_dir: &str, persona: &str, name: &str) -> Result<(), String> {
        let envelope =
            read_json(&Path::new(old_run_dir).join("envelope.json")).unwrap_or(Value::Null);
        let socket = envelope["session"]["requestSocketPath"]
            .as_str()
            .ok_or("the old head names no request socket")?;
        let id = format!("restore-{}", self.random_hex(6));
        fgos_run_supervisor::head_client::request_head(
            Path::new(socket),
            fgos_run_supervisor::head_request::RESTORE_VERB,
            &json!({ "persona": persona, "name": name }),
            &id,
            fgos_run_supervisor::head_client::REPLY_TIMEOUT,
        )
        .map(drop)
        .map_err(|e| e.code)
    }
    fn lease(&self, persona: &str, name: &str, gen: Option<u64>) -> Option<(String, String)> {
        let assignment = head_key(persona, name, gen?);
        let paths = crate::wiring::execution_routes::provider_capacity_paths(&json!({})).ok()?;
        let state: Value =
            serde_json::from_slice(&std::fs::read(paths["statePath"].as_str()?).ok()?).ok()?;
        let suffix = format!(":{assignment}");
        let (held, record) = state["assignments"]
            .as_object()?
            .iter()
            .find(|(k, _)| k.ends_with(&suffix))?;
        let provider = held.strip_suffix(&suffix)?;
        let account = record["accountId"].as_str()?;
        (!provider.is_empty() && !account.is_empty())
            .then(|| (provider.to_owned(), account.to_owned()))
    }
    fn quarantine(&self, provider: &str, account: &str, until: &str) -> Result<(), String> {
        crate::wiring::execution_routes::quarantine_account(&json!({
            "provider": provider, "accountId": account, "reasonCode": "quota-limit", "until": until, "resetKnown": true,
        }))
        .map(drop)
    }
    fn orphan_successor(&self, key: &str, persona: &str) -> Option<Value> {
        let runs = self
            .root
            .join(".fgos")
            .join("assignments")
            .join(key)
            .join("runs");
        let mut attempts: Vec<String> = std::fs::read_dir(&runs)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        attempts.sort();
        let run_dir = runs.join(attempts.last()?);
        let shown = run_dir.display().to_string();
        match read_json(&run_dir.join("envelope.json"))
            .and_then(|e| e["slot"]["key"].as_str().map(str::to_owned))
        {
            Some(slot) => Some(
                json!({ "key": slot, "placement": { "host": "terminal", "key": slot }, "runDir": shown, "persona": persona }),
            ),
            None => Some(json!({ "runDir": shown })),
        }
    }
    fn activation_id(&self) -> Option<String> {
        super::start::StartPorts::activation_id(&super::start::HostStart { root: self.root })
    }
    #[cfg(not(unix))]
    fn spawn_executor(&self, _request_file: &Path, _log: &Path) -> Result<u32, String> {
        Err("a detached rotation executor is started only on unix".to_owned())
    }
    #[cfg(unix)]
    fn spawn_executor(&self, request_file: &Path, log: &Path) -> Result<u32, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let argv: Vec<std::ffi::OsString> = vec![
            exe.into(),
            "internal".into(),
            "session-rotate".into(),
            "--request".into(),
            request_file.into(),
        ];
        fgos_process::mapped::spawn_detached(
            &argv,
            self.root,
            &[],
            &["FGOS_DISPATCH_DEPTH"],
            Some(log),
        )
        .map_err(|e| e.to_string())
    }
    fn random_hex(&self, bytes: usize) -> String {
        let mut buf = vec![0u8; bytes];
        // The system random source; a read that fails falls back to the clock and pid, still unique per call.
        if fgos_process::random::fill(&mut buf).is_err() {
            let seed = (super::now_ms() as u64) ^ (u64::from(std::process::id()) << 32);
            for (i, b) in buf.iter_mut().enumerate() {
                *b = (seed >> ((i % 8) * 8)) as u8 ^ i as u8;
            }
        }
        buf.iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Whether a `session read --json` answer says the head is logged out: only a successful read whose activity is
/// exactly `logged-out`; a failed read or an answer that does not parse never does.
fn says_logged_out(succeeded: bool, stdout: &[u8]) -> bool {
    let answer: Value = serde_json::from_slice(stdout).unwrap_or(Value::Null);
    succeeded && answer.get("data").unwrap_or(&answer)["activity"] == json!("logged-out")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn only_a_read_that_answers_activity_logged_out_makes_a_head_logged_out() {
        assert!(says_logged_out(
            true,
            br#"{"data":{"activity":"logged-out"}}"#
        ));
        assert!(says_logged_out(true, br#"{"activity":"logged-out"}"#));
        assert!(!says_logged_out(
            false,
            br#"{"data":{"activity":"logged-out"}}"#
        ));
        assert!(!says_logged_out(true, br#"{"data":{"activity":"idle"}}"#));
        assert!(!says_logged_out(true, b"garbage"));
        assert!(!says_logged_out(true, b""));
    }

    /// A machine whose clock moves only when the rotation sleeps, and whose Identity answers in a given order.
    struct Fake {
        root: PathBuf,
        clock: Cell<i64>,
        /// Identity's answers in order; the last one repeats. `Err` is a lookup that fails.
        holders: RefCell<Vec<Result<Option<Value>, HeadRefusal>>>,
        lock_busy: bool,
        holds: bool,
        verdict: &'static str,
        ended: RefCell<Vec<String>>,
        stopped: bool,
        logged_out: bool,
        reads: RefCell<Vec<LastRead>>,
        task: Result<Option<String>, HeadRefusal>,
        /// What `place` does: the successor, and whether it answers at once.
        place: Result<bool, HeadRefusal>,
        restore: Result<(), String>,
        restored: Cell<bool>,
        lease: Option<(String, String)>,
        quarantined: RefCell<Vec<String>>,
        orphan: Option<Value>,
        spawned: RefCell<Vec<PathBuf>>,
    }

    fn holder(session: &str, gen: u64) -> Value {
        json!({ "id": session, "ids": { "terminal": { "key": format!("slot-{session}") }, "head": { "persona": "secretary", "name": "miu", "gen": gen } } })
    }

    impl Fake {
        fn new(tag: &str) -> Fake {
            let root = fgos_process::test_support::temp_dir()
                .join(format!("head-rotate-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            let lineage = lineage_of(&root, "secretary", "miu").unwrap();
            placement::write(&lineage, &json!({ "role": "head:secretary-miu", "gen": 1, "placement": { "host": "terminal", "key": "k1" }, "runDir": "/r/old" })).unwrap();
            Fake {
                root,
                clock: Cell::new(1_000),
                holders: RefCell::new(vec![Ok(Some(holder("s1", 1)))]),
                lock_busy: false,
                holds: false,
                verdict: "unknown",
                ended: RefCell::new(Vec::new()),
                stopped: false,
                logged_out: false,
                reads: RefCell::new(Vec::new()),
                task: Ok(None),
                place: Ok(true),
                restore: Ok(()),
                restored: Cell::new(false),
                lease: None,
                quarantined: RefCell::new(Vec::new()),
                orphan: None,
                spawned: RefCell::new(Vec::new()),
            }
        }
        fn lineage(&self) -> PathBuf {
            lineage_of(&self.root, "secretary", "miu").unwrap()
        }
        fn incidents(&self) -> Vec<Value> {
            std::fs::read_to_string(self.lineage().join("incidents.jsonl"))
                .unwrap_or_default()
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        }
        fn events(&self) -> Vec<String> {
            self.incidents()
                .iter()
                .map(|i| i["event"].as_str().unwrap().to_owned())
                .collect()
        }
        fn handoff(&self) -> String {
            let latest = read_json(&self.lineage().join("latest.json")).unwrap();
            std::fs::read_to_string(self.lineage().join(latest["file"].as_str().unwrap())).unwrap()
        }
        fn run(&self, reason: &str, facts: Value) -> Value {
            rotate(
                &self.root,
                &json!({ "persona": "secretary", "name": "miu", "reason": reason, "stopFacts": facts }),
                self,
            )
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    impl RotatePorts for Fake {
        fn now_ms(&self) -> i64 {
            self.clock.get()
        }
        fn sleep(&self, how_long: Duration) {
            self.clock
                .set(self.clock.get() + how_long.as_millis() as i64);
        }
        fn poll(&self) -> Duration {
            Duration::from_millis(1000)
        }
        fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
            let mut answers = self.holders.borrow_mut();
            if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            }
        }
        fn lock(&self, _: &str, _: &str) -> Option<Box<dyn std::any::Any>> {
            (!self.lock_busy).then(|| Box::new(()) as Box<dyn std::any::Any>)
        }
        fn holds(&self, _: &str, _: &str) -> bool {
            self.holds
        }
        fn judge(&self, _: &Value) -> &'static str {
            self.verdict
        }
        fn self_record(&self) -> Value {
            json!({ "pid": 7, "startTime": "1" })
        }
        fn end(&self, run_dir: &str) -> bool {
            self.ended.borrow_mut().push(run_dir.to_owned());
            true
        }
        fn closed(&self, _: &str) -> bool {
            true
        }
        fn stopped(&self, _: &str) -> bool {
            self.stopped
        }
        fn logged_out(&self, _: &str) -> bool {
            self.logged_out
        }
        fn last_message(&self, _: &str, _: Option<&str>) -> LastRead {
            let mut reads = self.reads.borrow_mut();
            if reads.len() > 1 {
                reads.remove(0)
            } else {
                reads.first().cloned().unwrap_or(LastRead::NoFolder)
            }
        }
        fn final_turn_wait_ms(&self) -> i64 {
            FINAL_TURN_WAIT_MS
        }
        fn task_path(&self, _: &str, _: &str) -> Result<Option<String>, HeadRefusal> {
            self.task.clone()
        }
        fn config(&self, _: &str) -> Result<RotateConfig, HeadRefusal> {
            Ok(RotateConfig {
                answer_wait_ms: Some(5_000),
                keep: 10,
                reload: vec!["reload.md".into(), "gone.md".into()],
            })
        }
        fn exists(&self, rel: &str) -> bool {
            rel != "gone.md"
        }
        fn next_gen(&self, _: &str, _: &str) -> u64 {
            2
        }
        fn place(
            &self,
            persona: &str,
            name: &str,
            beside: Option<&str>,
            gen: u64,
        ) -> Result<Value, HeadRefusal> {
            assert_eq!(
                beside,
                Some("slot-s1"),
                "the successor opens beside the holder's slot"
            );
            let answers = self.place.clone()?;
            let key = head_key(persona, name, gen);
            if answers {
                let pending = read_json(&self.lineage().join(ROTATION_FILE)).unwrap();
                let answer = Answer {
                    persona: persona.into(),
                    name: name.into(),
                    key: key.clone(),
                    session_id: "s2".into(),
                    rotation_id: pending["id"].as_str().unwrap().into(),
                    message: "ready".into(),
                };
                mark_answered(&self.root, &answer, self).unwrap();
                self.holders.replace(vec![Ok(Some(holder("s2", gen)))]);
            }
            Ok(
                json!({ "key": "k2", "placement": { "host": "terminal", "key": "k2" }, "runDir": "/r/new", "persona": persona }),
            )
        }
        fn restore_role(&self, _: &str, _: &str, _: &str) -> Result<(), String> {
            self.restored.set(true);
            self.restore.clone()
        }
        fn lease(&self, _: &str, _: &str, _: Option<u64>) -> Option<(String, String)> {
            self.lease.clone()
        }
        fn quarantine(&self, provider: &str, account: &str, until: &str) -> Result<(), String> {
            self.quarantined
                .borrow_mut()
                .push(format!("{provider}/{account}@{until}"));
            Ok(())
        }
        fn orphan_successor(&self, _: &str, _: &str) -> Option<Value> {
            self.orphan.clone()
        }
        fn activation_id(&self) -> Option<String> {
            Some("act-1".into())
        }
        fn spawn_executor(&self, request_file: &Path, _: &Path) -> Result<u32, String> {
            self.spawned.borrow_mut().push(request_file.to_path_buf());
            Ok(42)
        }
        fn random_hex(&self, bytes: usize) -> String {
            "0123456789abcdef0123".chars().take(bytes * 2).collect()
        }
    }

    #[test]
    fn the_old_head_is_ended_only_after_the_successor_answered_and_identity_names_it_the_holder() {
        let fake = Fake::new("complete");
        let out = fake.run(
            "soft",
            json!({ "sessionId": "sess-1", "delta": "did things" }),
        );
        assert_eq!(
            out,
            json!({ "rotated": true, "key": "k2", "gen": 2, "oldEnded": true })
        );
        assert_eq!(*fake.ended.borrow(), vec!["/r/old".to_owned()]);
        let record = placement::read(&fake.lineage()).unwrap().unwrap();
        assert_eq!(
            (
                record["gen"].clone(),
                record["runDir"].clone(),
                record["activationId"].clone()
            ),
            (json!(2), json!("/r/new"), json!("act-1"))
        );
        assert!(
            !fake.lineage().join(ROTATION_FILE).exists(),
            "the pending record is cleared"
        );
        let handoff = fake.handoff();
        assert!(
            handoff.contains("Rotation id: 0123456789abcdef")
                && handoff.contains("- rotation: soft")
                && handoff.contains("did things")
        );
        assert!(
            handoff.contains("- reload.md") && !handoff.contains("gone.md"),
            "the persona's existing reload files: {handoff}"
        );
    }

    #[test]
    fn a_successor_that_never_answers_or_is_not_yet_the_holder_is_ended_and_the_old_head_stays() {
        for answers in [false, true] {
            let fake = Fake::new(if answers { "not-holder" } else { "silent" });
            let mut f = fake;
            f.place = Ok(answers);
            if answers {
                // The answer is on disk, but Identity keeps naming the old session.
                let out = rotate(
                    &f.root,
                    &json!({ "persona": "secretary", "name": "miu", "reason": "soft" }),
                    &NeverHolder(&f),
                );
                assert_eq!(out["reason"], "no-answer");
            } else {
                assert_eq!(f.run("soft", json!({}))["reason"], "no-answer");
            }
            assert_eq!(
                *f.ended.borrow(),
                vec!["/r/new".to_owned()],
                "only the successor is ended"
            );
            assert!(f.events().contains(&"rotation-failed".to_owned()));
            assert!(!f.lineage().join(ROTATION_FILE).exists());
        }
    }

    /// The fake whose Identity never moves to the successor.
    struct NeverHolder<'a>(&'a Fake);
    impl RotatePorts for NeverHolder<'_> {
        fn now_ms(&self) -> i64 {
            self.0.now_ms()
        }
        fn sleep(&self, d: Duration) {
            self.0.sleep(d)
        }
        fn poll(&self) -> Duration {
            self.0.poll()
        }
        fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
            Ok(Some(holder("s1", 1)))
        }
        fn lock(&self, p: &str, n: &str) -> Option<Box<dyn std::any::Any>> {
            self.0.lock(p, n)
        }
        fn holds(&self, p: &str, n: &str) -> bool {
            self.0.holds(p, n)
        }
        fn judge(&self, r: &Value) -> &'static str {
            self.0.judge(r)
        }
        fn self_record(&self) -> Value {
            self.0.self_record()
        }
        fn end(&self, r: &str) -> bool {
            self.0.end(r)
        }
        fn closed(&self, r: &str) -> bool {
            self.0.closed(r)
        }
        fn stopped(&self, r: &str) -> bool {
            self.0.stopped(r)
        }
        fn logged_out(&self, r: &str) -> bool {
            self.0.logged_out(r)
        }
        fn last_message(&self, r: &str, k: Option<&str>) -> LastRead {
            self.0.last_message(r, k)
        }
        fn final_turn_wait_ms(&self) -> i64 {
            0
        }
        fn task_path(&self, p: &str, n: &str) -> Result<Option<String>, HeadRefusal> {
            self.0.task_path(p, n)
        }
        fn config(&self, p: &str) -> Result<RotateConfig, HeadRefusal> {
            self.0.config(p)
        }
        fn exists(&self, r: &str) -> bool {
            self.0.exists(r)
        }
        fn next_gen(&self, p: &str, n: &str) -> u64 {
            self.0.next_gen(p, n)
        }
        fn place(&self, p: &str, n: &str, b: Option<&str>, g: u64) -> Result<Value, HeadRefusal> {
            self.0.place(p, n, b, g)
        }
        fn restore_role(&self, r: &str, p: &str, n: &str) -> Result<(), String> {
            self.0.restore_role(r, p, n)
        }
        fn lease(&self, p: &str, n: &str, g: Option<u64>) -> Option<(String, String)> {
            self.0.lease(p, n, g)
        }
        fn quarantine(&self, p: &str, a: &str, u: &str) -> Result<(), String> {
            self.0.quarantine(p, a, u)
        }
        fn orphan_successor(&self, k: &str, p: &str) -> Option<Value> {
            self.0.orphan_successor(k, p)
        }
        fn activation_id(&self) -> Option<String> {
            self.0.activation_id()
        }
        fn spawn_executor(&self, f: &Path, l: &Path) -> Result<u32, String> {
            self.0.spawn_executor(f, l)
        }
        fn random_hex(&self, b: usize) -> String {
            self.0.random_hex(b)
        }
    }

    #[test]
    fn a_refused_start_ends_nothing_and_names_the_refusal_unless_the_old_run_stopped_meanwhile() {
        let mut fake = Fake::new("refused");
        fake.place = Err(HeadRefusal::new("bind-refused", "no seat"));
        assert_eq!(fake.run("soft", json!({}))["reason"], "bind-refused");
        assert!(fake.ended.borrow().is_empty());
        let mut fake = Fake::new("stopped");
        fake.stopped = true;
        assert_eq!(fake.run("soft", json!({}))["reason"], "old-not-live");
    }

    #[test]
    fn a_second_rotation_while_one_holds_the_lock_or_a_live_executor_is_pending_is_a_no_op() {
        let mut fake = Fake::new("busy");
        fake.lock_busy = true;
        assert_eq!(
            fake.run("soft", json!({})),
            json!({ "rotated": false, "reason": "rotation-in-progress" })
        );
        let mut fake = Fake::new("alive");
        fake.verdict = "alive";
        write_json(
            &fake.lineage(),
            ROTATION_FILE,
            &json!({ "executor": { "pid": 3, "startTime": "9" } }),
        )
        .unwrap();
        assert_eq!(
            fake.run("soft", json!({}))["reason"],
            "rotation-in-progress"
        );
        // A legacy or malformed executor record never wedges the next rotation.
        let mut fake = Fake::new("legacy");
        fake.verdict = "alive";
        write_json(
            &fake.lineage(),
            ROTATION_FILE,
            &json!({ "executor": { "pid": "x" } }),
        )
        .unwrap();
        assert_eq!(fake.run("soft", json!({}))["rotated"], true);
    }

    #[test]
    fn a_logged_out_head_is_ended_first_and_its_handoff_says_why_no_last_message_was_read() {
        let mut fake = Fake::new("logged-out");
        fake.logged_out = true;
        assert_eq!(fake.run("manual", json!({}))["rotated"], true);
        assert_eq!(fake.ended.borrow()[0], "/r/old");
        assert!(fake.events().contains(&"old-logged-out".to_owned()));
        assert!(fake
            .handoff()
            .contains("(not found: the old session's login had expired)"));
    }

    #[test]
    fn a_manual_rotation_waits_for_the_old_turn_and_keeps_the_end_of_a_long_last_message() {
        let fake = Fake::new("manual");
        let long = format!("{}TAIL", "x".repeat(MAX_TEXT + 100));
        fake.reads.replace(vec![
            LastRead::NotYet("not a readable directory".into()),
            LastRead::Found {
                text: Some("early".into()),
                turn_ended: false,
            },
            LastRead::Found {
                text: Some(long),
                turn_ended: true,
            },
        ]);
        assert_eq!(fake.run("manual", json!({}))["rotated"], true);
        let handoff = fake.handoff();
        assert!(
            handoff.contains("- rotation: manual")
                && handoff.contains("…(earlier text cut)")
                && handoff.contains("TAIL")
        );
        assert!(!handoff.contains("early"));
        let fake = Fake::new("manual-gone");
        fake.reads.replace(vec![LastRead::Failed(
            "no session transcript under /x".into(),
        )]);
        assert_eq!(fake.run("manual", json!({}))["rotated"], true);
        assert!(fake
            .handoff()
            .contains("(not found: no session transcript under /x)"));
    }

    #[test]
    fn a_role_that_moved_after_the_deadline_completes_and_an_unknown_holder_keeps_the_successor() {
        let mut fake = Fake::new("late");
        fake.place = Ok(true);
        // Identity names the old session through the whole wait, then the successor once the deadline passed.
        let mut answers: Vec<Result<Option<Value>, HeadRefusal>> = vec![Ok(Some(holder("s1", 1)))];
        answers.extend(std::iter::repeat_n(Ok(Some(holder("s1", 1))), 6));
        answers.push(Ok(Some(holder("s2", 2))));
        let out = rotate(
            &fake.root,
            &json!({ "persona": "secretary", "name": "miu", "reason": "soft" }),
            &Scripted(&fake, RefCell::new(answers)),
        );
        assert_eq!(out["rotated"], true, "{out}");
        assert!(fake.events().contains(&"rotation-completed".to_owned()));
        let answers = vec![
            Ok(Some(holder("s1", 1))),
            Err(HeadRefusal::new("identity-unavailable", "x")),
        ];
        let mut silent = Fake::new("unknown");
        silent.place = Ok(false);
        let out = rotate(
            &silent.root,
            &json!({ "persona": "secretary", "name": "miu", "reason": "soft" }),
            &Scripted(&silent, RefCell::new(answers)),
        );
        assert_eq!(
            (out["reason"].clone(), out["successor"].clone()),
            (json!("no-answer"), json!("kept")),
            "{out}"
        );
        assert!(
            silent.ended.borrow().is_empty(),
            "nothing is ended on doubt"
        );
    }

    /// The fake with Identity's answers scripted for the whole rotation.
    struct Scripted<'a>(&'a Fake, RefCell<Vec<Result<Option<Value>, HeadRefusal>>>);
    impl RotatePorts for Scripted<'_> {
        fn now_ms(&self) -> i64 {
            self.0.now_ms()
        }
        fn sleep(&self, d: Duration) {
            self.0.sleep(d)
        }
        fn poll(&self) -> Duration {
            self.0.poll()
        }
        fn holder(&self, _: &str) -> Result<Option<Value>, HeadRefusal> {
            let mut answers = self.1.borrow_mut();
            if answers.len() > 1 {
                answers.remove(0)
            } else {
                answers[0].clone()
            }
        }
        fn lock(&self, p: &str, n: &str) -> Option<Box<dyn std::any::Any>> {
            self.0.lock(p, n)
        }
        fn holds(&self, p: &str, n: &str) -> bool {
            self.0.holds(p, n)
        }
        fn judge(&self, r: &Value) -> &'static str {
            self.0.judge(r)
        }
        fn self_record(&self) -> Value {
            self.0.self_record()
        }
        fn end(&self, r: &str) -> bool {
            self.0.end(r)
        }
        fn closed(&self, r: &str) -> bool {
            self.0.closed(r)
        }
        fn stopped(&self, r: &str) -> bool {
            self.0.stopped(r)
        }
        fn logged_out(&self, r: &str) -> bool {
            self.0.logged_out(r)
        }
        fn last_message(&self, r: &str, k: Option<&str>) -> LastRead {
            self.0.last_message(r, k)
        }
        fn final_turn_wait_ms(&self) -> i64 {
            0
        }
        fn task_path(&self, p: &str, n: &str) -> Result<Option<String>, HeadRefusal> {
            self.0.task_path(p, n)
        }
        fn config(&self, p: &str) -> Result<RotateConfig, HeadRefusal> {
            self.0.config(p)
        }
        fn exists(&self, r: &str) -> bool {
            self.0.exists(r)
        }
        fn next_gen(&self, p: &str, n: &str) -> u64 {
            self.0.next_gen(p, n)
        }
        fn place(&self, p: &str, n: &str, b: Option<&str>, g: u64) -> Result<Value, HeadRefusal> {
            // The answer lands on disk; who holds the role stays the script's.
            let saved = self.0.holders.borrow().clone();
            let placed = self.0.place(p, n, b, g);
            self.0.holders.replace(saved);
            placed
        }
        fn restore_role(&self, r: &str, p: &str, n: &str) -> Result<(), String> {
            self.0.restore_role(r, p, n)
        }
        fn lease(&self, p: &str, n: &str, g: Option<u64>) -> Option<(String, String)> {
            self.0.lease(p, n, g)
        }
        fn quarantine(&self, p: &str, a: &str, u: &str) -> Result<(), String> {
            self.0.quarantine(p, a, u)
        }
        fn orphan_successor(&self, k: &str, p: &str) -> Option<Value> {
            self.0.orphan_successor(k, p)
        }
        fn activation_id(&self) -> Option<String> {
            self.0.activation_id()
        }
        fn spawn_executor(&self, f: &Path, l: &Path) -> Result<u32, String> {
            self.0.spawn_executor(f, l)
        }
        fn random_hex(&self, b: usize) -> String {
            self.0.random_hex(b)
        }
    }

    #[test]
    fn a_late_take_on_the_ended_successor_gives_the_role_back_and_says_so_when_the_old_head_is_gone_too(
    ) {
        for restore in [Ok(()), Err("request-socket-unavailable".to_owned())] {
            let mut fake = Fake::new(if restore.is_ok() {
                "restore"
            } else {
                "no-head"
            });
            fake.place = Ok(false);
            fake.restore = restore.clone();
            // The old head holds the role until the successor is ended; then nobody does.
            let mut answers = vec![Ok(Some(holder("s1", 1))); 2];
            answers.push(Ok(None));
            let out = rotate(
                &fake.root,
                &json!({ "persona": "secretary", "name": "miu", "reason": "soft" }),
                &Scripted(&fake, RefCell::new(answers)),
            );
            assert_eq!(out["reason"], "no-answer");
            assert!(fake.restored.get());
            let want = if restore.is_ok() {
                "role-restored"
            } else {
                "no-live-head"
            };
            assert!(
                fake.events().contains(&want.to_owned()),
                "{:?}",
                fake.events()
            );
        }
    }

    #[test]
    fn a_dead_executors_rotation_is_completed_from_identity_or_abandoned_before_the_next_one() {
        let pending = |successor: Value| {
            json!({ "id": "0123456789abcdef", "successorKey": "head-secretary-miu-2", "gen": 2,
            "executor": { "pid": 3, "startTime": "9" }, "old": { "runDir": "/r/old" }, "successor": successor, "startedAt": "t" })
        };
        let succ = json!({ "key": "k2", "placement": { "host": "terminal", "key": "k2" }, "runDir": "/r/new", "persona": "secretary" });
        // Identity names the successor's generation: completed, the old head ended.
        let mut fake = Fake::new("orphan-done");
        fake.verdict = "dead";
        fake.holders.replace(vec![Ok(Some(holder("s2", 2)))]);
        write_json(&fake.lineage(), ROTATION_FILE, &pending(succ.clone())).unwrap();
        assert_eq!(
            resolve_orphan(&fake.root, "secretary", "miu", &fake).unwrap(),
            Some(true)
        );
        assert_eq!(*fake.ended.borrow(), vec!["/r/old".to_owned()]);
        assert_eq!(
            placement::read(&fake.lineage()).unwrap().unwrap()["runDir"],
            "/r/new"
        );
        assert_eq!(fake.incidents().last().unwrap()["outcome"], "completed");
        // Identity still names the old head: abandoned, the successor ended, a late answer refused.
        let mut fake = Fake::new("orphan-old");
        fake.verdict = "dead";
        write_json(&fake.lineage(), ROTATION_FILE, &pending(succ)).unwrap();
        assert_eq!(
            resolve_orphan(&fake.root, "secretary", "miu", &fake).unwrap(),
            Some(true)
        );
        assert_eq!(*fake.ended.borrow(), vec!["/r/new".to_owned()]);
        let late = Answer {
            persona: "secretary".into(),
            name: "miu".into(),
            key: "head-secretary-miu-2".into(),
            session_id: "s2".into(),
            rotation_id: "0123456789abcdef".into(),
            message: "hi".into(),
        };
        assert_eq!(
            mark_answered(&fake.root, &late, &fake).unwrap_err().code,
            "no-rotation-pending"
        );
        // The executor died before it saved the successor: the newest supervised run is found.
        let mut fake = Fake::new("orphan-run");
        fake.verdict = "dead";
        fake.holders.replace(vec![Ok(Some(holder("s2", 2)))]);
        fake.orphan = Some(
            json!({ "key": "k3", "placement": { "host": "terminal", "key": "k3" }, "runDir": "/r/run3", "persona": "secretary" }),
        );
        write_json(&fake.lineage(), ROTATION_FILE, &pending(Value::Null)).unwrap();
        assert_eq!(
            resolve_orphan(&fake.root, "secretary", "miu", &fake).unwrap(),
            Some(true)
        );
        assert_eq!(
            placement::read(&fake.lineage()).unwrap().unwrap()["runDir"],
            "/r/run3"
        );
        // A busy lock is the normal rotation-in-progress.
        let mut fake = Fake::new("orphan-busy");
        fake.verdict = "dead";
        fake.lock_busy = true;
        write_json(&fake.lineage(), ROTATION_FILE, &pending(Value::Null)).unwrap();
        assert_eq!(
            fake.run("soft", json!({}))["reason"],
            "rotation-in-progress"
        );
    }

    #[test]
    fn a_quota_rotation_quarantines_the_old_account_and_a_missing_lease_or_reset_is_logged() {
        let mut fake = Fake::new("quota");
        fake.lease = Some(("anthropic".into(), "acct-1".into()));
        fake.run(
            "hard",
            json!({ "quota": { "weeklyUsed": 0.99, "resetsAt": "2026-12-20T00:00:00Z" } }),
        );
        assert_eq!(
            *fake.quarantined.borrow(),
            vec!["anthropic/acct-1@2026-12-20T00:00:00Z".to_owned()]
        );
        let fake = Fake::new("quota-missing");
        assert_eq!(
            fake.run(
                "hard",
                json!({ "quota": { "weeklyUsed": 0.99, "resetsAt": null } })
            )["rotated"],
            true
        );
        let log = std::fs::read_to_string(fake.lineage().join("rotation.log")).unwrap();
        assert!(
            log.contains("missing lease record") && log.contains("missing reset time"),
            "{log}"
        );
    }

    #[test]
    fn the_heads_task_file_leads_its_portfolio_once_and_a_task_that_fails_is_an_incident() {
        let mut fake = Fake::new("task");
        fake.task = Ok(Some("plans/p/plan.md".into()));
        fake.run("soft", json!({ "portfolio": ["plans/p/plan.md", "b.md"] }));
        let handoff = fake.handoff();
        assert_eq!(handoff.matches("plans/p/plan.md").count(), 1);
        assert!(handoff.find("plans/p/plan.md").unwrap() < handoff.find("b.md").unwrap());
        let mut fake = Fake::new("task-failed");
        fake.task = Err(HeadRefusal::new("plan-ambiguous", "two"));
        assert_eq!(fake.run("soft", json!({}))["rotated"], true);
        assert!(fake.events().contains(&"task-failed".to_owned()));
    }

    #[test]
    fn a_request_is_written_beside_the_lineage_handed_to_one_executor_and_every_measured_stop_is_traced(
    ) {
        let fake = Fake::new("request");
        let measure =
            json!({ "fraction": 0.6, "source": "sidecar", "stale": false, "decision": "soft" });
        let out = request_rotation(
            &fake.root,
            &json!({ "persona": "secretary", "name": "miu", "reason": "soft", "measure": measure }),
            &fake,
        )
        .unwrap();
        assert_eq!(out, json!({ "started": true, "pid": 42 }));
        let file = fake.spawned.borrow()[0].clone();
        let written = read_json(&file).unwrap();
        assert_eq!(
            (written["reason"].clone(), written["projectRoot"].clone()),
            (json!("soft"), json!(fake.root.display().to_string()))
        );
        let trace = std::fs::read_to_string(fake.lineage().join(rq::STOP_TRACE_FILE)).unwrap();
        assert!(trace.contains("\"outcome\":\"started\"") && trace.contains("\"fraction\":0.6"));
        let bad = json!({ "persona": "secretary", "name": "miu", "reason": "soft", "measure": { "fraction": "x" } });
        assert_eq!(
            request_rotation(&fake.root, &bad, &fake).unwrap_err().code,
            "bad-measure"
        );
        assert!(
            fake.events().contains(&"stop-failed".to_owned()),
            "a refused Stop leaves an incident"
        );
    }

    #[test]
    fn the_detached_entry_removes_its_request_file_and_answers_one_line_for_a_bad_one() {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("head-rotate-entry-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("request-x.json");
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(
            executor_main(&["--request".into(), file.display().to_string()]),
            1
        );
        assert!(!file.exists());
        assert_eq!(executor_main(&["--nope".into(), "x".into()]), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
