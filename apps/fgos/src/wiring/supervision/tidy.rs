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
/// The subject a failure of the whole `cases` step goes by.
const CASES_SUBJECT: &str = "cases";

/// Moves the trunk to origin's tip when origin is ahead and it fast-forwards. A state that needs nobody is named
/// in `kept` and is no failure; a held merge slot waits for the next run.
pub(super) fn catch_up(main: &Path, kept: &RefCell<Vec<Kept>>) -> Result<(), String> {
    if fgos_git::main_checkout_root(main).ok().flatten().is_none() {
        return Ok(());
    }
    match catch_up_trunk_if_behind(main, &writer()).map_err(|why| {
        let failure = format!("{}: {}", why.code, why.detail);
        failed(kept, TRUNK_SUBJECT, failure)
    })? {
        TrunkCatchUp::Current | TrunkCatchUp::Busy => {}
        TrunkCatchUp::Left(code) => keep_in(kept, TRUNK_SUBJECT, &code),
    }
    Ok(())
}

fn keep_in(kept: &RefCell<Vec<Kept>>, subject: &str, code: &str) {
    kept.borrow_mut().push(Kept {
        subject: subject.to_owned(),
        code: code.to_owned(),
    })
}

/// Names a failed `<code>: <detail>` in `kept` too: its event raises once, while `kept` is the present state.
fn failed(kept: &RefCell<Vec<Kept>>, subject: &str, failure: String) -> String {
    let code = failure
        .split_once(": ")
        .map_or(failure.as_str(), |(code, _)| code);
    keep_in(kept, subject, code);
    failure
}

/// Closes, with the reason `plan done`, each open case whose every binding names a plan of the portfolio that is
/// `done` in the record with no claim on it or a phase of it. A closed case cannot be reopened, so anything less
/// keeps it open, and so does an attempt that has not settled (`reservation-live`). A case that cannot be read or
/// closed does not stop the others; the first failure is the answer.
pub(super) fn cases(main: &Path, kept: &RefCell<Vec<Kept>>) -> Result<(), String> {
    let (open, unreadable) = workflow::open_cases(main);
    for (case_id, code) in &unreadable {
        keep_in(kept, case_id, code);
    }
    let mut failure = unreadable
        .first()
        .map(|(case_id, code)| format!("{code}: {case_id}"));
    let bound: Vec<_> = open.iter().filter(|c| !c.worktrees.is_empty()).collect();
    if !bound.is_empty() {
        let (plans, _) = HostPortfolio {
            root: main.to_path_buf(),
        }
        .read_with_refusals()
        .map_err(|e| failed(kept, CASES_SUBJECT, format!("portfolio-unreadable: {e}")))?;
        let dirs: Vec<&str> = plans.iter().map(|p| p.dir.as_str()).collect();
        let read_record = || {
            DoorRecord::reader(main)
                .artifacts()
                .map_err(|e| format!("record-unreadable: {e}"))
        };
        // This snapshot only finds the candidates; each close reads the record again.
        let snapshot = read_record().map_err(|e| failed(kept, CASES_SUBJECT, e))?;
        let mut candidates = Vec::new();
        for case in bound {
            match judge(&case.worktrees, &dirs, &snapshot) {
                Bindings::Done(of) => candidates.push((case.case_id.as_str(), of)),
                Bindings::Unmatched => keep_in(kept, &case.case_id, "binding-unmatched"),
                Bindings::Open => {}
            }
        }
        let read = close_while_done(
            &candidates,
            &read_record,
            &mut |id| match workflow::close_case(main, id, Some("plan done"), true) {
                Ok(closed) => closed["kept"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|binding| binding["reason"].as_str())
                    .for_each(|reason| keep_in(kept, id, reason)),
                Err(e) if e.code == "case-closed" => {}
                Err(e) => {
                    keep_in(kept, id, e.code);
                    if !matches!(
                        e.code,
                        "close-refused" | "case-advance-busy" | "reservation-live"
                    ) {
                        failure.get_or_insert(format!("{}: {id}: {}", e.code, e.message));
                    }
                }
            },
        );
        if let Err(e) = read {
            let e = failed(kept, CASES_SUBJECT, e);
            failure.get_or_insert(e);
        }
    }
    failure.map_or(Ok(()), Err)
}

/// Calls `close` on each candidate whose plans the record, read again right before, still calls done and
/// unclaimed. A read that fails leaves the rest open and is the answer.
fn close_while_done(
    candidates: &[(&str, Vec<&str>)],
    read_record: &dyn Fn() -> Result<BTreeMap<String, ArtifactFacts>, String>,
    close: &mut dyn FnMut(&str),
) -> Result<(), String> {
    for (case_id, dirs) in candidates {
        let record = read_record()?;
        if dirs.iter().all(|dir| done_and_unclaimed(&record, dir)) {
            close(case_id);
        }
    }
    Ok(())
}

/// What the bindings of one open case say about it.
#[derive(Debug, PartialEq, Eq)]
enum Bindings<'a> {
    /// Every binding names a done, unclaimed plan of the portfolio: these.
    Done(Vec<&'a str>),
    /// Only a worktree name that starts with a done plan's directory, yet names no plan, keeps the case open.
    Unmatched,
    Open,
}

fn judge<'a>(
    worktrees: &'a [Option<String>],
    plans: &[&str],
    record: &BTreeMap<String, ArtifactFacts>,
) -> Bindings<'a> {
    let mut dirs = Vec::new();
    let mut unmatched = false;
    for worktree in worktrees {
        let Some(worktree) = worktree.as_deref() else {
            return Bindings::Open;
        };
        if let Some(dir) = plan_of_binding(worktree).filter(|dir| plans.contains(dir)) {
            if !done_and_unclaimed(record, dir) {
                return Bindings::Open;
            }
            dirs.push(dir);
            continue;
        }
        let name = Path::new(worktree).file_name().and_then(|n| n.to_str());
        // The longest directory wins: one plan's directory may begin another's.
        let owner = name.and_then(|name| {
            plans
                .iter()
                .filter(|dir| name == **dir || name.starts_with(&format!("{dir}-")))
                .max_by_key(|dir| dir.len())
        });
        if !owner.is_some_and(|dir| done_and_unclaimed(record, dir)) {
            return Bindings::Open;
        }
        unmatched = true;
    }
    if unmatched {
        Bindings::Unmatched
    } else {
        Bindings::Done(dirs)
    }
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

    // Why no existing test proves it: a claim that lands between two closes of one run shows only where the read
    // is passed in.
    #[test]
    fn a_plan_claimed_between_two_closes_keeps_the_second_case_open() {
        let reads = std::cell::Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            let facts = ArtifactFacts {
                status: Some("done".to_owned()),
                holder: (reads.get() > 1).then(|| "lead:S1".to_owned()),
                ..Default::default()
            };
            Ok(BTreeMap::from([("plan:demo".to_owned(), facts)]))
        };
        let candidates = [("first", vec!["demo"]), ("second", vec!["demo"])];
        let mut closed = Vec::new();
        close_while_done(&candidates, &read, &mut |id| closed.push(id.to_owned())).unwrap();
        assert_eq!(closed, ["first"]);
    }
}
