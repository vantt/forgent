//! `fgos internal <route>`: the host routes Node calls for what it cannot do
//! itself (flock, the state root, the process scan, the borrow vectors).
//! Contracts: `packages/holder-lock/contracts/internal-route.*.v1.json`.
//!
//! The host dispatches here before anything else in `main`, so no child
//! process of the host can inherit an fd 3 handed to a route; the first
//! thing [`main`] does is set close-on-exec on that slot.

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use fgos_host_runtime::cli_args::{parse_args_repeating, FlagScalar, FlagValue, ParsedArgs};
use serde_json::{json, Map, Value};

use crate::borrow_vectors::{self, RunError};
use crate::driver;
use crate::port::{BorrowedCheck, Mode, Wait, DEFAULT_KILL_WAIT_MS};
#[cfg(not(windows))]
use crate::port::{NotBorrowerReason, BORROW_SLOT, LOCK_FD_ENV};

mod hold;
pub use hold::serve_requests;

/// The protocol the lock routes speak (`lock-fd`, `lock-hold`,
/// `lock-borrow-vectors`). Protocol 1 was the first
/// release; a payload that still sends it is refused, and every answer
/// carries 2, so an older facade fails closed on either side.
pub const PROTOCOL: u64 = 2;

/// The protocol of `quiesce-scan`, a read-only scan its caller (`fgctl`
/// activation) pins on its own. It does not move with the
/// lock-route protocol.
pub const SCAN_PROTOCOL: u64 = 1;

/// The protocol a route answers to and accepts.
fn protocol_of(route: &str) -> u64 {
    if route == "quiesce-scan" {
        SCAN_PROTOCOL
    } else {
        PROTOCOL
    }
}

/// Every flag a route reads: each keeps all its uses so a route can refuse a repeat.
const ROUTE_FLAGS: [&str; 22] = [
    "--borrowed-check",
    "--shared-try-path",
    "--shared-try",
    "--beacon-judge-write",
    "--beacon-clear-own",
    "--writer",
    "--writer-source",
    "--window-ms",
    "--path",
    "--mode",
    "--work",
    "--wait-ms",
    "--kill-wait-ms",
    "--predecessor-kinds",
    "--try",
    "--vector",
    "--keep-repo",
    "--root",
    "--dir",
    "--exclude-pid",
    "--process-table",
    "--workspace-only",
];

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_MISMATCH: i32 = 3;
const EXIT_NEGATIVE: i32 = 10;
const EXIT_TIMEOUT: i32 = 11;
const EXIT_UNAVAILABLE: i32 = 12;
const EXIT_INTERNAL: i32 = 70;

/// Set close-on-exec on slot 3 if it is open: a descriptor handed to a
/// route never reaches anything the route spawns.
fn seal_slot3() {
    #[cfg(unix)]
    {
        // SAFETY: fcntl only reads and sets descriptor flags; a closed slot
        // fails with EBADF and is left alone.
        unsafe {
            let flags = libc::fcntl(BORROW_SLOT as libc::c_int, libc::F_GETFD);
            if flags >= 0 {
                libc::fcntl(
                    BORROW_SLOT as libc::c_int,
                    libc::F_SETFD,
                    flags | libc::FD_CLOEXEC,
                );
            }
        }
    }
}

fn line(protocol: u64, result: Option<&str>, fields: Value) -> String {
    let mut map = Map::new();
    map.insert("v".into(), json!(protocol));
    map.insert("protocol".into(), json!(protocol));
    if let Some(result) = result {
        map.insert("result".into(), json!(result));
    }
    if let Value::Object(extra) = fields {
        map.extend(extra);
    }
    Value::Object(map).to_string()
}

fn emit_as(protocol: u64, result: Option<&str>, fields: Value, code: i32) -> i32 {
    println!("{}", line(protocol, result, fields));
    code
}

fn emit(result: Option<&str>, fields: Value, code: i32) -> i32 {
    emit_as(PROTOCOL, result, fields, code)
}

fn error_as(protocol: u64, code: &str, message: &str, exit: i32) -> i32 {
    eprintln!("fgos internal: {code}: {message}");
    emit_as(
        protocol,
        Some("error"),
        json!({ "code": code, "message": message }),
        exit,
    )
}

fn error(code: &str, message: &str, exit: i32) -> i32 {
    error_as(PROTOCOL, code, message, exit)
}

fn usage_as(protocol: u64, message: &str) -> i32 {
    error_as(protocol, "usage", message, EXIT_USAGE)
}

fn usage(message: &str) -> i32 {
    usage_as(PROTOCOL, message)
}

/// Flags of one route call: `--name value` pairs and bare switches, in order.
struct Flags {
    items: Vec<(String, Option<String>)>,
}

impl Flags {
    /// Reads the host's parsed call against one route's grammar: a flag in
    /// `takes_value` needs a value, one in `switches` takes none, and any other
    /// flag or a positional is refused. Every use of a flag is kept.
    fn parse(
        parsed: &ParsedArgs,
        takes_value: &[&str],
        switches: &[&str],
    ) -> Result<Flags, String> {
        if let Some(positional) = parsed.positional.first() {
            return Err(format!("unknown argument {positional}"));
        }
        let mut items = Vec::new();
        for (name, value) in &parsed.flags {
            let flag = format!("--{name}");
            let uses = match value {
                FlagValue::One(one) => std::slice::from_ref(one),
                FlagValue::Many(many) => many.as_slice(),
            };
            for scalar in uses {
                match scalar {
                    FlagScalar::Str(text) if takes_value.contains(&flag.as_str()) => {
                        items.push((flag.clone(), Some(text.clone())));
                    }
                    FlagScalar::Bool if takes_value.contains(&flag.as_str()) => {
                        return Err(format!("{flag} needs a value"));
                    }
                    FlagScalar::Bool if switches.contains(&flag.as_str()) => {
                        items.push((flag.clone(), None));
                    }
                    FlagScalar::Str(text) if switches.contains(&flag.as_str()) => {
                        return Err(format!("unknown argument {text}"));
                    }
                    _ => return Err(format!("unknown argument {flag}")),
                }
            }
        }
        Ok(Flags { items })
    }

    fn values(&self, name: &str) -> Vec<&str> {
        self.items
            .iter()
            .filter(|(n, _)| n == name)
            .filter_map(|(_, v)| v.as_deref())
            .collect()
    }

    fn one(&self, name: &str) -> Result<Option<&str>, String> {
        let values = self.values(name);
        match values.len() {
            0 => Ok(None),
            1 => Ok(Some(values[0])),
            _ => Err(format!("{name} given more than once")),
        }
    }

    fn has(&self, name: &str) -> bool {
        self.items.iter().any(|(n, _)| n == name)
    }
}

fn positive_ms(raw: &str, flag: &str, min: u64) -> Result<u64, String> {
    raw.parse::<u64>()
        .ok()
        .filter(|n| *n >= min)
        .ok_or_else(|| format!("{flag} needs an integer >= {min}, got {raw}"))
}

/// `fgos internal <route> ...`. `args` are the arguments after `internal`.
/// Returns the process exit code; prints exactly one JSON line on stdout.
pub fn main(args: &[OsString]) -> i32 {
    seal_slot3();
    let mut strings = Vec::with_capacity(args.len());
    for arg in args {
        match arg.to_str() {
            Some(s) => strings.push(s.to_string()),
            None => return usage("arguments must be UTF-8"),
        }
    }
    let Some((route, _)) = strings.split_first() else {
        return usage(
            "fgos internal <lock-fd|lock-hold|quiesce-scan|lock-borrow-vectors> --protocol 2 ...",
        );
    };
    // Every flag any route reads keeps all its uses, so a route can refuse a
    // flag given twice; `--protocol` keeps its last use.
    let mut parsed = match parse_args_repeating(&args[1..], &ROUTE_FLAGS) {
        Ok(parsed) => parsed,
        Err(err) => return usage(&err.to_string()),
    };
    // The protocol is checked before anything else about the call, so a
    // payload of another release always learns that first.
    let protocol = match parsed.flag("protocol") {
        Some(FlagValue::One(FlagScalar::Str(text))) => Some(text.clone()),
        _ => None,
    };
    parsed.flags.retain(|(name, _)| name != "protocol");
    let spoken = protocol_of(route);
    if protocol.as_deref() != Some(spoken.to_string().as_str()) {
        let message = format!(
            "this host speaks internal protocol {spoken} on {route}; the call asked for {}",
            protocol.as_deref().unwrap_or("none")
        );
        return error_as(spoken, "host-version-mismatch", &message, EXIT_MISMATCH);
    }
    match route.as_str() {
        "lock-fd" => lock_fd(&parsed),
        "lock-hold" => lock_hold(&parsed),
        "quiesce-scan" => quiesce_scan(&parsed),
        "lock-borrow-vectors" => lock_borrow_vectors(&parsed),
        other => usage(&format!("unknown internal route {other}")),
    }
}

/// The pre-commit hook's commit-activity beacon, judged and written (`--beacon-judge-write`) or cleared by its own
/// writer (`--beacon-clear-own`). The writer's identity is the caller's: a missing or malformed `--writer` is a
/// usage refusal, so the hook refuses the commit (fail-closed), while a corrupt or unreadable beacon and a failed
/// write only warn (the beacon is a hint).
fn beacon_op(flags: &Flags) -> i32 {
    let writer = match flags.one("--writer") {
        Ok(Some(text)) => match crate::beacon::writer_id_from_text(text) {
            Some(id) => id,
            None => return usage("--writer needs a non-empty id"),
        },
        _ => return usage("--writer <id> is required once"),
    };
    if let Ok(Some(fgos_dir)) = flags.one("--beacon-clear-own") {
        if flags.items.len() != 2 {
            return usage("--beacon-clear-own takes only --writer");
        }
        return match crate::beacon::clear_beacon_if_own(Path::new(fgos_dir), &writer) {
            Ok(cleared) => emit(Some(cleared.as_str()), json!({}), EXIT_OK),
            Err(err) => error("io", &format!("beacon: {err}"), EXIT_INTERNAL),
        };
    }
    let Ok(Some(fgos_dir)) = flags.one("--beacon-judge-write") else {
        return usage("--beacon-judge-write needs the .fgos directory");
    };
    let window_ms = match flags.one("--window-ms") {
        Ok(Some(raw)) => match positive_ms(raw, "--window-ms", 1) {
            Ok(ms) if ms <= MAX_SAFE_INTEGER => ms as i64,
            Ok(_) => return usage("--window-ms is too large"),
            Err(message) => return usage(&message),
        },
        _ => return usage("--window-ms <ms> is required once"),
    };
    let source = match flags.one("--writer-source") {
        Ok(source) => source,
        Err(message) => return usage(&message),
    };
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    let gate = crate::beacon::judge_and_write(
        Path::new(fgos_dir),
        &writer,
        source,
        window_ms,
        now_ms,
        caller_pid(),
    );
    let mut fields = Map::new();
    fields.insert("reason".into(), json!(gate.judgement.reason));
    if let Some(age) = gate.judgement.age_ms {
        fields.insert("ageMs".into(), json!(age));
    }
    if let Some(remaining) = gate.judgement.remaining_ms {
        fields.insert("remainingMs".into(), json!(remaining));
    }
    fields.insert("warnings".into(), json!(gate.warnings));
    match gate.judgement.decision {
        crate::beacon::Decision::Allow => emit(Some("allow"), Value::Object(fields), EXIT_OK),
        crate::beacon::Decision::Refuse => {
            emit(Some("refuse"), Value::Object(fields), EXIT_NEGATIVE)
        }
    }
}

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// The process that asked: the beacon's `auditPid` names the committing hook, never this helper.
fn caller_pid() -> u32 {
    #[cfg(unix)]
    {
        // SAFETY: getppid has no preconditions and cannot fail.
        unsafe { libc::getppid() as u32 }
    }
    #[cfg(not(unix))]
    {
        std::process::id()
    }
}

#[cfg(not(windows))]
fn take_slot3() -> std::io::Result<File> {
    fgos_process::control::take_inherited(fgos_process::FdSlot(BORROW_SLOT))
}

/// `lock-fd`: the two modes that keep a process boundary, because their caller
/// is a process the door cannot reach (the git hook, run from a checkout).
/// `--borrowed-check <path>` is the borrower test of a process that may have
/// inherited a borrowed description; `--shared-try` is one non-blocking shared
/// lock attempt on the description at fd 3, so it never waits and never
/// obstructs a holder. Every other lock operation runs in the caller's process
/// through the addon's `holderLock`.
fn lock_fd(parsed: &ParsedArgs) -> i32 {
    let flags = match Flags::parse(
        parsed,
        &[
            "--borrowed-check",
            "--shared-try-path",
            "--beacon-judge-write",
            "--beacon-clear-own",
            "--writer",
            "--writer-source",
            "--window-ms",
        ],
        &["--shared-try"],
    ) {
        Ok(flags) => flags,
        Err(message) => return usage(&message),
    };
    const MODES: [&str; 5] = [
        "--borrowed-check",
        "--shared-try",
        "--shared-try-path",
        "--beacon-judge-write",
        "--beacon-clear-own",
    ];
    let modes = flags
        .items
        .iter()
        .filter(|(name, _)| MODES.contains(&name.as_str()))
        .count();
    if modes != 1 {
        return usage(
            "exactly one of --borrowed-check <path>, --shared-try, --shared-try-path <path>, --beacon-judge-write <fgosDir>, --beacon-clear-own <fgosDir>",
        );
    }
    if flags.has("--beacon-judge-write") || flags.has("--beacon-clear-own") {
        return beacon_op(&flags);
    }
    if flags.items.len() != 1 {
        return usage("--writer, --writer-source and --window-ms belong to the beacon modes");
    }
    let drv = driver::current();
    if !drv.supported() {
        return emit(
            Some("unavailable"),
            json!({ "reason": "unsupported-platform", "detail": drv.unsupported_detail() }),
            EXIT_UNAVAILABLE,
        );
    }
    if flags.has("--shared-try") {
        return shared_try();
    }
    if flags.has("--shared-try-path") {
        return match flags.one("--shared-try-path") {
            Ok(Some(path)) => shared_try_path(Path::new(path)),
            _ => usage("--shared-try-path needs a path"),
        };
    }
    let lock_path = match flags.one("--borrowed-check") {
        Ok(Some(path)) => PathBuf::from(path),
        _ => return usage("--borrowed-check needs a path"),
    };
    #[cfg(windows)]
    let answer = {
        let env = std::env::var(crate::LOCK_JOB_ENV).ok();
        crate::borrowed_check_job(&lock_path, env.as_deref())
    };
    #[cfg(not(windows))]
    let answer = {
        let file = match take_slot3() {
            Ok(file) => file,
            Err(_) => {
                return emit(
                    Some("not-borrower"),
                    json!({ "reason": NotBorrowerReason::FdMissing.as_str() }),
                    EXIT_NEGATIVE,
                )
            }
        };
        let env = std::env::var(LOCK_FD_ENV).ok();
        crate::port::borrowed_check(&file, &lock_path, env.as_deref(), BORROW_SLOT)
    };
    match answer {
        BorrowedCheck::Borrower => emit(Some("borrower"), json!({}), EXIT_OK),
        BorrowedCheck::NotBorrower(reason) => emit(
            Some("not-borrower"),
            json!({ "reason": reason.as_str() }),
            EXIT_NEGATIVE,
        ),
    }
}

#[cfg(windows)]
fn shared_try() -> i32 {
    emit(
        Some("unavailable"),
        json!({ "reason": "unsupported-platform", "detail": "--shared-try hands a descriptor to the route; on Windows use --shared-try-path" }),
        EXIT_UNAVAILABLE,
    )
}

#[cfg(not(windows))]
fn shared_try() -> i32 {
    match take_slot3() {
        Ok(file) => say(shared_probe(&file)),
        Err(err) => error(
            "io",
            &format!("fd 3 is not an open lock file: {err}"),
            EXIT_INTERNAL,
        ),
    }
}

/// `--shared-try-path <lockFile>`: the same one non-blocking shared try, on a
/// fresh description this process opens itself (the form Windows uses, where a
/// descriptor cannot be handed over). The existing file is opened read-only:
/// never created, truncated or cleaned, and no predecessor admission runs. The
/// lock is released and the handle closed before the answer is written.
fn shared_try_path(path: &Path) -> i32 {
    let file = match OpenOptions::new().read(true).open(path) {
        Ok(file) => file,
        Err(err) => {
            return error(
                "io",
                &format!("cannot open {}: {err}", path.display()),
                EXIT_INTERNAL,
            )
        }
    };
    let answer = shared_probe(&file);
    driver::current().unlock_private(&file);
    drop(file);
    say(answer)
}

/// What one shared try found, before anything is written.
enum Answer {
    Say(&'static str, Value, i32),
    Fail(String),
}

fn say(answer: Answer) -> i32 {
    match answer {
        Answer::Say(result, fields, code) => emit(Some(result), fields, code),
        Answer::Fail(message) => error("io", &message, EXIT_INTERNAL),
    }
}

fn shared_probe(file: &File) -> Answer {
    match driver::current().file_guarantee(file) {
        Ok(g) if !g.usable() => {
            return Answer::Say(
                "unavailable",
                json!({ "reason": "unsupported-filesystem", "detail": g.notes.join("; ") }),
                EXIT_UNAVAILABLE,
            )
        }
        Ok(_) => {}
        Err(err) => {
            return Answer::Say(
                "unavailable",
                json!({ "reason": "io-error", "detail": format!("file guarantee: {err}") }),
                EXIT_UNAVAILABLE,
            )
        }
    }
    match crate::port::lock_description(file, Mode::Sh, Wait::Try) {
        Ok(crate::port::DescriptionLock::Locked) => Answer::Say("free", json!({}), EXIT_OK),
        Ok(_) => Answer::Say(
            "held",
            json!({ "reason": "kernel-lock-held" }),
            EXIT_NEGATIVE,
        ),
        Err(err) => Answer::Fail(format!("shared lock: {err}")),
    }
}

/// `lock-hold --path <lockFile> --mode ex|sh --work <dir> (--try | --wait-ms N)
/// [--kill-wait-ms K]`: the Windows helper that holds one lock for Node.
fn lock_hold(parsed: &ParsedArgs) -> i32 {
    let flags = match Flags::parse(
        parsed,
        &[
            "--path",
            "--mode",
            "--work",
            "--wait-ms",
            "--kill-wait-ms",
            "--predecessor-kinds",
        ],
        &["--try"],
    ) {
        Ok(flags) => flags,
        Err(message) => return usage(&message),
    };
    let parsed = (|| -> Result<hold::HoldArgs, String> {
        let path = flags
            .one("--path")?
            .ok_or("--path <lockFile> is required")?;
        let work = flags.one("--work")?.ok_or("--work <dir> is required")?;
        let mode = match flags.one("--mode")?.ok_or("--mode ex|sh is required")? {
            "ex" => Mode::Ex,
            "sh" => Mode::Sh,
            other => return Err(format!("--mode needs ex or sh, got {other}")),
        };
        let wait = match (flags.has("--try"), flags.one("--wait-ms")?) {
            (true, None) => Wait::Try,
            (false, Some(raw)) => Wait::Ms(positive_ms(raw, "--wait-ms", 1)?),
            _ => return Err("exactly one of --try, --wait-ms N is required".to_string()),
        };
        if flags.values("--try").len() > 1 {
            return Err("--try given more than once".to_string());
        }
        let kill_wait_ms = flags
            .one("--kill-wait-ms")?
            .map(|raw| positive_ms(raw, "--kill-wait-ms", 0))
            .transpose()?
            .unwrap_or(DEFAULT_KILL_WAIT_MS);
        let predecessor_kinds = flags
            .one("--predecessor-kinds")?
            .map(|s| s.split(',').map(str::to_string).collect())
            .unwrap_or_default();
        Ok(hold::HoldArgs {
            predecessor_kinds,
            path: PathBuf::from(path),
            mode,
            wait,
            kill_wait_ms,
            work: PathBuf::from(work),
        })
    })();
    #[cfg_attr(not(windows), allow(unused_variables))]
    let parsed = match parsed {
        Ok(parsed) => parsed,
        Err(message) => return usage(&message),
    };
    #[cfg(windows)]
    {
        match hold::watch_parent() {
            Ok(parent_gone) => hold::run(&parsed, parent_gone),
            Err(detail) => hold::parent_unopenable(&parsed, &detail),
        }
    }
    #[cfg(not(windows))]
    {
        emit(
            Some("unavailable"),
            json!({ "reason": "unsupported-platform", "detail": "lock-hold is the Windows helper; other platforms hand a descriptor to lock-fd" }),
            EXIT_UNAVAILABLE,
        )
    }
}

fn lock_borrow_vectors(parsed: &ParsedArgs) -> i32 {
    let flags = match Flags::parse(parsed, &["--vector"], &["--keep-repo"]) {
        Ok(flags) => flags,
        Err(message) => return usage(&message),
    };
    let only: Vec<String> = flags
        .values("--vector")
        .into_iter()
        .map(str::to_string)
        .collect();
    let ran = match crate::port::HelperExe::current() {
        Ok(helper) => {
            borrow_vectors::run(Path::new("git"), &helper, &only, flags.has("--keep-repo"))
        }
        Err(err) => Err(RunError::Unavailable(format!(
            "the running executable is unknown: {err}"
        ))),
    };
    let report = match ran {
        Ok(report) => report,
        Err(RunError::Usage(message)) => return usage(&message),
        Err(RunError::Unavailable(detail)) => {
            return emit(
                Some("unavailable"),
                json!({ "detail": detail }),
                EXIT_UNAVAILABLE,
            )
        }
    };
    let pass = report.pass();
    let verdict = |ok: bool| if ok { "pass" } else { "fail" };
    let vectors: Vec<Value> = report
        .vectors
        .iter()
        .map(|v| json!({ "name": v.name, "result": verdict(v.pass), "elapsedMs": v.elapsed_ms, "detail": v.detail }))
        .collect();
    let mut fields = json!({
        "vectors": vectors,
        "sibling": { "result": verdict(report.sibling.0), "detail": report.sibling.1 },
        "gitVersion": report.git_version,
        "elapsedMs": report.elapsed_ms,
    });
    if report.elapsed_ms > 1000.0 {
        fields["detail"] = json!(format!(
            "run took {} ms, over the 1000 ms budget",
            report.elapsed_ms
        ));
    }
    if let Some(kept) = &report.kept {
        fields["keptRepo"] = json!(kept.to_string_lossy());
    }
    emit(
        Some(verdict(pass)),
        fields,
        if pass { EXIT_OK } else { EXIT_NEGATIVE },
    )
}

fn quiesce_scan(parsed: &ParsedArgs) -> i32 {
    let flags = match Flags::parse(
        parsed,
        &["--root", "--dir", "--exclude-pid", "--process-table"],
        &["--workspace-only"],
    ) {
        Ok(flags) => flags,
        Err(message) => return usage_as(SCAN_PROTOCOL, &message),
    };
    let roots: Vec<PathBuf> = flags
        .values("--root")
        .into_iter()
        .map(PathBuf::from)
        .collect();
    if roots.is_empty() {
        return usage_as(
            SCAN_PROTOCOL,
            "quiesce-scan needs at least one --root <path>",
        );
    }
    // Linked worktrees come from the caller's Git listing; holder-lock never runs Git.
    let dirs: Vec<PathBuf> = flags
        .values("--dir")
        .into_iter()
        .map(PathBuf::from)
        .collect();
    if !dirs.is_empty() && roots.len() != 1 {
        return usage_as(
            SCAN_PROTOCOL,
            "quiesce-scan --dir belongs to exactly one --root",
        );
    }
    let mut exclude = Vec::new();
    for raw in flags.values("--exclude-pid") {
        match raw.parse::<u32>() {
            Ok(pid) => exclude.push(pid),
            Err(_) => {
                return usage_as(
                    SCAN_PROTOCOL,
                    &format!("--exclude-pid needs a pid, got {raw}"),
                )
            }
        }
    }
    let table = flags.values("--process-table").into_iter().next();
    quiesce::scan(
        &roots,
        &dirs,
        &exclude,
        flags.has("--workspace-only"),
        table.map(Path::new),
    )
}

mod quiesce {
    use super::*;

    fn emit(result: Option<&str>, fields: Value, code: i32) -> i32 {
        emit_as(SCAN_PROTOCOL, result, fields, code)
    }
    use fgos_process::facts::{scan as scan_processes, ProcTuple, ProcView, Scan, ScanFilter};
    use fgos_process::ProcId;
    use std::collections::HashMap;
    use std::time::Duration;

    /// How long one process directory may take to resolve before the scan
    /// counts that directory as unreadable and goes on.
    const CWD_RESOLVE_WAIT: Duration = Duration::from_secs(2);

    /// Resolves a process's recorded directory like the workspace directories
    /// are (a process records its directory as it was typed, possibly an 8.3
    /// short name or a relative spelling). Each distinct directory is resolved
    /// once per scan, on its own thread with a bounded wait, so a directory on
    /// a hung share cannot hold the scan.
    struct CwdResolver {
        resolve: fn(&Path) -> std::io::Result<PathBuf>,
        #[cfg_attr(not(windows), allow(dead_code))]
        wait: Duration,
        seen: HashMap<PathBuf, Option<PathBuf>>,
    }

    impl CwdResolver {
        fn new(resolve: fn(&Path) -> std::io::Result<PathBuf>, wait: Duration) -> Self {
            Self {
                resolve,
                wait,
                seen: HashMap::new(),
            }
        }

        /// The resolved directory; the typed one when it cannot be resolved
        /// (it may be gone); `None` when resolving did not finish in time.
        fn resolve(&mut self, cwd: &Path) -> Option<PathBuf> {
            if let Some(known) = self.seen.get(cwd) {
                return known.clone();
            }
            let resolved = self.resolve_bounded(cwd);
            self.seen.insert(cwd.to_path_buf(), resolved.clone());
            resolved
        }

        /// Off Windows the resolver only returns the recorded path, so it runs
        /// inline; on Windows canonicalizing can hang on a dead network share,
        /// so it runs on a thread the wait bounds. A thread that cannot start
        /// counts as unreadable.
        #[cfg(not(windows))]
        fn resolve_bounded(&self, cwd: &Path) -> Option<PathBuf> {
            Some((self.resolve)(cwd).unwrap_or_else(|_| cwd.to_path_buf()))
        }

        #[cfg(windows)]
        fn resolve_bounded(&self, cwd: &Path) -> Option<PathBuf> {
            let (tx, rx) = std::sync::mpsc::channel();
            let (resolve, owned) = (self.resolve, cwd.to_path_buf());
            std::thread::Builder::new()
                .spawn(move || {
                    let _ = tx.send(resolve(&owned));
                })
                .ok()?;
            match rx.recv_timeout(self.wait) {
                Ok(Ok(path)) => Some(path),
                Ok(Err(_)) => Some(cwd.to_path_buf()),
                Err(_) => None,
            }
        }
    }

    /// The scan's resolution of a recorded directory: the canonical form on
    /// Windows, the recorded one elsewhere (`/proc` records it resolved).
    fn resolve_recorded(path: &Path) -> std::io::Result<PathBuf> {
        if cfg!(windows) {
            path.canonicalize()
        } else {
            Ok(path.to_path_buf())
        }
    }

    /// Whether `path`, already resolved, lies inside `dir`. On Windows both
    /// are compared in their plain drive spelling (a canonical path carries
    /// the `\\?\` prefix a recorded directory does not) and without regard
    /// to case.
    fn within(path: &Path, dir: &Path) -> bool {
        #[cfg(windows)]
        {
            let plain = |p: &Path| {
                PathBuf::from(
                    fgos_process::path::plain_path(p)
                        .to_string_lossy()
                        .to_lowercase(),
                )
            };
            plain(path).starts_with(plain(dir))
        }
        #[cfg(not(windows))]
        {
            path.starts_with(dir)
        }
    }

    /// A workspace root and the linked worktrees its caller listed.
    fn workspace_dirs(root: &Path, linked: &[PathBuf]) -> Vec<PathBuf> {
        let mut dirs = vec![root.canonicalize().unwrap_or_else(|_| root.to_path_buf())];
        for p in linked {
            let p = p.canonicalize().unwrap_or_else(|_| p.clone());
            if !dirs.contains(&p) {
                dirs.push(p);
            }
        }
        dirs
    }

    /// A typed execution root (`--dir`, `--worktree`, `--cwd`, `-C`) that
    /// resolves inside the workspace. Only these typed values count; any other
    /// argument, a prompt or a path, is text. Relative values resolve at cwd.
    fn workspace_argument(argv: &[String], cwd: Option<&Path>, dirs: &[PathBuf]) -> bool {
        argv.iter().enumerate().any(|(i, arg)| {
            let value = if let Some((key, value)) = arg.split_once('=') {
                matches!(key, "--dir" | "--worktree" | "--cwd").then_some(value)
            } else if i > 0
                && matches!(
                    argv[i - 1].as_str(),
                    "--dir" | "--worktree" | "--cwd" | "-C"
                )
            {
                Some(arg.as_str())
            } else {
                None
            };
            value.is_some_and(|value| {
                let p = Path::new(value);
                let resolved = if p.is_absolute() {
                    Some(p.to_path_buf())
                } else {
                    cwd.map(|cwd| cwd.join(p))
                };
                resolved
                    .map(|p| p.canonicalize().unwrap_or(p))
                    .is_some_and(|p| dirs.iter().any(|d| within(&p, d)))
            })
        })
    }

    /// Whether a process whose cwd or environ could not be read may still be
    /// a fgOS process. Its argv stays readable without ptrace access: a
    /// session helper the user's own service manager runs without ptrace
    /// access (systemd's `(sd-pam)`) names neither node nor a fgOS binary and
    /// is not counted, or no systemd machine could ever scan clean. When the
    /// argv cannot be read, the image name judges instead (a non-elevated
    /// Windows user cannot read the command line of System, Registry or
    /// another user's `svchost.exe`, and those are not fgOS). Only when
    /// neither is known does it still count.
    fn could_be_fgos(argv: Option<&[String]>, exe: Option<&Path>) -> bool {
        let first = match argv {
            // An empty argv of a process whose image is readable is a live
            // process still inside `exec` after the settle window: it may be
            // fgOS. Without a readable image it is a zombie or kernel thread.
            Some([]) => return exe.is_some(),
            Some(argv) => argv.first().map(String::as_str),
            None => match exe {
                Some(exe) => Some(exe.to_str().unwrap_or("")),
                None => return true,
            },
        };
        let Some(first) = first else { return false };
        let base = Path::new(first)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        // A Windows program name carries its `.exe` and any letter case; the
        // image name of a process that could not be opened is judged the same
        // way on every platform.
        let lowered = base.to_ascii_lowercase();
        let base = lowered.strip_suffix(".exe").unwrap_or(&lowered);
        crate::origin::is_script_runtime(base) || crate::origin::FGOS_BINARIES.contains(&base)
    }

    /// How a process belongs to one workspace, if it does: its cwd is inside
    /// the workspace (`cwd`), or a typed execution root in its argv resolves
    /// inside it (`cmdline`). Both count in workspace-only mode (the caller
    /// filters what the process is); otherwise only for a process whose argv
    /// could be fgOS, so an idle shell, an agent session or `git -C` is not a
    /// writer. A process whose argv cannot be read still counts. Argument
    /// text alone never counts.
    fn workspace_hit(
        cmdline: Option<&[String]>,
        cwd: Option<&Path>,
        dirs: &[PathBuf],
        workspace_only: bool,
    ) -> Option<&'static str> {
        if !workspace_only && !could_be_fgos(cmdline, None) {
            return None;
        }
        if cwd.is_some_and(|cwd| dirs.iter().any(|d| within(cwd, d))) {
            Some("cwd")
        } else if workspace_argument(cmdline.unwrap_or_default(), cwd, dirs) {
            Some("cmdline")
        } else {
            None
        }
    }

    /// Whether the scanned process may run as this process's effective user.
    /// A user that could not be read is possibly the same one: an unknown
    /// owner must not look like another user's process. A non-dumpable
    /// process (ssh-agent, gpg-agent) keeps its `/proc/<pid>` directory and
    /// status uid, so the uid the scan already read answers it.
    #[cfg(target_os = "linux")]
    fn maybe_same_user(view: &ProcView) -> bool {
        // SAFETY: geteuid has no preconditions.
        view.effective_uid
            .is_none_or(|uid| uid == unsafe { libc::geteuid() })
    }

    /// On Windows `effective_uid` carries a digest of the token's user SID.
    #[cfg(windows)]
    fn maybe_same_user(view: &ProcView) -> bool {
        view.effective_uid
            .is_none_or(|uid| Some(uid) == fgos_process::facts::self_effective_uid())
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    fn maybe_same_user(_view: &ProcView) -> bool {
        false
    }

    /// Whether a process that did not place itself in the workspace still
    /// counts as unreadable: something about it could not be read, it may be
    /// this user's, and its argv could be fgOS. In workspace-only mode the
    /// unreadable part must be its cwd (a readable cwd outside the workspace
    /// is a process elsewhere); an elevated or 32-bit Windows process, or a
    /// root process on Linux, can hide its cwd, and it must not scan clean.
    fn counts_as_unreadable(view: &ProcView, workspace_only: bool, same_user: bool) -> bool {
        let hidden = if workspace_only {
            view.cwd.is_none()
        } else {
            !view.unreadable.is_empty()
        } || empty_argv_of_live_process(view);
        hidden && same_user && could_be_fgos(view.cmdline.as_deref(), view.exe.as_deref())
    }

    /// A process whose image is readable but whose argv is still empty: its
    /// identity cannot be judged, so it is never taken for "not fgOS".
    fn empty_argv_of_live_process(view: &ProcView) -> bool {
        view.exe.is_some() && view.cmdline.as_ref().is_some_and(|argv| argv.is_empty())
    }

    /// Why a process counts as unreadable, in words a person can act on.
    fn unreadable_reason(view: &ProcView, workspace_only: bool) -> String {
        let mut reasons = Vec::new();
        if view.cmdline.is_none() {
            reasons.push("argv unreadable".to_string());
        } else if empty_argv_of_live_process(view) {
            reasons.push("argv empty (still starting?)".to_string());
        }
        if view.cwd.is_none() {
            reasons.push("cwd unreadable".to_string());
        }
        if view.effective_uid.is_none() {
            reasons.push("user unreadable".to_string());
        }
        if !workspace_only {
            reasons.extend(
                view.unreadable
                    .iter()
                    .map(|part| format!("{part} unreadable")),
            );
        }
        reasons.dedup();
        reasons.join(", ")
    }

    fn unreadable_entry(view: &ProcView, workspace_only: bool) -> Value {
        json!({
            "pid": view.pid.0,
            "argv": view.cmdline,
            "reason": unreadable_reason(view, workspace_only),
        })
    }

    /// The process-table port: the caller's table file when it names one,
    /// else the live `/proc` (or Windows) scan. A named table that is missing
    /// or malformed is an error, never an empty (clean) table.
    fn read_table(table: Option<&Path>, filter: &ScanFilter) -> Result<Scan, String> {
        let Some(path) = table else {
            return Ok(scan_processes(filter));
        };
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("process table {} is unreadable: {e}", path.display()))?;
        parse_table(&text).map(Scan::Views)
    }

    /// A table is a JSON array of `{ "pid", "startTime"?, "exe"?, "argv"?,
    /// "cwd"?, "effectiveUid"?, "unreadable"? }`; an absent or null field is
    /// one the scan could not read, as in a live scan.
    fn parse_table(text: &str) -> Result<Vec<ProcView>, String> {
        let bad = |why: &str| format!("process table is malformed: {why}");
        let rows: Value = serde_json::from_str(text).map_err(|e| bad(&e.to_string()))?;
        let rows = rows.as_array().ok_or_else(|| bad("not an array"))?;
        rows.iter()
            .map(|row| {
                let pid = row["pid"]
                    .as_u64()
                    .and_then(|p| u32::try_from(p).ok())
                    .ok_or_else(|| bad("a row has no pid"))?;
                let text_of = |key: &str| -> Result<Option<String>, String> {
                    match &row[key] {
                        Value::Null => Ok(None),
                        Value::String(text) => Ok(Some(text.clone())),
                        _ => Err(bad(&format!("{key} is not a string"))),
                    }
                };
                let number_of = |key: &str| -> Result<Option<u32>, String> {
                    match &row[key] {
                        Value::Null => Ok(None),
                        value => value
                            .as_u64()
                            .and_then(|n| u32::try_from(n).ok())
                            .map(Some)
                            .ok_or_else(|| bad(&format!("{key} is not an unsigned integer"))),
                    }
                };
                let argv = match &row["argv"] {
                    Value::Null => None,
                    Value::Array(items) => Some(
                        items
                            .iter()
                            .map(|a| a.as_str().map(str::to_string))
                            .collect::<Option<Vec<_>>>()
                            .ok_or_else(|| bad("argv holds a non-string"))?,
                    ),
                    _ => return Err(bad("argv is not an array")),
                };
                let cwd = text_of("cwd")?.map(PathBuf::from);
                let exe = text_of("exe")?.map(PathBuf::from);
                let start_time = match &row["startTime"] {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    Value::Number(n) if n.is_u64() => Some(n.to_string()),
                    _ => return Err(bad("startTime is not a string or unsigned integer")),
                };
                let effective_uid = number_of("effectiveUid")?;
                let mut unreadable: Vec<String> = match &row["unreadable"] {
                    Value::Null => Vec::new(),
                    Value::Array(items) => items
                        .iter()
                        .map(|u| u.as_str().map(str::to_string))
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| bad("unreadable holds a non-string"))?,
                    _ => return Err(bad("unreadable is not an array")),
                };
                // A field the table leaves out is one the scan could not read,
                // named as the live scan names it.
                for (name, absent) in [
                    ("cwd", cwd.is_none()),
                    ("cmdline", argv.is_none()),
                    ("exe", exe.is_none()),
                ] {
                    if absent && !unreadable.iter().any(|u| u == name) {
                        unreadable.push(name.to_string());
                    }
                }
                Ok(ProcView {
                    effective_uid,
                    pid: ProcId(pid),
                    tuple: start_time.map(|start_time| ProcTuple {
                        host: String::new(),
                        boot_id: None,
                        pid_ns: "none".to_string(),
                        pid: ProcId(pid),
                        start_time,
                    }),
                    exe,
                    cmdline: argv,
                    cwd,
                    env_subset: Default::default(),
                    unreadable,
                })
            })
            .collect()
    }

    pub(super) fn scan(
        roots: &[PathBuf],
        linked: &[PathBuf],
        exclude: &[u32],
        workspace_only: bool,
        table: Option<&Path>,
    ) -> i32 {
        if table.is_none() && !cfg!(any(target_os = "linux", windows)) {
            return emit(
                Some("unavailable"),
                json!({ "processes": [], "unreadable": 0, "detail": "process scan is only implemented on Linux and Windows; a person confirms no fgOS process is left" }),
                EXIT_UNAVAILABLE,
            );
        }
        // Inside a PID namespace (a sandbox) every process outside it is
        // invisible: a scan from there could only ever look clean.
        if table.is_none() && cfg!(target_os = "linux") && !fgos_process::facts::pid_ns().is_initial
        {
            return emit(
                Some("unavailable"),
                json!({ "processes": [], "unreadable": 0, "detail": "the scan runs inside a PID namespace that hides the host's processes; run it from the host" }),
                EXIT_UNAVAILABLE,
            );
        }
        let per_root: Vec<(PathBuf, Vec<PathBuf>)> = roots
            .iter()
            .map(|r| (r.clone(), workspace_dirs(r, linked)))
            .collect();
        let filter = ScanFilter {
            env_keys: Vec::new(),
            include_self: false,
        };
        let views = match read_table(table, &filter) {
            Ok(Scan::Views(views)) => views,
            Err(detail) => {
                return emit(
                    Some("unavailable"),
                    json!({ "processes": [], "unreadable": 0, "detail": detail }),
                    EXIT_UNAVAILABLE,
                )
            }
            Ok(Scan::Unsupported) => {
                return emit(
                    Some("unavailable"),
                    json!({ "processes": [], "unreadable": 0, "detail": "process scan unsupported here" }),
                    EXIT_UNAVAILABLE,
                )
            }
        };
        let mut processes = Vec::new();
        let mut unreadable = Vec::new();
        let mut cwds = CwdResolver::new(resolve_recorded, CWD_RESOLVE_WAIT);
        for mut view in views {
            if exclude.contains(&view.pid.0) {
                continue;
            }
            // Resolve the directory once, here, not once per workspace
            // directory; one that does not resolve in time is unreadable.
            let resolved_cwd = view.cwd.as_deref().and_then(|c| cwds.resolve(c));
            let recorded_cwd = view.cwd.clone();
            if recorded_cwd.is_some() && resolved_cwd.is_none() {
                view.cwd = None;
            }
            let argv = view.cmdline.clone().unwrap_or_default();
            // A process belongs to the workspace whose directory it works in
            // or is directed into; a process of another workspace is not ours.
            let hit = per_root.iter().find_map(|(root, dirs)| {
                workspace_hit(
                    view.cmdline.as_deref(),
                    resolved_cwd.as_deref(),
                    dirs,
                    workspace_only,
                )
                .map(|matched| (matched, root.as_path()))
            });
            match hit {
                Some((matched, root)) => {
                    if workspace_only && view.cmdline.is_none() {
                        unreadable.push(unreadable_entry(&view, workspace_only));
                    }
                    processes.push(json!({
                        "pid": view.pid.0,
                        "startTime": view.tuple.as_ref().map(|t| t.start_time.clone()),
                        "cwd": recorded_cwd.as_ref().map(|c| c.to_string_lossy().into_owned()),
                        "cmdline": argv.join(" "),
                        "argv": argv,
                        "matched": matched,
                        "root": root.to_string_lossy(),
                    }));
                }
                None if counts_as_unreadable(&view, workspace_only, maybe_same_user(&view)) => {
                    unreadable.push(unreadable_entry(&view, workspace_only))
                }
                None => {}
            }
        }
        let clean = processes.is_empty() && unreadable.is_empty();
        let mut fields = json!({
            "processes": processes,
            "unreadable": unreadable.len(),
            "unreadableProcesses": unreadable,
        });
        if !unreadable.is_empty() {
            fields["detail"] = json!(format!(
                "{} same-user process(es) could not be read and could be fgOS; see unreadableProcesses for pid, argv and why",
                unreadable.len()
            ));
        }
        emit(
            Some(if clean { "clean" } else { "processes" }),
            fields,
            if clean { EXIT_OK } else { EXIT_NEGATIVE },
        )
    }

    #[cfg(test)]
    mod tests {
        #[cfg(windows)]
        use super::resolve_recorded;
        #[cfg(unix)]
        use super::workspace_argument;
        use super::{could_be_fgos, counts_as_unreadable, unreadable_reason, CwdResolver};
        #[cfg(any(unix, windows))]
        use super::{workspace_dirs, workspace_hit};
        use fgos_process::{facts::ProcView, ProcId};
        #[cfg(any(unix, windows))]
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::Duration;

        fn argv(parts: &[&str]) -> Vec<String> {
            parts.iter().map(|p| p.to_string()).collect()
        }

        #[test]
        fn a_named_process_table_is_read_and_a_bad_one_fails_closed() {
            use super::{counts_as_unreadable, read_table};
            use fgos_process::facts::{Scan, ScanFilter};
            let filter = ScanFilter {
                env_keys: Vec::new(),
                include_self: false,
            };
            let dir = fgos_process::test_support::temp_dir()
                .join(format!("fgos-quiesce-table-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let write = |name: &str, body: &str| {
                let path = dir.join(name);
                std::fs::write(&path, body).unwrap();
                path
            };
            let good = write(
                "good.json",
                r#"[{"pid":7,"startTime":"1","argv":["fgos","x"],"cwd":"/w"},{"pid":9,"unreadable":["cwd"]}]"#,
            );
            match read_table(Some(&good), &filter).unwrap() {
                Scan::Views(views) => {
                    assert_eq!(views.len(), 2);
                    assert_eq!(views[0].pid, ProcId(7));
                    assert_eq!(views[0].cmdline, Some(argv(&["fgos", "x"])));
                    assert_eq!(views[0].cwd, Some(PathBuf::from("/w")));
                    assert_eq!(views[1].cmdline, None);
                    assert_eq!(
                        views[1].unreadable,
                        vec!["cwd".to_string(), "cmdline".to_string(), "exe".to_string()]
                    );
                }
                _ => panic!("a named table yields its own views"),
            }
            assert!(read_table(Some(&dir.join("missing.json")), &filter).is_err());
            let sparse = write(
                "sparse.json",
                r#"[{"pid":5,"argv":["node","bin/fgos.mjs"]}]"#,
            );
            match read_table(Some(&sparse), &filter).unwrap() {
                Scan::Views(views) => {
                    assert_eq!(
                        views[0].unreadable,
                        vec!["cwd".to_string(), "exe".to_string()]
                    );
                    assert!(counts_as_unreadable(&views[0], false, true));
                }
                _ => panic!("a named table yields its own views"),
            }
            for (name, body) in [
                ("notjson.json", "{"),
                ("object.json", "{}"),
                ("nopid.json", r#"[{"argv":[]}]"#),
                ("badargv.json", r#"[{"pid":1,"argv":[1]}]"#),
                ("badunreadable.json", r#"[{"pid":1,"unreadable":"cwd"}]"#),
                ("badunreadableitem.json", r#"[{"pid":1,"unreadable":[1]}]"#),
                ("badcwd.json", r#"[{"pid":1,"cwd":3}]"#),
                ("badexe.json", r#"[{"pid":1,"exe":[]}]"#),
                ("badstart.json", r#"[{"pid":1,"startTime":-1}]"#),
                ("baduid.json", r#"[{"pid":1,"effectiveUid":"0"}]"#),
            ] {
                let path = write(name, body);
                assert!(read_table(Some(&path), &filter).is_err(), "{name}");
            }
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[cfg(unix)]
        #[test]
        fn workspace_membership_uses_execution_roots_not_payload_names() {
            let dirs = vec![PathBuf::from("/workspace")];
            assert!(!workspace_argument(
                &argv(&["/workspace/bin/fgos", "run", "--dir", "/other"]),
                Some(Path::new("/other")),
                &dirs
            ));
            for args in [
                argv(&["fgos", "--dir=/workspace/child"]),
                argv(&["fgos", "--worktree", "/workspace/child"]),
                argv(&["fgos", "--cwd", "child"]),
                argv(&["git", "-C", "/workspace"]),
            ] {
                assert!(workspace_argument(
                    &args,
                    Some(Path::new("/workspace")),
                    &dirs
                ));
            }
            assert!(!workspace_argument(
                &argv(&["fgos", "--dir", "/workspace-other"]),
                None,
                &dirs
            ));
        }

        #[cfg(unix)]
        #[test]
        fn workspace_dirs_are_the_root_and_the_listed_worktrees_only() {
            let base = fgos_process::test_support::temp_dir()
                .join(format!("fgos-quiesce-dirs-{}", std::process::id()));
            let (root, linked) = (base.join("root"), base.join("linked"));
            std::fs::create_dir_all(&root).unwrap();
            std::fs::create_dir_all(&linked).unwrap();
            let canonical = |p: &Path| p.canonicalize().unwrap();
            assert_eq!(
                workspace_dirs(&root, &[]),
                vec![canonical(&root)],
                "nothing is listed for the caller"
            );
            assert_eq!(
                workspace_dirs(&root, &[linked.clone(), root.clone(), base.join("gone")]),
                vec![canonical(&root), canonical(&linked), base.join("gone")],
                "duplicates collapse and a vanished directory is kept as given"
            );
            std::fs::remove_dir_all(&base).unwrap();
        }

        #[cfg(unix)]
        #[test]
        fn a_cwd_in_the_workspace_counts_only_for_a_process_that_could_be_fgos() {
            let dirs = vec![PathBuf::from("/workspace")];
            let cwd = Some(Path::new("/workspace/sub"));
            let hit =
                |parts: &[&str], only: bool| workspace_hit(Some(&argv(parts)), cwd, &dirs, only);
            assert_eq!(
                hit(&["/usr/bin/zsh"], false),
                None,
                "an idle shell is not a writer"
            );
            assert_eq!(
                hit(&["claude"], false),
                None,
                "an agent session is not a writer"
            );
            assert_eq!(hit(&["node", "bin/fgos.mjs", "run"], false), Some("cwd"));
            assert_eq!(hit(&["fgos", "run", "x"], false), Some("cwd"));
            assert_eq!(
                hit(&["/usr/bin/zsh"], true),
                Some("cwd"),
                "workspace-only leaves the filtering to the caller"
            );
            assert_eq!(
                workspace_hit(None, cwd, &dirs, false),
                Some("cwd"),
                "an unreadable argv still counts"
            );
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["/usr/bin/zsh"])),
                    Some(Path::new("/elsewhere")),
                    &dirs,
                    false
                ),
                None
            );
            let elsewhere = Some(Path::new("/elsewhere"));
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["fgos", "run", "do /workspace/x", "/workspace/y"])),
                    elsewhere,
                    &dirs,
                    false
                ),
                None,
                "a prompt or positional path is text, not a root"
            );
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["fgos", "run", "--worktree", "/workspace/y"])),
                    elsewhere,
                    &dirs,
                    false
                ),
                Some("cmdline"),
                "a typed root counts"
            );
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["git", "-C", "/workspace"])),
                    elsewhere,
                    &dirs,
                    false
                ),
                None,
                "git is not fgOS outside workspace-only mode"
            );
        }

        #[cfg(windows)]
        #[test]
        fn a_recorded_windows_directory_matches_the_canonical_workspace_in_any_spelling() {
            let base = fgos_process::test_support::temp_dir()
                .join(format!("fgos-quiesce-win-{}", std::process::id()));
            let root = base.join("root");
            std::fs::create_dir_all(root.join("sub")).unwrap();
            let dirs = workspace_dirs(&root, &[]);
            let plain = |p: &Path| fgos_process::path::plain_path(&p.canonicalize().unwrap());
            let inside = plain(&root.join("sub"));
            let shouting = PathBuf::from(inside.to_string_lossy().to_uppercase());
            let outside = plain(&base);
            for cwd in [&inside, &shouting] {
                assert_eq!(
                    workspace_hit(
                        Some(&argv(&["C:\\tools\\FGOS.EXE", "run"])),
                        Some(cwd),
                        &dirs,
                        false
                    ),
                    Some("cwd")
                );
                assert_eq!(
                    workspace_hit(
                        Some(&argv(&["node.exe", "bin\\fgos.mjs"])),
                        Some(cwd),
                        &dirs,
                        false
                    ),
                    Some("cwd")
                );
                assert_eq!(
                    workspace_hit(Some(&argv(&["cmd.exe"])), Some(cwd), &dirs, false),
                    None,
                    "an idle shell is not a writer"
                );
            }
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["fgos.exe", "run"])),
                    Some(&outside),
                    &dirs,
                    false
                ),
                None
            );
            let dir_arg = inside.to_string_lossy().into_owned();
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["fgos.exe", "run", "--dir", &dir_arg])),
                    Some(&outside),
                    &dirs,
                    false
                ),
                Some("cmdline")
            );
            std::fs::remove_dir_all(&base).unwrap();
        }

        #[cfg(windows)]
        #[test]
        fn a_windows_short_name_directory_matches_the_workspace_by_its_long_name() {
            use std::os::windows::ffi::{OsStrExt, OsStringExt};
            extern "system" {
                fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
            }
            let base = fgos_process::test_support::temp_dir()
                .join(format!("fgos-quiesce-short-{}", std::process::id()));
            let root = base.join("a workspace with a long name");
            std::fs::create_dir_all(&root).unwrap();
            let dirs = workspace_dirs(&root, &[]);
            let wide: Vec<u16> = root.as_os_str().encode_wide().chain([0]).collect();
            let mut buffer = vec![0u16; 4096];
            // SAFETY: a NUL-terminated input and a writable buffer of the stated size.
            let len = unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), 4096) };
            // A volume without short names answers the long name; the case still holds.
            let short = if len == 0 || len as usize >= buffer.len() {
                root.clone()
            } else {
                PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len as usize]))
            };
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["node.exe", "fgos.mjs"])),
                    CwdResolver::new(resolve_recorded, Duration::from_secs(5))
                        .resolve(&short)
                        .as_deref(),
                    &dirs,
                    true
                ),
                Some("cwd")
            );
            let dir_arg = short.to_string_lossy().into_owned();
            assert_eq!(
                workspace_hit(
                    Some(&argv(&["node.exe", "fgos.mjs", "--dir", &dir_arg])),
                    Some(&base),
                    &dirs,
                    true
                ),
                Some("cmdline")
            );
            std::fs::remove_dir_all(&base).unwrap();
        }

        static CANONICALIZATIONS: AtomicUsize = AtomicUsize::new(0);

        fn counted(path: &Path) -> std::io::Result<PathBuf> {
            CANONICALIZATIONS.fetch_add(1, Ordering::SeqCst);
            Ok(path.to_path_buf())
        }

        #[cfg(windows)]
        fn hangs(_: &Path) -> std::io::Result<PathBuf> {
            std::thread::sleep(Duration::from_secs(30));
            Ok(PathBuf::new())
        }

        #[test]
        fn a_scan_resolves_each_process_directory_once_however_often_it_is_asked() {
            let mut cwds = CwdResolver::new(counted, Duration::from_secs(5));
            for _ in 0..5 {
                assert!(cwds.resolve(Path::new("/one")).is_some());
                assert!(cwds.resolve(Path::new("/two")).is_some());
            }
            assert_eq!(CANONICALIZATIONS.load(Ordering::SeqCst), 2);
        }

        #[cfg(windows)]
        #[test]
        fn a_directory_that_does_not_resolve_in_time_is_unreadable_and_asked_no_more() {
            let mut cwds = CwdResolver::new(hangs, Duration::from_millis(50));
            let started = std::time::Instant::now();
            assert_eq!(cwds.resolve(Path::new("/hung")), None);
            assert_eq!(cwds.resolve(Path::new("/hung")), None);
            assert!(started.elapsed() < Duration::from_secs(5));
        }

        fn view(cwd: Option<&str>, argv: Option<&[&str]>, unreadable: &[&str]) -> ProcView {
            ProcView {
                effective_uid: None,
                pid: ProcId(4242),
                tuple: None,
                exe: None,
                cmdline: argv.map(|a| a.iter().map(|s| s.to_string()).collect()),
                cwd: cwd.map(std::path::PathBuf::from),
                env_subset: Default::default(),
                unreadable: unreadable.iter().map(|s| s.to_string()).collect(),
            }
        }

        #[test]
        fn a_workspace_scan_counts_a_process_whose_cwd_is_hidden_when_it_could_be_fgos() {
            let hidden = ["cwd: access denied"];
            let fgos = view(None, Some(&["fgos", "run", "x"]), &hidden);
            let node = view(None, Some(&["node", "bin/fgos.mjs"]), &hidden);
            let other = view(None, Some(&["svchost.exe", "-k", "x"]), &hidden);
            let blind = view(None, None, &["cwd: denied", "cmdline: denied"]);
            for only in [true, false] {
                assert!(
                    counts_as_unreadable(&fgos, only, true),
                    "fgos argv, only={only}"
                );
                assert!(
                    counts_as_unreadable(&node, only, true),
                    "node argv, only={only}"
                );
                assert!(
                    counts_as_unreadable(&blind, only, true),
                    "no argv, only={only}"
                );
                assert!(
                    !counts_as_unreadable(&other, only, true),
                    "unrelated argv, only={only}"
                );
                assert!(
                    !counts_as_unreadable(&fgos, only, false),
                    "another user, only={only}"
                );
            }
        }

        #[test]
        fn a_workspace_scan_ignores_a_readable_cwd_outside_the_workspace() {
            let elsewhere = view(
                Some("/elsewhere"),
                Some(&["fgos", "run"]),
                &["environ: denied"],
            );
            assert!(!counts_as_unreadable(&elsewhere, true, true));
            assert!(counts_as_unreadable(&elsewhere, false, true));
        }

        #[test]
        fn an_unreadable_process_counts_only_when_its_argv_could_be_fgos() {
            assert!(could_be_fgos(None, None), "no argv at all says nothing");
            assert!(could_be_fgos(Some(&argv(&["node", "bin/fgos.mjs"])), None));
            assert!(could_be_fgos(
                Some(&argv(&["/usr/bin/node", "--test", "x.mjs"])),
                None
            ));
            assert!(could_be_fgos(
                Some(&argv(&["/opt/fgos/bin/fgos", "run"])),
                None
            ));
            assert!(could_be_fgos(Some(&argv(&["fgos-gateway"])), None));
            assert!(could_be_fgos(Some(&argv(&["nodejs"])), None));
            assert!(could_be_fgos(
                Some(&argv(&["/usr/bin/node20", "x.mjs"])),
                None
            ));
            assert!(could_be_fgos(Some(&argv(&["node-22"])), None));
            assert!(could_be_fgos(Some(&argv(&["bun", "run"])), None));
            assert!(could_be_fgos(Some(&argv(&["deno", "run"])), None));
            assert!(
                !could_be_fgos(Some(&argv(&["nodemon"])), None),
                "a name that only starts with node is something else"
            );
            assert!(
                !could_be_fgos(Some(&argv(&["(sd-pam)"])), None),
                "systemd's session helper"
            );
            assert!(
                !could_be_fgos(Some(&argv(&[])), None),
                "a zombie or kernel thread has an empty argv"
            );
        }

        #[test]
        fn a_live_same_user_process_with_an_empty_argv_counts_as_unreadable() {
            let live = |image: Option<&str>| {
                let mut v = view(Some("/elsewhere"), Some(&[]), &[]);
                v.exe = image.map(std::path::PathBuf::from);
                v
            };
            for only in [true, false] {
                let started = live(Some("/usr/bin/sleep"));
                assert!(
                    counts_as_unreadable(&started, only, true),
                    "empty argv with a readable image is not 'not fgOS', only={only}"
                );
                assert!(
                    !counts_as_unreadable(&started, only, false),
                    "another user's process is not counted, only={only}"
                );
                assert!(
                    !counts_as_unreadable(&live(None), only, true),
                    "a zombie has no image and an empty argv, only={only}"
                );
            }
            assert!(unreadable_reason(&live(Some("/x")), false).contains("argv empty"));
        }

        #[test]
        fn an_unreadable_argv_is_judged_by_the_image_name_and_counts_only_when_nothing_rules_out_fgos(
        ) {
            let blind = |image: Option<&str>| {
                let mut v = view(None, None, &["stat: access denied"]);
                v.exe = image.map(std::path::PathBuf::from);
                v
            };
            for only in [true, false] {
                for image in [
                    "System",
                    "Registry",
                    "Memory Compression",
                    "svchost.exe",
                    "explorer.exe",
                ] {
                    assert!(
                        !counts_as_unreadable(&blind(Some(image)), only, true),
                        "{image} with an unreadable user and argv is not fgOS"
                    );
                }
                for image in [
                    "node.exe",
                    "NODE.EXE",
                    "fgos.exe",
                    "fgos-gateway.exe",
                    "bun.exe",
                ] {
                    assert!(
                        counts_as_unreadable(&blind(Some(image)), only, true),
                        "{image} could be fgOS and still counts"
                    );
                }
                assert!(
                    counts_as_unreadable(&blind(None), only, true),
                    "no argv and no image name stays fail closed"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Flags, ROUTE_FLAGS};
    use fgos_host_runtime::cli_args::parse_args_repeating;
    use std::ffi::OsString;

    fn parse(parts: &[&str], takes_value: &[&str], switches: &[&str]) -> Result<Flags, String> {
        let args: Vec<OsString> = parts.iter().map(OsString::from).collect();
        let parsed = parse_args_repeating(&args, &ROUTE_FLAGS).map_err(|err| err.to_string())?;
        Flags::parse(&parsed, takes_value, switches)
    }

    #[test]
    fn route_argv_edges_are_refused_by_name() {
        let takes_value = ["--root"];
        let switches = ["--workspace-only"];
        let refused = |parts: &[&str]| parse(parts, &takes_value, &switches).err();
        // A value that starts with `--` is the next flag, so the value flag has none.
        assert_eq!(
            refused(&["--root", "--workspace-only"]).as_deref(),
            Some("--root needs a value")
        );
        // A switch takes no value: the bare word after it is named.
        assert_eq!(
            refused(&["--workspace-only", "junk"]).as_deref(),
            Some("unknown argument junk")
        );
        // A value flag given twice parses, and reading it as one value refuses.
        let twice = parse(&["--root", "/a", "--root", "/b"], &takes_value, &switches)
            .expect("both uses are kept");
        assert_eq!(
            twice.one("--root").err().as_deref(),
            Some("--root given more than once")
        );
        // A repeated switch keeps every use, so the stray word between them is still refused.
        assert_eq!(
            refused(&["--workspace-only", "junk", "--workspace-only"]).as_deref(),
            Some("unknown argument junk")
        );
    }
}
