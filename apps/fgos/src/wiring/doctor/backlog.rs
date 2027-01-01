//! The doctor row of the backlog print: a read-only pointer to `fgos backlog print`. It warns, and never fails or
//! repairs.

use super::{judged, project_root_refusal, Rows};
use crate::wiring::backlog_print::{self, LastPrint};
use fgos_config::provider::effective_value;
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use std::path::Path;

pub const ROWS: &[&str] = &["backlog-print"];

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: &[],
    judge,
    fix: no_fixes,
};

fn no_fixes(_: &Path, ids: &[&str]) -> Vec<FixResult> {
    ids.iter()
        .map(|id| FixResult::done(id, false, format!("no fix {id} is run in process")))
        .collect()
}

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    ids.iter()
        .map(|_| {
            timed(|| match project_root_refusal(root) {
                Some(refusal) => judged(true, format!("warning: {refusal}")),
                None => judged(true, message(root)),
            })
        })
        .collect()
}

fn message(root: &Path) -> String {
    let interval = effective_value(root, "backlog.print.intervalSec")
        .ok()
        .flatten()
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    match backlog_print::last_print_facts(root) {
        Ok(None) => "origin holds no backlog index here: nothing to report".to_owned(),
        Ok(Some(facts)) => wording(&facts, interval),
        Err(why) => format!(
            "warning: the last print cannot be read ({}); run `fgos backlog print`",
            why.message
        ),
    }
}

/// The row's message; a `warning:` when the print is older than three intervals or a file waits on a person.
fn wording(facts: &LastPrint, interval: u64) -> String {
    let age = facts.age_sec.map_or("never printed".to_owned(), |secs| {
        format!("last printed {} minutes ago", secs / 60)
    });
    // An interval of 0 is a job turned off, which gives no age to judge by.
    let stale = facts
        .age_sec
        .is_none_or(|secs| interval > 0 && secs > interval.saturating_mul(3));
    let found = format!(
        "{age}, {} files left alone, {} rows not copied",
        facts.left_alone, facts.not_copied
    );
    if stale || facts.left_alone > 0 || facts.not_copied > 0 {
        format!("warning: {found}; run `fgos backlog print`")
    } else {
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_print_older_than_three_intervals_warns() {
        let row = |secs, interval| {
            let facts = LastPrint {
                age_sec: Some(secs),
                left_alone: 0,
                not_copied: 0,
            };
            wording(&facts, interval)
        };
        assert!(!row(300, 100).starts_with("warning:"));
        assert!(row(301, 100).starts_with("warning:"));
        // A job turned off gives no age to judge by.
        assert!(!row(301, 0).starts_with("warning:"));
    }
}
