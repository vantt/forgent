//! The keeper's tidy steps, rows of the disk sweep's list: catch the trunk up with origin, close the cases of done
//! plans, and record what the cleanup left alone. Each acts through a door that already exists (`land`,
//! `workflow close`); nothing here calls Git or writes a ledger. A step is harmless when run twice.
use super::{cleanup, state_dir, write_json, writer, DoorRecord, HostPortfolio};
use crate::wiring::session_write_publish::{catch_up_trunk_if_behind, TrunkCatchUp};
use crate::wiring::workflow;
use fgos_supervision::keep::{self, Kept};
use fgos_supervision::portfolio::{ArtifactFacts, ArtifactRecord};
use serde_json::json;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

/// The subject a trunk that was left where it is goes by.
const TRUNK_SUBJECT: &str = "main";

/// Moves the trunk to origin's tip when origin is ahead and it fast-forwards. A state that needs nobody is named
/// in `kept` and is no failure; a held merge slot waits for the next run.
pub(super) fn catch_up(main: &Path, kept: &RefCell<Vec<Kept>>) -> Result<(), String> {
    if fgos_git::main_checkout_root(main).ok().flatten().is_none() {
        return Ok(());
    }
    match catch_up_trunk_if_behind(main, &writer())
        .map_err(|why| format!("{}: {}", why.code, why.detail))?
    {
        TrunkCatchUp::Current | TrunkCatchUp::Busy => {}
        TrunkCatchUp::Left(code) => kept.borrow_mut().push(Kept {
            subject: TRUNK_SUBJECT.to_owned(),
            code,
        }),
    }
    Ok(())
}

/// Closes, with the reason `plan done`, each open case whose every binding names a plan of the portfolio that is
/// `done` in the record with no claim on it or a phase of it. A closed case cannot be reopened, so anything less
/// keeps it open. A case that cannot be read or closed does not stop the others; the first failure is the answer.
pub(super) fn cases(main: &Path, kept: &RefCell<Vec<Kept>>) -> Result<(), String> {
    let (open, unreadable) = workflow::open_cases(main);
    let mut failure = unreadable
        .first()
        .map(|(case_id, code)| format!("{code}: {case_id}"));
    let bound: Vec<_> = open.iter().filter(|c| !c.worktrees.is_empty()).collect();
    if !bound.is_empty() {
        let (plans, _) = HostPortfolio {
            root: main.to_path_buf(),
        }
        .read_with_refusals()
        .map_err(|e| format!("portfolio-unreadable: {e}"))?;
        let record = DoorRecord::reader(main)
            .artifacts()
            .map_err(|e| format!("record-unreadable: {e}"))?;
        let delivered = |worktree: &Option<String>| {
            worktree
                .as_deref()
                .and_then(plan_of_binding)
                .is_some_and(|dir| {
                    plans.iter().any(|p| p.dir == dir) && done_and_unclaimed(&record, dir)
                })
        };
        for case in bound {
            if !case.worktrees.iter().all(delivered) {
                continue;
            }
            let id = &case.case_id;
            let keep_case = |code: &str| {
                kept.borrow_mut().push(Kept {
                    subject: id.clone(),
                    code: code.to_owned(),
                })
            };
            match workflow::close_case(main, id, Some("plan done")) {
                Ok(closed) => closed["kept"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|binding| binding["reason"].as_str())
                    .for_each(keep_case),
                Err(e) if e.code == "case-closed" => {}
                Err(e) if matches!(e.code, "close-refused" | "case-advance-busy") => {
                    keep_case(e.code)
                }
                Err(e) => {
                    failure.get_or_insert(format!("{}: {id}: {}", e.code, e.message));
                }
            }
        }
    }
    failure.map_or(Ok(()), Err)
}

/// The plan directory a bound worktree is named by: `<plan dir>-plan` or `<plan dir>-pNN`.
fn plan_of_binding(worktree: &str) -> Option<&str> {
    let (dir, unit) = Path::new(worktree)
        .file_name()?
        .to_str()?
        .rsplit_once('-')?;
    let phase = unit
        .strip_prefix('p')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    (unit == "plan" || phase).then_some(dir)
}

fn done_and_unclaimed(record: &BTreeMap<String, ArtifactFacts>, dir: &str) -> bool {
    let plan = format!("plan:{dir}");
    let phases = format!("{plan}#");
    record
        .get(&plan)
        .is_some_and(|facts| facts.status.as_deref() == Some("done"))
        && !record.iter().any(|(address, facts)| {
            (*address == plan || address.starts_with(&phases)) && facts.holder.is_some()
        })
}

/// Puts everything this run left alone on its report, the last cleanup scan's included, and replaces
/// `keeper/cleanup-kept.json` with that list: the file is the present state. It raises nothing and mails nobody.
pub(super) fn record_kept(main: &Path, tidied: Vec<Kept>, report: &mut keep::Report) {
    report.kept.extend(tidied);
    report.kept.extend(cleanup::scanned_kept(main));
    report.kept.sort();
    report.kept.dedup();
    let kept: Vec<_> = report
        .kept
        .iter()
        .map(|k| json!({ "subject": k.subject, "code": k.code }))
        .collect();
    if let Err(e) = write_json(
        &state_dir(main, "keeper"),
        "cleanup-kept.json",
        &json!({ "kept": kept }),
    ) {
        report.problems.push(format!("cleanup-kept: keeper: {e}"));
        report.errors += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Why no existing test proves it: the binding-to-plan name rule is new, and closing a wrong case is final.
    #[test]
    fn a_binding_names_a_plan_only_by_its_plan_or_phase_worktree_name() {
        for (path, dir) in [
            ("/w/260101-0000-demo-plan", Some("260101-0000-demo")),
            ("/w/260101-0000-demo-p03", Some("260101-0000-demo")),
            ("/w/260101-0000-demo", None),
            ("/w/260101-0000-demo-p", None),
            ("/w/260101-0000-demo-fix", None),
            ("/w/scratch", None),
        ] {
            assert_eq!(plan_of_binding(path), dir, "{path}");
        }
    }
}
