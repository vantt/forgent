//! The keeper's addon step, a row of the disk sweep's list: in the fgOS source checkout, a missing or stale staged
//! Git addon is rebuilt by `scripts/git-addon.mjs --if-stale`, started detached so the keeper's lock is not held.
//! The script decides what is stale; this step keeps one record, `keeper/addon-build.json` (source digest, process,
//! attempts), so that one build runs at a time and sources that failed to build are not built again.
use fgos_supervision::keep::Kept;
use std::cell::RefCell;
use std::path::Path;

/// Off unix there is no detached start, so the step does nothing.
#[cfg(not(unix))]
pub(super) fn addon(_: &Path, _: &RefCell<Vec<Kept>>) -> Result<(), String> {
    Ok(())
}

#[cfg(unix)]
pub(super) use unix::addon;

#[cfg(unix)]
mod unix {
    use super::super::{below_disk_floor_by, read_json, state_dir, write_json};
    use super::*;
    use fgos_process::facts::{identity_of_child, judge_here, Record, Verdict};
    use fgos_process::spawn::{resolve_program, run_bounded_command, Outcome};
    use serde_json::{json, Value};
    use std::ffi::OsString;
    use std::process::Command;
    use std::time::Duration;

    const SCRIPT: &str = "scripts/git-addon.mjs";
    /// A script without this line takes no flags: it would ignore them and build in the foreground.
    const MARKER: &str = "fgos:git-addon-flags";
    const RECORD: &str = "addon-build.json";
    /// What the last line of a build's log starts with; a log without it was interrupted.
    const ENDED: &str = "git-addon: if-stale ended ";
    /// `--check` answers in under a second; a hung one must not keep the keeper's lock.
    const CHECK_TIMEOUT: Duration = Duration::from_secs(60);
    /// One build, and one more when the first was interrupted.
    const ATTEMPTS: u64 = 2;

    enum Ending {
        Built,
        Failed,
        Interrupted,
    }

    pub(in super::super) fn addon(main: &Path, kept: &RefCell<Vec<Kept>>) -> Result<(), String> {
        if fgos_git::main_checkout_root(main).ok().flatten().is_none()
            || !fgos_distribution::launcher::source_checkout(main)
            || !std::fs::read_to_string(main.join(SCRIPT)).is_ok_and(|text| text.contains(MARKER))
        {
            return Ok(());
        }
        let path = std::env::var("PATH").unwrap_or_default();
        let node = resolve_program("node", &path, "", false).ok_or("node-unavailable")?;
        let Some(digest) = stale_digest(&node, main)? else {
            return Ok(());
        };
        let dir = state_dir(main, "keeper");
        let record = read_json(&dir.join(RECORD)).unwrap_or(Value::Null);
        // An unknown verdict is not alive.
        if record["process"].is_object()
            && judge_here(&Record::from_json(&record["process"])) == Verdict::Alive
        {
            return Ok(());
        }
        // The build writes where a start does; a full worktree elsewhere never holds it.
        if below_disk_floor_by(
            main,
            &fgos_run_supervisor::controller::launch::start_write_dirs(main),
            &fgos_process::facts::volume_of,
        ) {
            kept.borrow_mut().push(Kept {
                subject: "git-addon".to_owned(),
                code: "disk-floor".to_owned(),
            });
            return Ok(());
        }
        let short = &digest[..12];
        let log = dir.join(format!("addon-build-{short}.log"));
        let mut attempts = 1;
        if record["digest"] == digest.as_str() {
            let spent = record["attempts"].as_u64().unwrap_or(1);
            match ending(&log, &digest) {
                // Built once and stale again: the stage was damaged or removed since.
                Ending::Built => {}
                Ending::Interrupted if spent < ATTEMPTS => attempts = spent + 1,
                Ending::Interrupted | Ending::Failed => {
                    return Err(format!("build-failed-{short}: {}", log.display()));
                }
            }
        }
        start(&node, main, &log, &digest, attempts)
    }

    /// The digest of the sources whose stage `--check` calls missing or stale, or `None` for a fresh stage.
    fn stale_digest(node: &Path, main: &Path) -> Result<Option<String>, String> {
        let mut check = Command::new(node);
        check.args([SCRIPT, "--check"]).current_dir(main);
        let output = match run_bounded_command(check, None, CHECK_TIMEOUT, |_| ())
            .map_err(|e| format!("check-failed: {e}"))?
        {
            Outcome::Exited(output) => output,
            Outcome::TimedOut { .. } => return Err("check-timed-out".to_owned()),
        };
        let failed = || {
            let said = String::from_utf8_lossy(&output.stderr);
            let why = said.lines().find(|l| l.contains("Error")).unwrap_or("");
            format!("check-failed: {} {why}", output.status)
        };
        match output.status.code() {
            Some(0) => Ok(None),
            Some(3) => String::from_utf8_lossy(&output.stdout)
                .lines()
                .find_map(|line| line.strip_prefix("digest: "))
                .filter(|d| d.len() >= 12 && d.bytes().all(|b| b.is_ascii_hexdigit()))
                .map(|d| Some(d.to_owned()))
                .ok_or_else(failed),
            _ => Err(failed()),
        }
    }

    /// How the build of `digest` that wrote `log` ended. An end line about other sources says nothing about these.
    fn ending(log: &Path, digest: &str) -> Ending {
        let bytes = std::fs::read(log).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let mut words = text
            .lines()
            .rfind(|line| !line.trim().is_empty())
            .and_then(|line| line.strip_prefix(ENDED))
            .unwrap_or_default()
            .split_whitespace();
        let outcome = words.next();
        if words.next().map(|d| d.trim_end_matches(':')) != Some(digest) {
            return Ending::Interrupted;
        }
        match outcome {
            Some("built" | "fresh") => Ending::Built,
            Some("failed") => Ending::Failed,
            _ => Ending::Interrupted,
        }
    }

    fn start(
        node: &Path,
        main: &Path,
        log: &Path,
        digest: &str,
        attempts: u64,
    ) -> Result<(), String> {
        let dir = state_dir(main, "keeper");
        let unwritable = |e: String| format!("record-unwritable: {e}");
        // The end line of an earlier attempt must not answer for this one.
        match std::fs::remove_file(log) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("log-unwritable: {e}"));
            }
            _ => {}
        }
        // Written before the start, so a state directory that takes no record starts no build.
        let mut record = json!({ "digest": digest, "attempts": attempts });
        write_json(&dir, RECORD, &record).map_err(unwritable)?;
        let argv: Vec<OsString> = vec![node.into(), SCRIPT.into(), "--if-stale".into()];
        let pid = fgos_process::mapped::spawn_detached(&argv, main, &[], &[], Some(log))
            .map_err(|e| format!("start-failed: {e}"))?;
        record["process"] = identity_of_child(fgos_process::ProcId(pid))
            .map_or(Value::Null, |tuple| tuple.to_record().to_json());
        write_json(&dir, RECORD, &record).map_err(unwritable)
    }
}
