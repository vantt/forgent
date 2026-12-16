//! The verify command of a unit run, run as a borrower of the custody the run holds over its worktree
//! (`runVerify`, (retired Node module `src/runner/execution/custody-door.mjs`; last at `85760c6f2`), over `runCommand`, `src/runner/goal-check.mjs:51`).
//! The verdict is the engine's ([`classify`]); this module only runs the command: through the holder-lock borrow
//! when the run holds custody, through the engine's bounded shell otherwise.

use std::path::Path;
use std::time::{Duration, Instant};

use fgos_execution_engine::unit_run::verify::{classify, run_verify, Ran, Verified};
use fgos_holder_lock::Handle;

/// The most output a verify command keeps (`maxBuffer`, 10 MiB).
const MAX_OUTPUT_BYTES: usize = 10 * 1024 * 1024;

/// How long a verify with no timeout may run: Node set no timer at all; a bound this far out only keeps the
/// deadline arithmetic finite.
const NO_TIMEOUT: Duration = Duration::from_secs(7 * 24 * 3600);

/// Run `command` in `cwd`, bounded by `timeout_ms`, as a borrower of `custody` when given, and classify it: exit 0
/// is a pass, any other exit findings, a timeout or a command that could not run reaches no verdict.
pub fn verify(
    command: &str,
    cwd: &Path,
    timeout_ms: Option<u64>,
    custody: Option<&Handle>,
) -> Verified {
    let timeout = timeout_ms.map_or(NO_TIMEOUT, Duration::from_millis);
    let Some(custody) = custody else {
        return run_verify(command, cwd, timeout);
    };
    let started = Instant::now();
    let ran = borrowed(command, cwd, timeout, custody);
    classify(
        &ran,
        timeout_ms,
        u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
    )
}

fn borrowed(command: &str, cwd: &Path, timeout: Duration, custody: &Handle) -> Ran {
    use fgos_holder_lock::{run_borrowed_io, BorrowError, BorrowIo, BorrowSpec, BorrowStdio};
    // The platform shell the engine's bounded shell uses for the same command. The borrow keeps the whole
    // environment and cannot drop a variable, so the shell drops the parent ticket's progress path itself: a nested
    // `fgos` verb the command runs must not write the progress of the ticket that started this run.
    let progress = fgos_run_supervisor::head_request_names::HEAD_TICKET_PROGRESS_ENV;
    #[cfg(windows)]
    let argv = vec![
        "cmd".into(),
        "/C".into(),
        format!("set {progress}=& {command}"),
    ];
    #[cfg(not(windows))]
    let argv = vec![
        "sh".into(),
        "-c".into(),
        format!("unset {progress}; {command}"),
    ];
    let spec = BorrowSpec {
        argv,
        cwd: Some(cwd.to_path_buf()),
        env: Default::default(),
        clear_env: false,
        stdio: BorrowStdio::Null,
    };
    let io = BorrowIo {
        stdin: Vec::new(),
        stdout_limit: MAX_OUTPUT_BYTES,
        stderr_limit: MAX_OUTPUT_BYTES,
        deadline: Instant::now()
            .checked_add(timeout)
            .unwrap_or_else(Instant::now),
    };
    let helper = match fgos_holder_lock::HelperExe::current() {
        Ok(helper) => helper,
        Err(error) => {
            return Ran {
                passed: false,
                status: None,
                timed_out: false,
                output: error.to_string(),
            }
        }
    };
    match run_borrowed_io(custody, &spec, &io, &helper) {
        Ok(done) => {
            let output = format!(
                "{}{}",
                String::from_utf8_lossy(&done.stdout),
                String::from_utf8_lossy(&done.stderr)
            );
            Ran {
                passed: done.outcome.exit == Some(0),
                status: done.outcome.exit,
                timed_out: false,
                output,
            }
        }
        // What the command wrote before the deadline ended it is kept, as Node's `runCommand` keeps it.
        Err(BorrowError::Deadline { stdout, stderr, .. }) => Ran {
            passed: false,
            status: None,
            timed_out: true,
            output: format!(
                "{}{}",
                String::from_utf8_lossy(&stdout),
                String::from_utf8_lossy(&stderr)
            ),
        },
        // A custody that cannot be proven alone again after the run is an authority failure: it proved nothing.
        Err(other) => Ran {
            passed: false,
            status: None,
            timed_out: false,
            output: other.to_string(),
        },
    }
}
