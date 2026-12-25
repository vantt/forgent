//! A land's refusals: the exit category each code carries (`refused`), and why a land ended refused, recorded where
//! every land ends (`LandVerb::Run`), never at the many sites that refuse: one friction (`fgos friction rank` shows
//! it, the refusal code is its class) and one `fgos.land.refusal` metric. The record is a side channel: it takes the
//! answer by reference and returns nothing, so a lost record changes nothing.

use super::super::supervision::{record_door, span_record};
use super::{CategorisedRefusal, LandCommand, LandRefusal, PayloadRoot};
use fgos_observe::friction::{record_unless_recent, FrictionInput};
use fgos_observe::record::types::SubjectRef;
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// The same refusal code from the same head leaves one friction inside this window. 30 minutes outlasts the longest
/// retry run seen (41 min of `land-retries-exhausted` spread over several attempts) without hiding a problem that
/// is still there an hour later; every attempt still leaves its own `fgos.land.refusal` metric, which is the count.
const FRICTION_WINDOW: Duration = Duration::from_secs(30 * 60);

/// A refusal the land names by code: `<detail> [<code>]`, the exit category the code carries. A base overlap is a
/// conflict with the trunk, a lost claim a conflict with the machine that took it over, an unlanded sibling a conflict
/// with the branch that holds it; a retired flag or a malformed call is the caller's; any other code is unexpected.
pub(super) fn refused(code: &str, detail: impl std::fmt::Display) -> CategorisedRefusal {
    let message = format!("{detail} [{code}]");
    match code {
        "land-base-overlap" | "claim-lost" | "land-sibling-unlanded" => {
            CategorisedRefusal::new("conflict", message)
        }
        "flag-retired" | "bad-args" => CategorisedRefusal::new("validation", message),
        _ => CategorisedRefusal::unexpected(message),
    }
}

/// The code `refused` put at the end of a refusal's message, `refused` when it carries none.
pub(super) fn code_of(refusal: &CategorisedRefusal) -> String {
    refusal
        .message
        .rsplit_once(" [")
        .and_then(|(_, tail)| tail.strip_suffix(']'))
        .unwrap_or("refused")
        .to_owned()
}

/// The land step of a refusal the land did not place in a step (one raised before its first step, or by the wiring
/// before the land ran), read from its code; a code no step claims is `prepare`.
fn step_of(code: &str) -> &'static str {
    match code {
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
    let named = std::env::var(fgos_run_supervisor::head_request_names::HEAD_TICKET_ENV).ok()?;
    let (head, id) = named.split_once('/')?;
    (!head.is_empty() && !id.is_empty()).then(|| (head.to_owned(), id.to_owned()))
}

/// `root` is the land's record root (the main checkout), the one `record_land_attempt` writes under. `land` is the
/// land's own refusal when the land ran: the step it names wins over the one read from the code.
pub(super) fn record(
    root: &Path,
    payload_root: PayloadRoot,
    command: &LandCommand,
    result: &Result<Value, CategorisedRefusal>,
    elapsed: Duration,
    land: Option<&LandRefusal>,
) {
    let Err(refusal) = result else { return };
    let code = code_of(refusal);
    let step = land
        .and_then(|why| why.step)
        .unwrap_or_else(|| step_of(&code));
    let at = land
        .and_then(|why| why.at)
        .map(|at| format!(" ({at})"))
        .unwrap_or_default();
    let timed_out = land
        .and_then(|why| why.timed_out.as_deref())
        .map(|call| format!("; {call}"))
        .unwrap_or_default();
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
    let _ = record_door(root, payload_root).write(metric);
    // Only the code, the step, the time, the branch and the Git command (subcommand and flags, never a value): the
    // ticket holds the message, which is untrusted text.
    let input = FrictionInput {
        subject: SubjectRef {
            kind: "run".to_owned(),
            id: ticket,
        },
        kind: Some("instability".to_owned()),
        refs: Vec::new(),
        layer: "git".to_owned(),
        error_class: code.clone(),
        disposition: "blocked".to_owned(),
        detail: format!(
            "land refused at step {step}{at} with {code} after {ms} ms ({scope}){timed_out}"
        ),
        producer,
        attempts: None,
        doc_type: None,
    };
    let _ = record_unless_recent(root, input, FRICTION_WINDOW);
}

#[cfg(test)]
mod tests {
    use super::*;
    use fgos_observe::RecordSource;

    fn no_payload() -> Result<std::path::PathBuf, String> {
        Err("no payload".into())
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = fgos_process::test_support::temp_dir()
            .join(format!("fgos-land-refusal-{tag}-{}", std::process::id()));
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
        Err(refused(code, "the slot is held"))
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
            None,
        );
        record(
            &root,
            no_payload,
            &command,
            &refused_land("merge-slot-busy"),
            ms,
            None,
        );
        record(
            &root,
            no_payload,
            &command,
            &refused_land("land-target-ahead"),
            ms,
            None,
        );
        record(
            &root,
            no_payload,
            &command,
            &Ok(serde_json::json!({})),
            ms,
            None,
        );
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
            vec![("land-target-ahead", 1), ("merge-slot-busy", 1)],
            "a repeat of one code inside the window adds no friction; another code does"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // No other test reads the category or step a land refusal is recorded at: the crate owns when each code is raised
    // and in which step (`packages/land/rust/tests/land.rs` proves a Git deadline in the sync names `sync`).
    #[test]
    fn a_refusal_inside_the_sync_is_recorded_at_sync_with_its_git_command_and_one_before_any_step_at_prepare(
    ) {
        let root = scratch("step");
        let command = LandCommand {
            paths: Some(vec!["plans/backlog.md".to_owned()]),
            ..LandCommand::default()
        };
        let call =
            "git status --porcelain=v2 ran out of time: prepare 3 ms, spawn 40 ms, run 120002 ms";
        let in_sync = fgos_land::land::LandRefusal {
            code: "git-timeout".to_owned(),
            detail: format!("fast-forward main: git-timeout; {call}"),
            cleanup_note: None,
            retryable: false,
            step: Some("sync"),
            at: Some("fast-forward main"),
            timed_out: Some(call.to_owned()),
        };
        let ms = Duration::from_millis(5);
        record(
            &root,
            no_payload,
            &command,
            &refused_land("git-timeout"),
            ms,
            Some(&in_sync),
        );
        record(
            &root,
            no_payload,
            &command,
            &refused_land("merge-slot-busy"),
            ms,
            None,
        );
        let mut steps: Vec<String> = fgos_observe::record::store::RecordStoreSource
            .records(&root, &fgos_observe::Window::default())
            .unwrap()
            .into_iter()
            .filter(|r| r.kind == "fgos.land.refusal")
            .map(|r| match r.attrs.get("fgos.land.refusal.step") {
                Some(fgos_observe::record::types::AttrValue::Str(step)) => step.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        steps.sort();
        assert_eq!(steps, vec!["prepare", "sync"]);
        let mut details: Vec<String> = fgos_observe::friction::list(&root, None, None, None)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["detail"].as_str().unwrap().to_owned())
            .collect();
        details.sort();
        assert_eq!(
            details,
            vec![
                "land refused at step prepare with merge-slot-busy after 5 ms (paths)".to_owned(),
                format!(
                    "land refused at step sync (fast-forward main) with git-timeout after 5 ms (paths); {call}"
                ),
            ]
        );
        let _ = std::fs::remove_dir_all(&root);
        let overlap = refused("land-base-overlap", "a.rs changed on the trunk");
        assert_eq!(
            (overlap.category, code_of(&overlap).as_str()),
            ("conflict", "land-base-overlap")
        );
        assert_eq!(step_of("land-base-overlap"), "prepare");
        assert_eq!(step_of("land-conflict-aborted"), "fast-forward");
        assert_eq!(step_of("land-paths-push-rejected"), "push");
        assert_eq!(refused("merge-slot-busy", "held").category, "unexpected");
    }

    #[test]
    fn a_recorder_that_cannot_write_neither_panics_nor_touches_the_answer() {
        let root = scratch("unwritable");
        // A file where the store's directory belongs: every write under it fails.
        std::fs::write(root.join(".fgos"), "not a directory").unwrap();
        let command = LandCommand::default();
        let answer = refused_land("land-conflict-aborted");
        record(
            &root,
            no_payload,
            &command,
            &answer,
            Duration::from_secs(1),
            None,
        );
        assert_eq!(
            answer.unwrap_err().message,
            "the slot is held [land-conflict-aborted]"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
