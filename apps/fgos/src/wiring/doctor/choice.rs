//! The doctor row of the Choice component. `choice-model-configured` is a read-only pointer row: the model that
//! answers `fgos choose` is off until the two Clef secrets resolve, and a project that never wants it is no
//! failure, so the row warns and never fails. It names which declared secret resolves from nowhere (names only,
//! never a value).

use super::{judged, Rows};
use fgos_distribution::doctor::{timed, FixResult, RowOutcome};
use std::path::Path;

pub const ROWS: &[&str] = &["choice-model-configured"];
pub const FIXES: &[&str] = &[];

pub const GROUP: Rows = Rows {
    rows: ROWS,
    fixes: FIXES,
    judge,
    fix,
};

fn judge(root: &Path, ids: &[&str]) -> Vec<RowOutcome> {
    ids.iter()
        .map(|id| {
            timed(|| match *id {
                "choice-model-configured" => row(&fgos_choice_clef::missing_report(root)),
                other => unreachable!("choice group asked for row {other}"),
            })
        })
        .collect()
}

fn fix(_root: &Path, ids: &[&str]) -> Vec<FixResult> {
    ids.iter()
        .map(|id| unreachable!("choice group asked for fix {id}"))
        .collect()
}

/// Ok when both secrets resolve; otherwise a warning that names the unresolved ones.
fn row(missing: &[String]) -> RowOutcome {
    if missing.is_empty() {
        return judged(
            true,
            "the choice model (Clef) has its account id and token".to_owned(),
        );
    }
    judged(
        true,
        format!(
            "warning: the choice model is off, so `fgos choose` answers no-decision (off): {}; set them in the \
             secrets source (see docs/platform/choice/spec.md)",
            missing.join("; ")
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_secret_warns_and_never_fails() {
        let RowOutcome::Judged(result) = row(&["FGOS_CLEF_TOKEN: not found".to_owned()]) else {
            panic!("a judged row");
        };
        assert!(result.passed);
        assert!(result.message.unwrap().starts_with("warning:"));
    }
}
