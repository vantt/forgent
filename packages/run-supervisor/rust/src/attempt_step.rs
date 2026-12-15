//! Route `fgos internal attempt-step <stepId> --protocol 1 --run-dir <attemptDir>`:
//! the host half of a post-receipt step. It verifies the envelope of the
//! attempt (digest, that it names this host binary, that it lists the step) and
//! hands the step to the [`StepRunner`] the composition root fills with the
//! Execution engine's steps; the runner prints the step's one result line and
//! its exit code is this route's. This crate runs no step itself.

use std::path::{Path, PathBuf};

use crate::envelope;
use crate::route::{
    refuse, report, Flags, StepRunner, EXIT_ENVELOPE_INVALID, EXIT_VERSION_MISMATCH,
};

pub fn run(args: &[String], steps: &StepRunner) -> i32 {
    let flags = match Flags::parse(args, &["run-dir"], 1) {
        Ok(flags) => flags,
        Err(err) => return refuse("attempt-step", err),
    };
    let (Some(step_id), Ok(run_dir)) = (flags.positional.first(), flags.require("run-dir")) else {
        return refuse(
            "attempt-step",
            crate::route::ArgsError::Usage("<stepId> and --run-dir are required".into()),
        );
    };
    let run_dir = PathBuf::from(run_dir);
    let listed = |envelope: &serde_json::Value| {
        envelope["steps"]
            .as_array()
            .is_some_and(|steps| steps.iter().any(|s| s["stepId"] == step_id.as_str()))
            .then_some(())
            .ok_or("the envelope has no such step")
    };
    match verified_envelope("attempt-step", &run_dir, listed) {
        Ok(_) => steps(step_id, &run_dir),
        Err(exit) => exit,
    }
}

/// The host checks every route that acts on an attempt's envelope shares: the envelope verifies against its
/// digest, names this host binary, and `require` accepts it. `Err` is the exit code after the refusal was
/// reported.
pub(crate) fn verified_envelope(
    route: &str,
    run_dir: &Path,
    require: impl Fn(&serde_json::Value) -> Result<(), &'static str>,
) -> Result<serde_json::Value, i32> {
    let envelope = match envelope::read_verified(&run_dir.join("envelope.json")) {
        Ok(envelope) => envelope,
        Err(why) => {
            report(route, "envelope-invalid", &why);
            return Err(EXIT_ENVELOPE_INVALID);
        }
    };
    if !envelope::host_bin_is_current(&envelope) {
        report(
            route,
            "host-version-mismatch",
            "the envelope names another host binary",
        );
        return Err(EXIT_VERSION_MISMATCH);
    }
    if let Err(why) = require(&envelope) {
        report(route, "envelope-invalid", why);
        return Err(EXIT_ENVELOPE_INVALID);
    }
    Ok(envelope)
}
