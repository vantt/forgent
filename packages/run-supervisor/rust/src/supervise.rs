//! Route `fgos internal supervise`: owns the attempt after the controller
//! handed it over. It starts the gate inside the attempt's process domain,
//! binds the attempt, sends `GO`, watches the deadlines and the cancel request,
//! publishes the receipt when the gate is gone and runs the post-receipt steps.
//! Contract: `packages/run-supervisor/contracts/internal-route.run-supervisor.v1.json`.
//!
//! The supervisor never holds a pipe of the agent: the gate owns its IO, so a
//! supervisor that dies mid-run changes nothing for the agent.
//!
//! One flow for every OS. What differs lives in `supervise/unix.rs` (the lock
//! descriptions arrive inherited, the GO channel is a socketpair) and
//! `supervise/windows.rs` (a `LockFileEx` lock is never inherited, so the
//! supervisor takes it itself; the GO channel is a named pipe and the gate
//! stops by polling `stop-requested.json`).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fgos_agent_protocol::direct::{adapter_for, Direct};
use fgos_agent_protocol::{ExitInfo, Outcome};
use fgos_process::containment::{ContainmentDomain, ContainmentDriver, GuaranteeLevel, Spawned};
use fgos_process::{facts, DomainState, KillOutcome};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::envelope;
use crate::gate::boottime_ns;
use crate::go_channel::{read_frame, write_frame};
use crate::publish::publish_once;
use crate::route::{
    emit, refuse, report, Flags, WritePublisher, EXIT_ATTEMPT_BOUND, EXIT_ENVELOPE_INVALID,
    EXIT_INTERNAL, EXIT_VERSION_MISMATCH,
};
use fgos_identity::text::iso_utc_now;

#[cfg(unix)]
mod terminal;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
use unix as os;
#[cfg(windows)]
use windows as os;

/// Parsed argv of `fgos internal supervise`.
#[derive(Debug, PartialEq, Eq)]
pub struct SuperviseArgs {
    pub envelope: PathBuf,
}

pub fn read_supervise_args(args: &[String]) -> Result<SuperviseArgs, crate::route::ArgsError> {
    let flags = Flags::parse(args, &["envelope"], 0)?;
    Ok(SuperviseArgs {
        envelope: PathBuf::from(flags.require("envelope")?),
    })
}

/// The receipt outcome for what the gate left behind (`receipt.v1.json`).
/// `None`: no `gate-exit.json`, which means the gate died or never ran the
/// agent (exit 64, 65 or 70 publish nothing): the lock being free proves the
/// domain is empty, so the physical result is `gate-lost`.
pub fn outcome_for(gate_exit: Option<&Value>, outbox_present: bool) -> &'static str {
    if gate_exit
        .is_some_and(|g| g["stoppedBy"] == "orphan" && g["cause"] == "abandoned-before-brief")
    {
        return "abandoned-before-brief";
    }
    match gate_exit.and_then(|g| g["stoppedBy"].as_str()) {
        Some("agent") => "exited",
        Some("soft-deadline" | "idle" | "hard-ceiling") => "timeout",
        Some("output-limit") => "output-limit",
        Some("cancel") => "cancelled",
        Some("orphan") if outbox_present => "exited",
        _ => "gate-lost",
    }
}

/// A file the agent can write, opened without following a link or waiting on a FIFO: regular files only.
/// Anything else (missing, a link, a FIFO, a directory) is `None`, as good as absent.
fn open_agent_file(path: &Path) -> Option<File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    let opened = fgos_durable_file::open_no_reparse(&mut options, path);
    #[cfg(not(windows))]
    let opened = options.open(path);
    let file = opened.ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}

/// `"sha256:<hex>"` of a capture file's bytes, `None` when it is absent or not a regular file.
fn capture_digest(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut file = open_agent_file(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            return Some(format!("sha256:{:x}", hasher.finalize()));
        }
        hasher.update(&buf[..n]);
    }
}

/// The file name of the newest outbox result, by the agent protocol's one rule.
fn newest_outbox_result(outbox: &Path) -> Option<String> {
    let names: Vec<String> = std::fs::read_dir(outbox)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(String::from))
        .collect();
    let newest =
        fgos_agent_protocol::direct::newest_result(outbox, names.iter().map(String::as_str))?;
    newest.file_name()?.to_str().map(String::from)
}

/// How many trailing bytes of a capture file the direct classifier reads: its last [`fgos_agent_protocol::direct::TAIL_LINES`] lines.
const CAPTURE_TAIL_BYTES: u64 = 16 * 1024;

/// The last bytes of a capture file the agent can write: opened without following a link or waiting on a
/// FIFO, regular files only, never more than [`CAPTURE_TAIL_BYTES`]. Anything else reads as empty.
fn capture_tail(path: &Path) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Some(mut file) = open_agent_file(path) else {
        return String::new();
    };
    let Ok(meta) = file.metadata() else {
        return String::new();
    };
    if file
        .seek(SeekFrom::Start(
            meta.len().saturating_sub(CAPTURE_TAIL_BYTES),
        ))
        .is_err()
    {
        return String::new();
    }
    let mut bytes = Vec::new();
    match file.take(CAPTURE_TAIL_BYTES).read_to_end(&mut bytes) {
        Ok(_) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => String::new(),
    }
}

/// The provider stop a direct agent's last words name, as the receipt's `reason`: a login or quota wording on
/// stderr, or a provider's error event among its trailing JSON events on stdout. Read whenever the run
/// `exited` with no result in the outbox, exit 0 included; a result in the outbox always wins. An agent that
/// exited 0 chose its own end, so there only its own error event on stdout is read: a log line naming a key or
/// a quota is not a stop. The provider's own signal comes from the same tail that gave the reason.
fn direct_reason(
    envelope: &Value,
    gate_exit: Option<&Value>,
    outbox_result: Option<&str>,
    outcome: &str,
) -> Option<(String, Option<Value>)> {
    if outcome != "exited" || outbox_result.is_some() {
        return None;
    }
    let code = gate_exit
        .and_then(|exit| exit["exitCode"].as_i64())
        .and_then(|c| i32::try_from(c).ok());
    let capture = &envelope["launch"]["capture"];
    // A FIFO or absent stdout capture reads as empty: only a file holds the CLI's last JSON event.
    let stdout = capture["stdout"]
        .as_str()
        .map_or_else(String::new, |path| capture_tail(Path::new(path)));
    let adapter = adapter_for(
        envelope["agentProtocol"]["cli"]
            .as_str()
            .unwrap_or_default(),
    );
    let (blocked, signal) = if code == Some(0) {
        let blocked = adapter.stdout_stop(&stdout);
        (blocked, adapter.provider_signal("", &stdout))
    } else {
        let stderr = capture_tail(Path::new(capture["stderr"].as_str()?));
        let blocked = match adapter.classify(ExitInfo { code }, &stderr, &stdout, None) {
            Outcome::Blocked(reason) => Some(reason),
            _ => None,
        };
        (blocked, adapter.provider_signal(&stderr, &stdout))
    };
    let blocked = blocked?;
    let signal = signal.map(|signal| signal.to_json());
    let reason = Outcome::Blocked(blocked).receipt_reason()?;
    Some((reason, signal))
}

/// The most a `gate-exit.json` may hold; a larger file reads as absent.
const MAX_GATE_EXIT_BYTES: u64 = 64 * 1024;

/// The `gate-exit.json` of this attempt, when one was published.
fn read_gate_exit(run_dir: &Path, attempt_id: &str) -> Option<Value> {
    use std::io::Read;
    let mut bytes = Vec::new();
    open_agent_file(&run_dir.join("gate-exit.json"))?
        .take(MAX_GATE_EXIT_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_GATE_EXIT_BYTES {
        return None;
    }
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    (value["attemptId"] == attempt_id).then_some(value)
}

/// What the supervisor itself saw end a `terminal` attempt, beyond what the gate published.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct TerminalEnd {
    /// The pane or its multiplexer was lost while the gate had published nothing.
    pub carrier_lost: bool,
    /// `terminal:<outcome>` when an adapter outcome ended the run early.
    pub reason: Option<String>,
    /// What the provider said on the screen that gave `reason`; set only together with it.
    pub provider_signal: Option<Value>,
}

/// Publish `receipt.json` once and return the outcome of whichever receipt is there, for either author. `not_started`: the attempt was never
/// bound, so the receipt names `abandoned-not-started` whatever else is on disk.
pub(crate) fn publish_receipt_as(
    envelope: &Value,
    run_dir: &Path,
    synthesized_by: &str,
    not_started: bool,
) -> std::io::Result<String> {
    publish_receipt_with(
        envelope,
        run_dir,
        synthesized_by,
        not_started,
        &TerminalEnd::default(),
    )
}

/// [`publish_receipt_as`] with what a `terminal` supervisor saw end the attempt.
pub(crate) fn publish_receipt_with(
    envelope: &Value,
    run_dir: &Path,
    synthesized_by: &str,
    not_started: bool,
    end: &TerminalEnd,
) -> std::io::Result<String> {
    let attempt_id = envelope["attemptId"].as_str().unwrap_or_default();
    let gate_exit = read_gate_exit(run_dir, attempt_id);
    let launch = &envelope["launch"];
    let outbox_result = launch["outboxDir"]
        .as_str()
        .and_then(|dir| newest_outbox_result(Path::new(dir)));
    let present = outbox_result.is_some();
    let digest_of = |key: &str| {
        launch["capture"][key]
            .as_str()
            .and_then(|p| capture_digest(Path::new(p)))
            .map_or(Value::Null, Value::from)
    };
    let outcome = if not_started {
        "abandoned-not-started"
    } else if end.carrier_lost && gate_exit.is_none() {
        "carrier-lost"
    } else {
        outcome_for(gate_exit.as_ref(), present)
    };
    let mut receipt = json!({
        "v": 1,
        "attemptId": attempt_id,
        "outcome": outcome,
        "captureDigests": {"stdout": digest_of("stdout"), "stderr": digest_of("stderr")},
        "outboxPresent": present,
        "outboxResult": outbox_result,
        "synthesizedBy": synthesized_by,
        "publishedAt": iso_utc_now(),
    });
    if let Some(exit) = gate_exit {
        receipt["gateExit"] = exit;
    }
    if not_started {
        if let Some(code) = read_start_refusal(run_dir, attempt_id) {
            receipt["reason"] = json!(format!("start-refused:{code}"));
        }
    } else {
        let direct = || {
            if crate::envelope::host_of(envelope) == Some("direct") {
                direct_reason(
                    envelope,
                    receipt.get("gateExit"),
                    outbox_result.as_deref(),
                    outcome,
                )
            } else {
                None
            }
        };
        let ended = match end.reason.clone() {
            Some(reason) => Some((reason, end.provider_signal.clone())),
            None => direct(),
        };
        if let Some((reason, signal)) = ended {
            receipt["reason"] = json!(reason);
            if let Some(signal) = signal {
                receipt["providerSignal"] = signal;
            }
        }
    }
    publish_once(
        run_dir,
        "receipt.json",
        &serde_json::to_vec(&receipt).map_err(std::io::Error::other)?,
    )?;
    // A receipt that already existed is the one that counts.
    let published: Value = std::fs::read_to_string(run_dir.join("receipt.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(receipt);
    Ok(published["outcome"].as_str().unwrap_or(outcome).to_string())
}

/// A refusal before anything started: the exit code, the named code and the free text.
pub(crate) struct Refusal {
    pub exit: i32,
    pub code: &'static str,
    pub why: String,
}

impl Refusal {
    fn internal(why: impl Into<String>) -> Refusal {
        Refusal {
            exit: EXIT_INTERNAL,
            code: "internal",
            why: why.into(),
        }
    }
}

const TICK: Duration = Duration::from_millis(50);
/// How long the gate has to say HELLO after it started.
const HELLO_LIMIT: Duration = Duration::from_secs(15);
/// Slack beyond `gateKillGraceMs` before the supervisor ends the domain itself.
const GATE_STOP_SLACK: Duration = Duration::from_secs(5);

/// What the watch needs from the envelope.
struct Watch {
    attempt_id: String,
    digest: String,
    run_dir: PathBuf,
    soft_at: Option<(String, u64)>,
    idle: Option<Duration>,
    grace: Duration,
    captures: [PathBuf; 2],
    /// Where the agent writes `result-<N>.json`.
    #[cfg(unix)]
    outbox: PathBuf,
    /// The most the two capture files may hold together before the agent is stopped.
    max_output: Option<u64>,
    adapter: Direct,
    boot_id: Option<String>,
}

impl Watch {
    fn from(envelope: &Value, run_dir: &Path) -> Result<Watch, String> {
        let text = |v: &Value, what: &str| {
            v.as_str()
                .map(String::from)
                .ok_or_else(|| format!("envelope field {what} missing"))
        };
        let soft_at = match (
            envelope["deadlines"]["softAt"]["bootId"].as_str(),
            envelope["deadlines"]["softAt"]["boottimeNs"].as_u64(),
        ) {
            (Some(boot), Some(ns)) => Some((boot.to_string(), ns)),
            _ => None,
        };
        Ok(Watch {
            attempt_id: text(&envelope["attemptId"], "attemptId")?,
            digest: text(&envelope["digest"], "digest")?,
            run_dir: run_dir.to_path_buf(),
            soft_at,
            idle: envelope["deadlines"]["idleMs"]
                .as_u64()
                .map(Duration::from_millis),
            grace: Duration::from_millis(
                envelope["deadlines"]["gateKillGraceMs"]
                    .as_u64()
                    .ok_or("envelope field deadlines.gateKillGraceMs missing")?,
            ),
            captures: [
                text(
                    &envelope["launch"]["capture"]["stdout"],
                    "launch.capture.stdout",
                )?
                .into(),
                text(
                    &envelope["launch"]["capture"]["stderr"],
                    "launch.capture.stderr",
                )?
                .into(),
            ],
            #[cfg(unix)]
            outbox: text(&envelope["launch"]["outboxDir"], "launch.outboxDir")?.into(),
            max_output: envelope["launch"]["maxOutputBytes"].as_u64(),
            adapter: adapter_for(
                envelope["agentProtocol"]["cli"]
                    .as_str()
                    .unwrap_or_default(),
            ),
            boot_id: facts::boot_id(),
        })
    }

    /// Time left to the soft deadline; `None` when the attempt has none.
    fn soft_left(&self) -> Option<Duration> {
        let (boot_id, at) = self.soft_at.as_ref()?;
        // Another boot than the recorded one: the instant is meaningless, treat it as past.
        if self
            .boot_id
            .as_ref()
            .is_some_and(|current| current != boot_id)
        {
            return Some(Duration::ZERO);
        }
        Some(Duration::from_nanos(at.saturating_sub(boottime_ns())))
    }

    /// Take `unused` back from the soft deadline: the envelope counted a whole lane wait the seat did not spend.
    fn give_back(&mut self, unused: Duration) {
        // The gate reads the hard ceiling from the sealed envelope; it takes the same wait off it.
        crate::gate::record_unused_wait(&self.run_dir, &self.attempt_id, unused);
        if let Some((_, at)) = self.soft_at.as_mut() {
            *at = at.saturating_sub(unused.as_nanos() as u64);
        }
    }

    fn soft_deadline_passed(&self) -> bool {
        self.soft_left().is_some_and(|left| left.is_zero())
    }

    fn cancel_requested(&self) -> bool {
        fs::read_to_string(self.run_dir.join("cancel-requested.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .is_some_and(|v| v["attemptId"] == self.attempt_id.as_str())
    }
}

/// The attempt's real output: capture bytes less the lines an agent CLI streams as `*_delta` updates. Those
/// lines repeat content the finished message carries again (pi streams every thinking, text and tool-call
/// fragment as its own `message_update` line), so a long reasoning stream would fill the byte limit with no
/// work done. Every other line counts, a partial line included.
#[derive(Default)]
struct OutputMeter {
    files: [MeterFile; 2],
}

#[derive(Default)]
struct MeterFile {
    offset: u64,
    /// The line still being written (no newline yet); never more than `MAX_PENDING_LINE`.
    pending: Vec<u8>,
    /// Bytes of finished delta lines, newline included.
    streamed: u64,
}

/// A line longer than this is not a stream update: it counts as output and is not held in memory.
const MAX_PENDING_LINE: usize = 1024 * 1024;

fn is_stream_delta_line(line: &[u8]) -> bool {
    const HEAD: &[u8] = b"{\"type\":\"message_update\"";
    const KEY: &[u8] = b"\"assistantMessageEvent\":{\"type\":\"";
    if !line.starts_with(HEAD) {
        return false;
    }
    let Some(at) = line.windows(KEY.len()).position(|w| w == KEY) else {
        return false;
    };
    let rest = &line[at + KEY.len()..];
    rest.iter()
        .position(|b| *b == b'"')
        .is_some_and(|end| rest[..end].ends_with(b"_delta"))
}

impl MeterFile {
    /// Read what the file gained since the last look, to its end; the file's length.
    fn advance(&mut self, path: &Path) -> u64 {
        use std::io::{Read, Seek, SeekFrom};
        let Some(mut file) = open_agent_file(path) else {
            return 0;
        };
        let len = file.metadata().map_or(0, |m| m.len());
        if len < self.offset || file.seek(SeekFrom::Start(self.offset)).is_err() {
            return len;
        }
        let mut chunk = vec![0u8; 256 * 1024];
        loop {
            let Ok(n) = file.read(&mut chunk) else { break };
            if n == 0 {
                break;
            }
            self.offset += n as u64;
            for piece in chunk[..n].split_inclusive(|b| *b == b'\n') {
                self.pending.extend_from_slice(piece);
                if piece.ends_with(b"\n") {
                    if is_stream_delta_line(&self.pending) {
                        self.streamed += self.pending.len() as u64;
                    }
                    self.pending.clear();
                } else if self.pending.len() > MAX_PENDING_LINE {
                    self.pending.clear();
                }
            }
        }
        len
    }
}

impl OutputMeter {
    /// Real output bytes of both captures.
    fn measure(&mut self, captures: &[PathBuf; 2]) -> u64 {
        self.files
            .iter_mut()
            .zip(captures)
            .map(|(file, path)| {
                let len = file.advance(path);
                len.saturating_sub(file.streamed)
            })
            .sum()
    }

    /// The captures hold more real output than the attempt's output budget.
    fn over_limit(&mut self, watch: &Watch) -> bool {
        watch
            .max_output
            .is_some_and(|max| self.measure(&watch.captures) > max)
    }
}

/// New capture bytes since the last look, judged by the adapter.
struct CaptureTail {
    offsets: [u64; 2],
}

impl CaptureTail {
    fn active(&mut self, watch: &Watch) -> bool {
        use std::io::{Read, Seek, SeekFrom};
        let mut active = false;
        for (offset, path) in self.offsets.iter_mut().zip(&watch.captures) {
            let Some(mut file) = open_agent_file(path) else {
                continue;
            };
            if file.seek(SeekFrom::Start(*offset)).is_err() {
                continue;
            }
            let mut delta = Vec::new();
            if file.take(64 * 1024).read_to_end(&mut delta).is_ok() && !delta.is_empty() {
                *offset += delta.len() as u64;
                active |= watch
                    .adapter
                    .activity_from(&String::from_utf8_lossy(&delta))
                    .is_active();
            }
        }
        active
    }
}

/// Run the supervisor; the return value is the process exit code.
/// `publisher` is the port a head's `session write` is published through.
pub fn run(args: &[String], publisher: &WritePublisher) -> i32 {
    let args = match read_supervise_args(args) {
        Ok(args) => args,
        Err(err) => return refuse("supervise", err),
    };
    match supervise(&args, publisher) {
        Ok(code) => code,
        Err(refusal) => {
            if refusal.code != "attempt-already-bound" {
                record_start_refusal(&args.envelope, &refusal);
            }
            report("supervise", refusal.code, &refusal.why);
            refusal.exit
        }
    }
}

/// A supervisor that ends before it bound the attempt leaves its named reason
/// in `start-refused.json`, so adopt and doctor show a code, not a line of
/// `supervisor.log`. Best effort: the refusal itself is what the exit code reports.
fn record_start_refusal(envelope_path: &Path, refusal: &Refusal) {
    let Some(envelope) = std::fs::read_to_string(envelope_path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return;
    };
    let (Some(run_dir), Some(attempt_id)) =
        (envelope["runDir"].as_str(), envelope["attemptId"].as_str())
    else {
        return;
    };
    // The note goes beside the envelope it names, never to a directory only the (unverified) envelope points at.
    if envelope_path.parent().map(Path::to_path_buf) != Some(PathBuf::from(run_dir)) {
        return;
    }
    publish_start_refusal(Path::new(run_dir), attempt_id, refusal.code, &refusal.why);
}

/// `start-refused.json` for an attempt that was never bound; the one writer.
pub(crate) fn publish_start_refusal(run_dir: &Path, attempt_id: &str, code: &str, why: &str) {
    let note =
        json!({"v": 1, "attemptId": attempt_id, "code": code, "why": why, "at": iso_utc_now()});
    if let Ok(bytes) = serde_json::to_vec(&note) {
        let _ = publish_once(run_dir, "start-refused.json", &bytes);
    }
}

/// The code a supervisor named when it refused to start this attempt, if it did.
pub(crate) fn read_start_refusal(run_dir: &Path, attempt_id: &str) -> Option<String> {
    let note: Value =
        serde_json::from_str(&std::fs::read_to_string(run_dir.join("start-refused.json")).ok()?)
            .ok()?;
    (note["attemptId"] == attempt_id)
        .then(|| note["code"].as_str().unwrap_or("unknown").to_string())
}

fn supervise(args: &SuperviseArgs, publisher: &WritePublisher) -> Result<i32, Refusal> {
    // Before any other syscall: nothing this process spawns may inherit a lock.
    let mut locks = os::Locks::early()?;

    let envelope = envelope::read_verified(&args.envelope).map_err(|why| Refusal {
        exit: EXIT_ENVELOPE_INVALID,
        code: "envelope-invalid",
        why,
    })?;
    if !envelope::host_bin_is_current(&envelope) {
        return Err(Refusal {
            exit: EXIT_VERSION_MISMATCH,
            code: "host-version-mismatch",
            why: "the envelope names another host binary than the one running".into(),
        });
    }
    let invalid = |why: &str| Refusal {
        exit: EXIT_ENVELOPE_INVALID,
        code: "envelope-invalid",
        why: why.into(),
    };
    let run_dir = envelope["runDir"]
        .as_str()
        .map(PathBuf::from)
        .ok_or_else(|| invalid("runDir missing"))?;
    // `host_of` also reads `mode`: an envelope a controller wrote before placement went through the Session Host.
    let terminal = match crate::envelope::host_of(&envelope) {
        Some("direct") => false,
        Some("terminal") => true,
        _ => return Err(invalid("host must be direct or terminal")),
    };
    // A supervisor already ran this attempt (or its receipt exists): a second one would take the lock and,
    // by the predecessor rule, end the live domain the first one left running. Leave the attempt to adopt.
    if run_dir.join("supervisor-binding.json").exists() || run_dir.join("receipt.json").exists() {
        return Err(Refusal {
            exit: EXIT_ATTEMPT_BOUND,
            code: "attempt-already-bound",
            why: "the attempt directory already has a supervisor binding or a receipt".into(),
        });
    }
    locks.complete(&envelope, &run_dir)?;
    let mut watch = Watch::from(&envelope, &run_dir).map_err(|why| Refusal {
        exit: EXIT_ENVELOPE_INVALID,
        code: "envelope-invalid",
        why,
    })?;
    // A top-level worker seat holds one lane of the machine pool from here to the end of `supervise`; the
    // agent has exited by then. A head session and a nested dispatch carry no `lanes` and take none.
    // The envelope's soft deadline counts the whole lane wait; only the time really waited stays in it. The hard
    // ceiling is the gate's own backstop, read from the digest-sealed envelope, and the gate takes the same unused wait off it (`record_unused_wait`).
    let lane_asked = Instant::now();
    let _lane = match crate::lanes::take_for(&fgos_holder_lock::lock_root(), &envelope) {
        Ok(lane) => {
            watch.give_back(crate::lanes::unused_wait(&envelope, lane_asked.elapsed()));
            lane
        }
        Err(crate::lanes::TakeError::PoolFull(full)) => {
            return not_started(
                &envelope,
                &run_dir,
                &watch,
                locks,
                "lane-pool-full",
                &format!("{} seats are held on this machine", full.ceiling),
            );
        }
        Err(crate::lanes::TakeError::Unavailable(why)) => return Err(Refusal::internal(why)),
    };
    if terminal {
        return supervise_terminal(&envelope, &run_dir, locks, &watch, publisher);
    }

    let driver = open_driver(&envelope).map_err(Refusal::internal)?;
    let mut domain = driver
        .create(&watch.attempt_id)
        .map_err(|why| Refusal::internal(why.to_string()))?;
    if let Some(ms) = envelope["deadlines"]["killWaitMs"].as_u64() {
        domain.set_empty_wait(Duration::from_millis(ms));
    }
    let mut link = os::GoLink::new(&domain).map_err(Refusal::internal)?;
    let spec = os::gate_spec(&envelope, &run_dir, &locks, &mut link, &domain)
        .map_err(Refusal::internal)?;
    let mut spawned = driver
        .spawn_in(&mut domain, spec)
        .map_err(|why| Refusal::internal(format!("gate did not start: {why}")))?;
    let gate_started = Instant::now();

    // The domain is on record before the gate may run anything.
    if let Err(why) = bind(&envelope, &run_dir, &locks, &*driver, &domain, &spawned) {
        let _ = driver.kill_all(&mut domain, 0);
        return Err(Refusal::internal(why));
    }

    let mut sent_go = false;
    if let Some(mut go) = link.open(&mut spawned.child, gate_started) {
        if wait_for_hello(&mut go, &mut spawned, gate_started) {
            let tuple = spawned.root.to_record().to_json();
            sent_go = write_frame(&mut go, &json!({"type": "GO", "attemptId": watch.attempt_id, "envelopeDigest": watch.digest, "gateHostTuple": tuple})).is_ok();
        }
        if sent_go {
            watch_gate(&watch, &mut go, &*driver, &mut domain, &mut spawned);
        }
    }
    if !sent_go {
        // Without GO the gate runs nothing and leaves by itself; make sure.
        let _ = driver.kill_all(&mut domain, 0);
    }
    let _ = spawned.child.wait();

    // The domain must be empty before the lease goes: the gate normally
    // ended it; a best-effort driver may need one more sweep.
    if driver.is_empty(&mut domain) != DomainState::Empty {
        let _ = driver.kill_all(&mut domain, 0);
    }
    // The gate is gone: the cwd lease is released now, not after the steps.
    locks.release_cwd();

    if !sent_go {
        return not_started(
            &envelope,
            &run_dir,
            &watch,
            locks,
            "gate-silent",
            "no GO was sent, so the gate ran nothing",
        );
    }
    finish(
        &envelope,
        &run_dir,
        &watch,
        locks,
        false,
        &TerminalEnd::default(),
    )
}

/// Nothing was started, or the gate never got GO: the receipt names `abandoned-not-started` with the code from
/// `start-refused.json`, and the steps (the slot is kept) still run.
fn not_started(
    envelope: &Value,
    run_dir: &Path,
    watch: &Watch,
    locks: os::Locks,
    code: &'static str,
    why: &str,
) -> Result<i32, Refusal> {
    publish_start_refusal(run_dir, &watch.attempt_id, code, why);
    eprintln!("fgos internal supervise: attempt not started: {code}: {why}");
    finish(
        envelope,
        run_dir,
        watch,
        locks,
        true,
        &TerminalEnd::default(),
    )
}

/// The gate is gone and its domain is empty: publish the receipt, run the
/// steps, close the attempt when every step has its receipt, report on stdout.
fn finish(
    envelope: &Value,
    run_dir: &Path,
    watch: &Watch,
    locks: os::Locks,
    not_started: bool,
    end: &TerminalEnd,
) -> Result<i32, Refusal> {
    let outcome = publish_receipt_with(envelope, run_dir, "supervisor", not_started, end)
        .map_err(|why| Refusal::internal(format!("receipt.json not published: {why}")))?;
    let steps = crate::steps::run_steps(envelope, run_dir);
    let (result, pending) = match &steps {
        crate::steps::StepsOutcome::Done(ids) => {
            let closed = json!({"v": 1, "attemptId": watch.attempt_id, "closedBy": "supervisor", "steps": ids, "at": iso_utc_now()});
            serde_json::to_vec(&closed)
                .map_err(std::io::Error::other)
                .and_then(|b| publish_once(run_dir, "closed.json", &b))
                .map_err(|why| Refusal::internal(format!("closed.json not published: {why}")))?;
            ("closed", None)
        }
        other => {
            if let crate::steps::StepsOutcome::Retry { reason, .. }
            | crate::steps::StepsOutcome::Failed { reason, .. } = other
            {
                eprintln!(
                    "fgos internal supervise: step {} left open: {reason}",
                    other.pending().unwrap_or("?")
                );
            }
            ("open", other.pending().map(String::from))
        }
    };
    let mut line = json!({"result": result, "outcome": outcome});
    if let Some(step) = pending {
        line["pendingStep"] = Value::String(step);
    }
    emit(line);
    drop(locks);
    Ok(0)
}

#[cfg(unix)]
fn supervise_terminal(
    envelope: &Value,
    run_dir: &Path,
    locks: os::Locks,
    watch: &Watch,
    publisher: &WritePublisher,
) -> Result<i32, Refusal> {
    terminal::run(envelope, run_dir, locks, watch, publisher)
}

#[cfg(not(unix))]
fn supervise_terminal(
    _envelope: &Value,
    _run_dir: &Path,
    _locks: os::Locks,
    _watch: &Watch,
    _publisher: &WritePublisher,
) -> Result<i32, Refusal> {
    Err(Refusal {
        exit: EXIT_INTERNAL,
        code: "terminal-mode-unsupported",
        why: "the terminal launch mode has no driver on this platform".into(),
    })
}

fn open_driver(envelope: &Value) -> Result<Box<dyn ContainmentDriver>, String> {
    let preferred = envelope["containment"]["preferred"]
        .as_str()
        .ok_or("containment.preferred missing")?;
    let bwrap = envelope["containment"]["bwrapPrefix"]
        .as_array()
        .and_then(|p| p.first())
        .and_then(Value::as_str)
        .map(PathBuf::from);
    os::driver_for(preferred, bwrap)
}

/// `declare_domain` on the attempt lock, then `supervisor-binding.json`.
fn bind(
    envelope: &Value,
    run_dir: &Path,
    locks: &os::Locks,
    driver: &dyn ContainmentDriver,
    domain: &ContainmentDomain,
    spawned: &Spawned,
) -> Result<(), String> {
    let record = os::record_to_declare(domain.domain().ok_or("the driver returned no domain id")?);
    let kernel = driver.guarantee().level == GuaranteeLevel::Kernel;
    bind_record(envelope, run_dir, locks, &record, &spawned.root, kernel)
}

/// Resolve the failure domain from a raw JSON string or fallback to unrecorded.
pub fn resolve_failure_domain(raw: Option<&str>) -> Value {
    let parsed = raw
        .and_then(|val| serde_json::from_str::<crate::controller::scope::FailureDomain>(val).ok());
    if let Some(domain) = parsed {
        if let Ok(value) = serde_json::to_value(domain) {
            return value;
        }
    }
    json!({ "kind": "inherited", "reason": "unrecorded" })
}

/// Resolve the failure domain recorded in the environment or fallback to unrecorded.
pub fn read_current_failure_domain() -> Value {
    let val = std::env::var("FGOS_FAILURE_DOMAIN").ok();
    resolve_failure_domain(val.as_deref())
}

/// Build the supervisor binding object.
pub fn build_supervisor_binding(
    envelope: &Value,
    me: &facts::ProcTuple,
    gate: &facts::ProcTuple,
    declared: &Value,
    failure_domain: &Value,
    kernel: bool,
) -> Value {
    json!({
        "v": 1,
        "attemptId": envelope["attemptId"],
        "envelopeDigest": envelope["digest"],
        "supervisor": me.to_record().to_json(),
        "gate": gate.to_record().to_json(),
        "domain": {"kind": declared["domainKind"], "id": declared["domainId"]},
        "failureDomain": failure_domain,
        "guarantee": {
            "containment": if kernel { "kernel" } else { "best-effort" },
            "lock": "kernel",
        },
        "boundAt": iso_utc_now(),
    })
}

/// Publish `supervisor-binding.json` once to `run_dir`.
pub fn write_supervisor_binding(
    run_dir: &Path,
    envelope: &Value,
    me: &facts::ProcTuple,
    gate: &facts::ProcTuple,
    declared: &Value,
    failure_domain: &Value,
    kernel: bool,
) -> Result<(), String> {
    let binding = build_supervisor_binding(envelope, me, gate, declared, failure_domain, kernel);
    publish_once(
        run_dir,
        "supervisor-binding.json",
        &serde_json::to_vec(&binding).map_err(|e| e.to_string())?,
    )
    .map(|_| ())
    .map_err(|e| format!("supervisor-binding.json: {e}"))
}

/// [`bind`] for a domain the caller already knows: record it on the lock, then publish the binding.
fn bind_record(
    envelope: &Value,
    run_dir: &Path,
    locks: &os::Locks,
    record: &fgos_process::Domain,
    gate: &facts::ProcTuple,
    kernel: bool,
) -> Result<(), String> {
    // The supervisor holds the attempt lock exclusively.
    let predecessor = fgos_holder_lock::predecessor::record_path(&run_dir.join("attempt.lock"));
    fgos_holder_lock::predecessor::declare(&predecessor, record)
        .map_err(|e| format!("declare_domain: {e}"))?;
    locks
        .declare_on_lease(record)
        .map_err(|e| format!("declare_domain on the cwd lease: {e}"))?;
    let declared = fgos_holder_lock::predecessor::domain_json(record);
    let me = facts::self_identity().ok_or("the supervisor's own identity is unreadable")?;
    let failure_domain = read_current_failure_domain();
    write_supervisor_binding(
        run_dir,
        envelope,
        &me,
        gate,
        &declared,
        &failure_domain,
        kernel,
    )
}

/// `true` when the gate said HELLO; `false` when it left first or took too long.
fn wait_for_hello(go: &mut os::Go, spawned: &mut Spawned, since: Instant) -> bool {
    loop {
        if go.readable(TICK) {
            return read_frame(go).is_ok_and(|f| f["type"] == "HELLO");
        }
        if spawned.child.try_wait().ok().flatten().is_some() || since.elapsed() > HELLO_LIMIT {
            return false;
        }
    }
}

/// What both watch loops keep about the gate's channel and the end-of-grace sweep.
struct GateLink {
    channel_open: bool,
    /// The `tuple` of the AGENT frame, once the gate sent one.
    agent: Option<Value>,
    ended_domain: bool,
}

impl GateLink {
    fn new() -> GateLink {
        GateLink {
            channel_open: true,
            agent: None,
            ended_domain: false,
        }
    }

    /// Whether the gate reported its agent.
    #[cfg(unix)]
    fn agent_bound(&self) -> bool {
        self.agent.is_some()
    }

    /// Read what the gate sent and publish `agent-binding.json` for the first AGENT frame. One frame per
    /// look, so a noisy channel cannot starve the loop; a gate that is gone is read to its end, so an AGENT
    /// frame sent just before it left is not lost.
    fn read_frames(&mut self, watch: &Watch, go: &mut os::Go, gate_gone: bool) {
        while self.channel_open && go.readable(Duration::ZERO) {
            match read_frame(go) {
                Ok(frame) if frame["type"] == "AGENT" && self.agent.is_none() => {
                    let body = json!({"v": 1, "attemptId": watch.attempt_id, "envelopeDigest": watch.digest, "agent": frame["tuple"], "at": iso_utc_now()});
                    if let Ok(bytes) = serde_json::to_vec(&body) {
                        let _ = publish_once(&watch.run_dir, "agent-binding.json", &bytes);
                    }
                    self.agent = Some(frame["tuple"].clone());
                }
                Ok(_) => {}
                // The gate closed or broke the channel: it still reports through gate-exit.json.
                Err(_) => self.channel_open = false,
            }
            if !gate_gone {
                break;
            }
        }
    }

    /// The gate outlived its own grace after the stop at `stopped`: end the whole domain. A refused kill is
    /// tried again on the next look.
    fn escalate(&mut self, watch: &Watch, stopped: Instant, kill: impl FnOnce() -> KillOutcome) {
        if !self.ended_domain && stopped.elapsed() >= watch.grace + GATE_STOP_SLACK {
            self.ended_domain = kill() == KillOutcome::Ok;
        }
    }
}

/// Direct mode's watch. Its causes include the output budget; a terminal attempt has no capture files and so
/// no budget (`terminal.rs` keeps its own causes).
fn watch_gate(
    watch: &Watch,
    go: &mut os::Go,
    driver: &dyn ContainmentDriver,
    domain: &mut ContainmentDomain,
    spawned: &mut Spawned,
) {
    let mut last_active = Instant::now();
    let mut tail = CaptureTail { offsets: [0, 0] };
    let mut meter = OutputMeter::default();
    let mut link = GateLink::new();
    let mut stopped: Option<Instant> = None;
    let gate = spawned.root.clone();
    loop {
        let gate_gone = spawned.child.try_wait().ok().flatten().is_some();
        link.read_frames(watch, go, gate_gone);
        if gate_gone {
            return;
        }
        if tail.active(watch) {
            last_active = Instant::now();
        }
        match stopped {
            None => {
                let cause = if watch.cancel_requested() {
                    Some("cancel")
                } else if meter.over_limit(watch) {
                    Some("output-limit")
                } else if watch.soft_deadline_passed() {
                    Some("soft-deadline")
                } else if watch.idle.is_some_and(|idle| last_active.elapsed() >= idle) {
                    Some("idle")
                } else {
                    None
                };
                if let Some(cause) = cause {
                    stopped = Some(Instant::now());
                    request_stop(watch, go, &gate, cause);
                }
            }
            Some(at) => link.escalate(watch, at, || driver.kill_all(domain, 0)),
        }
        std::thread::sleep(TICK);
    }
}

/// `stop-requested.json` first, so the gate can name the cause, then STOP on
/// the channel and the platform's own nudge to the gate (SIGTERM by identity on
/// Unix; Windows has none, the gate polls the file).
fn request_stop(watch: &Watch, go: &mut os::Go, gate: &facts::ProcTuple, cause: &str) {
    let body = json!({"v": 1, "attemptId": watch.attempt_id, "cause": cause, "at": iso_utc_now()});
    if let Ok(bytes) = serde_json::to_vec(&body) {
        let _ = publish_once(&watch.run_dir, "stop-requested.json", &bytes);
    }
    let _ = write_frame(go, &json!({"type": "STOP", "cause": cause}));
    os::nudge_gate(gate);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pi_stream_fixture() -> Vec<u8> {
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pi-stream-sample.jsonl"))
            .unwrap()
    }

    /// Meter a capture holding `deltas` repeats of the fixture's streamed lines plus `real` bytes of other output.
    fn metered(tag: &str, deltas: usize, real: usize) -> (u64, u64) {
        let dir = std::env::temp_dir().join(format!("fgos-meter-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let stdout = dir.join("stdout.log");
        let mut bytes = pi_stream_fixture();
        let delta_line: Vec<u8> = pi_stream_fixture()
            .split_inclusive(|b| *b == b'\n')
            .find(|l| is_stream_delta_line(l))
            .unwrap()
            .to_vec();
        for _ in 0..deltas {
            bytes.extend_from_slice(&delta_line);
        }
        bytes.extend(std::iter::repeat(b'x').take(real));
        fs::write(&stdout, &bytes).unwrap();
        let captures = [stdout, dir.join("stderr.log")];
        let measured = OutputMeter::default().measure(&captures);
        let _ = fs::remove_dir_all(&dir);
        (bytes.len() as u64, measured)
    }

    #[test]
    fn streamed_delta_lines_do_not_count_toward_the_output_limit_real_output_does() {
        let limit = 10_000;
        // Thousands of streamed fragments, a little real output: raw size is far over the limit, real output is not.
        let (raw, real) = metered("deltas", 200, 100);
        assert!(raw > limit * 5 && real < limit, "raw {raw}, measured {real}");
        // Real output past the limit still counts, whatever the stream holds.
        let (_, real) = metered("real", 200, 20_000);
        assert!(real > limit, "measured {real}");
    }

    #[test]
    fn outcome_follows_the_receipt_contract() {
        let exit = |by: &str| json!({"stoppedBy": by});
        assert_eq!(outcome_for(Some(&exit("agent")), false), "exited");
        for by in ["soft-deadline", "idle", "hard-ceiling"] {
            assert_eq!(outcome_for(Some(&exit(by)), false), "timeout");
        }
        assert_eq!(outcome_for(Some(&exit("cancel")), false), "cancelled");
        assert_eq!(outcome_for(Some(&exit("orphan")), true), "exited");
        assert_eq!(outcome_for(Some(&exit("orphan")), false), "gate-lost");
        assert_eq!(outcome_for(None, true), "gate-lost");
        let orphan = |cause: &str| json!({"stoppedBy": "orphan", "cause": cause});
        assert_eq!(
            outcome_for(Some(&orphan("abandoned-before-brief")), true),
            "abandoned-before-brief"
        );
        assert_eq!(outcome_for(Some(&orphan("orphan-result")), true), "exited");
    }

    /// A FIFO or a link where the agent could write a capture file or `gate-exit.json` must read as
    /// absent. Each read here used to block forever on the FIFO or follow the link.
    #[cfg(unix)]
    #[test]
    fn files_the_agent_can_replace_with_a_fifo_or_a_link_read_as_absent() {
        use std::os::unix::ffi::OsStrExt;
        let dir = std::env::temp_dir().join(format!("agent-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let fifo = |name: &str| {
            let path = dir.join(name);
            let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
            // SAFETY: a NUL-terminated path that lives through the call.
            assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0);
            path
        };
        let (out, err) = (fifo("stdout.log"), dir.join("stderr.log"));
        fs::write(&err, "hello").unwrap();
        fs::write(dir.join("secret"), "{\"attemptId\":\"a1\"}").unwrap();
        std::os::unix::fs::symlink(dir.join("secret"), dir.join("gate-exit.json")).unwrap();
        let envelope = json!({
            "attemptId": "a1", "digest": "d", "runDir": dir, "host": "direct",
            "deadlines": {"gateKillGraceMs": 1000},
            "launch": {"capture": {"stdout": out, "stderr": err}, "outboxDir": dir.join("outbox")},
            "agentProtocol": {"cli": "claude"},
        });

        let (tx, rx) = std::sync::mpsc::channel();
        let (env, run_dir) = (envelope.clone(), dir.clone());
        std::thread::spawn(move || {
            let _ = tx.send(publish_receipt_as(&env, &run_dir, "supervisor", false));
        });
        let outcome = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the receipt must not wait on a FIFO")
            .unwrap();
        assert_eq!(outcome, "gate-lost", "a linked gate-exit.json is not read");
        let receipt: Value =
            serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
        assert_eq!(receipt["captureDigests"]["stdout"], Value::Null);
        assert!(receipt["captureDigests"]["stderr"]
            .as_str()
            .is_some_and(|d| d.starts_with("sha256:")));

        let watch = Watch::from(&envelope, &dir).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(CaptureTail { offsets: [0, 0] }.active(&watch));
        });
        rx.recv_timeout(Duration::from_secs(10))
            .expect("the activity read must not wait on a FIFO");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn argv_needs_protocol_one_and_an_envelope() {
        let argv = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            read_supervise_args(&argv(&["--protocol", "1", "--envelope", "/e.json"]))
                .unwrap()
                .envelope,
            PathBuf::from("/e.json")
        );
        assert_eq!(
            read_supervise_args(&argv(&["--envelope", "/e"])),
            Err(crate::route::ArgsError::VersionMismatch)
        );
        assert!(matches!(
            read_supervise_args(&argv(&["--protocol", "1"])),
            Err(crate::route::ArgsError::Usage(_))
        ));
        assert!(matches!(
            read_supervise_args(&argv(&["--protocol", "1", "--envelope", "/e", "--x", "1"])),
            Err(crate::route::ArgsError::Usage(_))
        ));
    }

    #[test]
    fn exit_zero_direct_run_reads_provider_stop_unless_outbox_has_result() {
        let dir = std::env::temp_dir().join(format!("direct-exit0-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("outbox")).unwrap();
        let out = dir.join("stdout.log");
        let err = dir.join("stderr.log");
        let vectors: Value = serde_json::from_str(include_str!(
            "../../../agent-protocol/contracts/fixtures/direct/pi/vectors.json"
        ))
        .unwrap();
        let tail_402 = vectors["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == "blocked-usage-limit-openrouter-402-before-agent-settled")
            .unwrap()["stdoutTail"]
            .as_str()
            .unwrap();
        fs::write(&out, tail_402).unwrap();
        fs::write(&err, "").unwrap();
        fs::write(
            dir.join("gate-exit.json"),
            json!({"v": 1, "attemptId": "a1", "stoppedBy": "agent", "exitCode": 0}).to_string(),
        )
        .unwrap();
        let envelope = json!({
            "attemptId": "a1", "digest": "d", "runDir": dir, "host": "direct",
            "deadlines": {"gateKillGraceMs": 1000},
            "launch": {"capture": {"stdout": out, "stderr": err}, "outboxDir": dir.join("outbox")},
            "agentProtocol": {"cli": "pi"},
        });

        assert_eq!(
            publish_receipt_as(&envelope, &dir, "supervisor", false).unwrap(),
            "exited"
        );
        let receipt: Value =
            serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
        assert_eq!(receipt["reason"], "direct:blocked:usage-limit");
        assert_eq!(receipt["outboxResult"], Value::Null);

        // With an outbox result, the outbox wins even on the same exit-0 402 stream.
        fs::remove_file(dir.join("receipt.json")).unwrap();
        fs::write(dir.join("outbox/result-1.json"), "{}").unwrap();
        assert_eq!(
            publish_receipt_as(&envelope, &dir, "supervisor", false).unwrap(),
            "exited"
        );
        let with_outbox: Value =
            serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
        assert!(with_outbox.get("reason").is_none(), "{with_outbox}");
        assert_eq!(with_outbox["outboxResult"], "result-1.json");

        // A clean exit-0 stream with no outbox result yields no reason.
        fs::remove_file(dir.join("receipt.json")).unwrap();
        fs::remove_file(dir.join("outbox/result-1.json")).unwrap();
        fs::write(
            &out,
            concat!(
                r#"{"type":"agent_end","messages":[{"role":"assistant","stopReason":"stop"}]}"#,
                "\n",
                r#"{"type":"agent_settled","aborted":false}"#,
                "\n"
            ),
        )
        .unwrap();
        assert_eq!(
            publish_receipt_as(&envelope, &dir, "supervisor", false).unwrap(),
            "exited"
        );
        let clean: Value =
            serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
        assert!(clean.get("reason").is_none(), "{clean}");

        // An exit-0 run is judged by its own error event alone: a quota wording on stderr is an ordinary
        // log line there, so it names no reason and no signal.
        fs::remove_file(dir.join("receipt.json")).unwrap();
        fs::write(
            &err,
            "ERROR: You've hit your usage limit. try again at 7:18 PM.\n",
        )
        .unwrap();
        assert_eq!(
            publish_receipt_as(&envelope, &dir, "supervisor", false).unwrap(),
            "exited"
        );
        let log_line: Value =
            serde_json::from_slice(&fs::read(dir.join("receipt.json")).unwrap()).unwrap();
        assert!(log_line.get("reason").is_none(), "{log_line}");
        assert!(log_line.get("providerSignal").is_none(), "{log_line}");

        let _ = fs::remove_dir_all(&dir);
    }
}
