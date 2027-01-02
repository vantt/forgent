//! What every `fgos internal <route>` of this crate shares: the exit codes of
//! `internal-route.run-supervisor.v1.json`, flag parsing and machine output.

use fgos_host_runtime::cli_args::{parse_args, FlagScalar, FlagValue};
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

pub const EXIT_USAGE: i32 = 2;
pub const EXIT_VERSION_MISMATCH: i32 = 3;
pub const EXIT_ENVELOPE_INVALID: i32 = 65;
pub const EXIT_INTERNAL: i32 = 70;
/// `supervise` refused because the attempt was already handed to a supervisor.
pub const EXIT_ATTEMPT_BOUND: i32 = 71;

/// Why a port of [`WritePublisher`] could not answer: the code it names itself (a land refusal keeps its own name) and
/// one line of detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishRefusal {
    pub code: String,
    pub detail: String,
}

/// Why [`WritePublisher::catch_up`] left the main checkout where it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatchUpRefusal {
    /// The checked-out branch has commits its remote lacks (an earlier publish committed but could not push); the
    /// detail names both tips.
    BranchAhead(String),
    /// The catch-up stayed Busy (Git's retryable class: a live writer's operation pending, a lock held) through the
    /// publisher's retries; `code` is the last refusal's own code. Nothing was written; the write may be retried later.
    Busy { code: String, detail: String },
    /// Any other refusal of the land's catch-up, by its own name.
    Refused(PublishRefusal),
}

/// Why no head may write a path, as the host says it: the reply's own code and the detail that says what to do
/// instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRefusal {
    pub code: &'static str,
    pub detail: String,
}

/// The host's question of [`WritePublisher::refuses_write`].
pub type RefusesWriteFn = dyn Fn(&Path, &str) -> Option<PathRefusal> + Send + Sync;
type CatchUpFn = dyn Fn(&Path, &str) -> Result<(), CatchUpRefusal> + Send + Sync;
type PathCleanFn = dyn Fn(&Path, &str) -> Result<bool, PublishRefusal> + Send + Sync;
type PathOidFn = dyn Fn(&Path, &str) -> Result<String, PublishRefusal> + Send + Sync;
type PublishFn = dyn Fn(&Path, &str, &str, &str) -> Result<String, PublishRefusal> + Send + Sync;
type SaveFn = dyn Fn(&Path, &[String], &str, &SaveBy<'_>) -> Result<serde_json::Value, PublishRefusal>
    + Send
    + Sync;

/// Who a `session save` commits for.
pub struct SaveBy<'a> {
    pub writer: &'a str,
    /// The head's role.
    pub role: &'a str,
    /// The head's writes when its working checkout is its session's own worktree, whose branch the save keeps
    /// current; `None` for a head that only writes a worktree.
    pub session_writes: Option<&'a [String]>,
}

/// The port a head's `session write` is published through, filled by the composition root (`apps/fgos`) with the
/// paths land and handed to [`main`] as a parameter. This crate commits, fetches and pushes nothing itself.
/// - `refuses_write(root, path)`: whether the host lets no head write the plain relative `path`, and why. Asked before
///   the head's grant, so every head gets the same answer.
/// - `catch_up(root, writer)`: fast-forward the main checkout of `root` to its remote tip, before anything is written.
/// - `path_clean(root, path)`: `path` has no uncommitted change in that main checkout.
/// - `path_oid(root, path)`: the git blob id of the content `path` has in that main checkout, read through the Git port.
/// - `publish(root, path, role, writer)`: commit only `path`, push without force, return the commit.
/// - `save(checkout, paths, message, by)`: commit exactly `paths` on the checked-out branch of `checkout` (which must
///   be a linked worktree) with `message`, keep a session worktree's branch current, and return the reply data:
///   `{commit, paths}`, with `merged` for a merge the save concluded and `refresh` for what the trunk came to.
#[derive(Clone)]
pub struct WritePublisher {
    pub refuses_write: Arc<RefusesWriteFn>,
    pub catch_up: Arc<CatchUpFn>,
    pub path_clean: Arc<PathCleanFn>,
    pub path_oid: Arc<PathOidFn>,
    pub publish: Arc<PublishFn>,
    pub save: Arc<SaveFn>,
    /// The records of green `release check` runs a head's check reuses and writes.
    pub check_records: Arc<dyn CheckRecords>,
}

/// The records of green `release check` runs, filled by the composition root (it owns the Store): the
/// original run of exactly `(inputs, checks, env)`; the `tip` argument carries the inputs as its machine and instant, or the write of such a record.
pub trait CheckRecords: Send + Sync {
    fn find(&self, root: &Path, tip: &str, checks: &str, env: &str) -> Option<(String, String)>;
    fn record(&self, root: &Path, tip: &str, checks: &str, env: &str);
}

/// The records of a composition that keeps none: nothing is found and nothing is written.
pub struct NoCheckRecords;

impl CheckRecords for NoCheckRecords {
    fn find(&self, _: &Path, _: &str, _: &str, _: &str) -> Option<(String, String)> {
        None
    }
    fn record(&self, _: &Path, _: &str, _: &str, _: &str) {}
}

/// The port the `attempt-step` route runs a step of a verified attempt through, filled by the composition root
/// (`apps/fgos`) with the Execution engine's post-receipt steps and handed to [`main`] as a parameter:
/// `(step_id, run_dir)` prints the step's one result line and returns its exit code. This crate runs no step
/// itself and depends on no engine.
pub type StepRunner = dyn Fn(&str, &Path) -> i32;

/// Why argv was refused; `exit_code` says which code the route ends with.
#[derive(Debug, PartialEq, Eq)]
pub enum ArgsError {
    Usage(String),
    VersionMismatch,
}

/// Flags of one route: `--name value` pairs after the positionals. Every
/// route requires `--protocol 1`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub positional: Vec<String>,
    values: Vec<(String, String)>,
}

impl Flags {
    pub fn parse(args: &[String], allowed: &[&str], positional: usize) -> Result<Flags, ArgsError> {
        Self::parse_with_switches(args, allowed, &[], positional)
    }

    /// [`Flags::parse`] where the names in `switches` take no value; `get`
    /// returns `"true"` for a switch that was given.
    pub fn parse_with_switches(
        args: &[String],
        allowed: &[&str],
        switches: &[&str],
        positional: usize,
    ) -> Result<Flags, ArgsError> {
        let tokens: Vec<OsString> = args.iter().map(OsString::from).collect();
        let parsed = parse_args(&tokens).map_err(|err| ArgsError::Usage(err.to_string()))?;
        let mut flags = Flags {
            positional: parsed.positional,
            values: Vec::new(),
        };
        for (name, value) in parsed.flags {
            let scalar = match value {
                FlagValue::One(scalar) => scalar,
                FlagValue::Many(mut all) => all.pop().unwrap_or(FlagScalar::Bool),
            };
            if switches.contains(&name.as_str()) {
                flags.values.push((name, "true".to_string()));
                // The shared reader hands a switch the next bare token as its value; that token is a positional.
                if let FlagScalar::Str(token) = scalar {
                    flags.positional.push(token);
                }
                continue;
            }
            if name != "protocol" && !allowed.contains(&name.as_str()) {
                return Err(ArgsError::Usage(format!("unknown flag --{name}")));
            }
            match scalar {
                FlagScalar::Str(text) => flags.values.push((name, text)),
                FlagScalar::Bool => {
                    return Err(ArgsError::Usage(format!("--{name} needs a value")));
                }
            }
        }
        if let Some(extra) = flags.positional.get(positional) {
            return Err(ArgsError::Usage(format!("unexpected argument {extra}")));
        }
        if flags.get("protocol") != Some("1") {
            return Err(ArgsError::VersionMismatch);
        }
        Ok(flags)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn require(&self, name: &str) -> Result<&str, ArgsError> {
        self.get(name)
            .ok_or_else(|| ArgsError::Usage(format!("--{name} is required")))
    }
}

/// The exit code of an argv refusal, after printing its output.
pub fn refuse(route: &str, err: ArgsError) -> i32 {
    match err {
        ArgsError::Usage(why) => {
            let _ = writeln!(std::io::stderr(), "fgos internal {route}: usage: {why}");
            EXIT_USAGE
        }
        ArgsError::VersionMismatch => {
            report(route, "host-version-mismatch", "--protocol 1 is required");
            EXIT_VERSION_MISMATCH
        }
    }
}

/// One JSON object on stdout, one line of free text on stderr. A closed
/// stdout or stderr must not turn the named exit code into a panic.
pub fn report(route: &str, code: &str, why: &str) {
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        serde_json::json!({"v": 1, "protocol": 1, "result": "error", "code": code})
    );
    let _ = writeln!(std::io::stderr(), "fgos internal {route}: {code}: {why}");
}

/// A successful result line: `{"v":1,"protocol":1,...fields}`.
pub fn emit(fields: serde_json::Value) {
    let mut line = serde_json::json!({"v": 1, "protocol": 1});
    if let (Some(base), Some(extra)) = (line.as_object_mut(), fields.as_object()) {
        base.extend(extra.clone());
    }
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// `--probe`: answer that this host binary serves `route` at protocol 1 and
/// name the containment driver it would run here, then do nothing else. Doctor
/// uses it to learn what the installed host can do without starting an attempt.
fn probe(route: &str, args: &[String]) -> i32 {
    if let Err(err) = Flags::parse_with_switches(args, &[], &["probe"], 0) {
        return refuse(route, err);
    }
    let containment = match fgos_process::containment::select(
        &fgos_process::containment::SelectEnv::default(),
    ) {
        Ok(driver) => {
            let guarantee = driver.guarantee();
            let level = match guarantee.level {
                fgos_process::containment::GuaranteeLevel::Kernel => "kernel",
                fgos_process::containment::GuaranteeLevel::BestEffort => "best-effort",
                fgos_process::containment::GuaranteeLevel::Unsupported => "unsupported",
            };
            let mut obj = serde_json::json!({"driver": guarantee.driver, "level": level, "escapes": guarantee.escapes});
            if let Some(reason) = guarantee.selected_because {
                obj["selectedBecause"] = serde_json::json!(reason);
            }
            obj
        }
        Err(err) => {
            serde_json::json!({"driver": null, "level": "unsupported", "escapes": [], "error": err.name()})
        }
    };
    emit(serde_json::json!({"result": "ok", "route": route, "containment": containment}));
    0
}

/// Dispatch `fgos internal <route> ...` for the routes this crate owns; `publisher` is the port a supervised head's
/// `session write` is published through, `steps` the one `attempt-step` runs a step through. `None`: the route is
/// not one of ours.
pub fn main(
    route: &str,
    args: &[String],
    publisher: &WritePublisher,
    steps: &StepRunner,
) -> Option<i32> {
    if !matches!(route, "supervise" | "gate" | "adopt" | "attempt-step") {
        return None;
    }
    if args.iter().any(|arg| arg == "--probe") {
        return Some(probe(route, args));
    }
    Some(match route {
        "supervise" => crate::supervise::run(args, publisher),
        "gate" => crate::gate::run(args),
        "adopt" => crate::adopt::run(args),
        _ => crate::attempt_step::run(args, steps),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn probe_needs_protocol_one() {
        assert_eq!(
            probe("supervise", &argv(&["--probe"])),
            EXIT_VERSION_MISMATCH
        );
        assert_eq!(
            probe("supervise", &argv(&["--probe", "--protocol", "1"])),
            0
        );
    }

    #[test]
    fn probe_refuses_a_stray_flag() {
        assert_eq!(
            probe(
                "adopt",
                &argv(&["--probe", "--protocol", "1", "--nope", "x"])
            ),
            EXIT_USAGE
        );
    }

    #[test]
    fn other_routes_are_not_ours() {
        let unused = PublishRefusal {
            code: "unused".into(),
            detail: String::new(),
        };
        let publisher = WritePublisher {
            refuses_write: Arc::new(|_, _| None),
            catch_up: Arc::new({
                let unused = unused.clone();
                move |_, _| Err(CatchUpRefusal::Refused(unused.clone()))
            }),
            path_clean: Arc::new({
                let unused = unused.clone();
                move |_, _| Err(unused.clone())
            }),
            path_oid: Arc::new({
                let unused = unused.clone();
                move |_, _| Err(unused.clone())
            }),
            publish: Arc::new({
                let unused = unused.clone();
                move |_, _, _, _| Err(unused.clone())
            }),
            save: Arc::new(move |_, _, _, _| Err(unused.clone())),
            check_records: Arc::new(NoCheckRecords),
        };
        assert_eq!(
            main("lock-fd", &argv(&["--probe"]), &publisher, &|_, _| {
                EXIT_INTERNAL
            }),
            None
        );
    }
}
