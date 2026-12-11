//! Why a land ended refused, recorded where every land ends (`Verb::Land`), never at the many sites that refuse.
//! One friction (`fgos friction rank` shows it, the refusal code is its class) and one `fgos.land.refusal` metric.
//! A side channel: it takes the answer by reference and returns nothing, so a lost record changes nothing.

use super::{record_door, refused_code, span_record, CategorisedRefusal, LandCommand, PayloadRoot};
use fgos_observe::contract::{Subject, SubjectKind};
use fgos_observe::friction::{record_unless_recent, FrictionInput};
use fgos_observe::record::types::SubjectRef;
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// The same refusal code from the same head leaves one friction inside this window. 30 minutes outlasts the longest
/// retry run seen (41 min of `land-retries-exhausted` spread over several attempts) without hiding a problem that
/// is still there an hour later; every attempt still leaves its own `fgos.land.refusal` metric, which is the count.
const FRICTION_WINDOW: Duration = Duration::from_secs(30 * 60);

/// The land step a refusal code belongs to; a code no step claims was raised before any gate ran.
fn step_of(code: &str) -> &'static str {
    match code {
        "land-regenerate-failed" => "regenerate",
        "land-gate-failed" | "land-gate-missing" | "land-test-unknown" | "land-test-unrunnable" => {
            "gate"
        }
        "land-conflict-aborted" | "land-retries-exhausted" | "land-target-ahead" => "fast-forward",
        "land-remote-outcome-unknown"
        | "land-remote-diverged"
        | "land-paths-push-rejected"
        | "land-recovery-required"
        | "resource-recovery-required" => "push",
        _ => "prepare",
    }
}

/// The head folder and ticket id the ticket runner named (`<folder>/<id>`), when this land runs under one.
fn ticket_of_env() -> Option<(String, String)> {
    let named = std::env::var(fgos_run_supervisor::head_request::HEAD_TICKET_ENV).ok()?;
    let (head, id) = named.split_once('/')?;
    (!head.is_empty() && !id.is_empty()).then(|| (head.to_owned(), id.to_owned()))
}

pub(super) fn record(
    root: &Path,
    payload_root: PayloadRoot,
    command: &LandCommand,
    result: &Result<Value, CategorisedRefusal>,
    elapsed: Duration,
) {
    let Err(refusal) = result else { return };
    // The records live under the main checkout: a delivered branch land removes the worktree it ran from.
    let root = fgos_git::main_checkout_root(root)
        .ok()
        .flatten()
        .unwrap_or_else(|| root.to_path_buf());
    let code = refused_code(refusal);
    let step = step_of(&code);
    let scope = command.branch.clone().unwrap_or_else(|| "paths".to_owned());
    let (producer, ticket) = match ticket_of_env() {
        Some((head, id)) => (head, id),
        None => (
            "land".to_owned(),
            format!("land-{}", fgos_observe::time::now_iso()),
        ),
    };
    let ms = elapsed.as_millis() as u64;
    let metric = span_record(
        "fgos.land.refusal",
        SubjectRef {
            kind: "branch".to_owned(),
            id: scope.clone(),
        },
        vec![
            ("fgos.land.refusal.code", code.clone()),
            ("fgos.land.refusal.step", step.to_owned()),
        ],
        vec![("fgos.duration", ms)],
    );
    let _ = record_door(&root, payload_root).write(metric);
    // Only the code, the step, the time and the branch: the ticket holds the message, which is untrusted text.
    let input = FrictionInput {
        subject: Subject {
            kind: SubjectKind::Run,
            id: ticket,
        },
        kind: Some("instability".to_owned()),
        refs: Vec::new(),
        layer: "git".to_owned(),
        error_class: code.clone(),
        disposition: "blocked".to_owned(),
        detail: format!("land refused at step {step} with {code} after {ms} ms ({scope})"),
        producer,
        attempts: None,
        doc_type: None,
    };
    let _ = record_unless_recent(&root, input, FRICTION_WINDOW);
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_observe::RecordSource;

    fn no_payload() -> Result<std::path::PathBuf, String> {
        Err("no payload".into())
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("fgos-land-refusal-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn count(root: &Path, kind: &str) -> usize {
        fgos_observe::record::store::RecordStoreSource
            .records(root, &fgos_observe::Window::default())
            .map(|rs| rs.iter().filter(|r| r.kind == kind).count())
            .unwrap_or(0)
    }

    fn refused_land(code: &str) -> Result<Value, CategorisedRefusal> {
        Err(super::super::refused(code, "the slot is held"))
    }

    #[test]
    fn a_refused_land_leaves_one_metric_per_attempt_and_one_friction_per_window_named_by_its_code()
    {
        let root = scratch("once");
        let command = LandCommand {
            branch: Some("work/261209-1124-gate/p01".to_owned()),
            ..LandCommand::default()
        };
        let ms = Duration::from_millis(900);
        record(
            &root,
            no_payload,
            &command,
            &refused_land("merge-slot-busy"),
            ms,
        );
        record(
            &root,
            no_payload,
            &command,
            &refused_land("merge-slot-busy"),
            ms,
        );
        record(
            &root,
            no_payload,
            &command,
            &refused_land("land-paths-empty"),
            ms,
        );
        record(&root, no_payload, &command, &Ok(serde_json::json!({})), ms);
        assert_eq!(
            count(&root, "fgos.land.refusal"),
            3,
            "every refused attempt is counted, a landed one is not"
        );
        let classes = fgos_observe::friction::classes(&root).unwrap();
        let classes: Vec<(&str, u64)> = classes
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["class"].as_str().unwrap(), c["count"].as_u64().unwrap()))
            .collect();
        assert_eq!(
            classes,
            vec![("land-paths-empty", 1), ("merge-slot-busy", 1)],
            "a repeat of one code inside the window adds no friction; another code does"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_recorder_that_cannot_write_neither_panics_nor_touches_the_answer() {
        let root = scratch("unwritable");
        // A file where the store's directory belongs: every write under it fails.
        std::fs::write(root.join(".fgos"), "not a directory").unwrap();
        let command = LandCommand::default();
        let answer = refused_land("land-regenerate-failed");
        record(&root, no_payload, &command, &answer, Duration::from_secs(1));
        assert_eq!(
            answer.unwrap_err().message,
            "the slot is held [land-regenerate-failed]"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
