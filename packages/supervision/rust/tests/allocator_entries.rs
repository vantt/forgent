//! Running work on the ledger: one open entry for each claim, ended with it.

use fgos_supervision::allocator::entries::{settle, Facts, Held};
use fgos_supervision::ledger::*;

fn held(artifact: &str, claim: &str, machine: &str) -> Held {
    Held {
        artifact: artifact.into(),
        claim: ClaimRef {
            id: claim.into(),
            epoch: 1,
        },
        machine: machine.into(),
    }
}

/// A ledger that takes what `settle` answers, as a store does.
#[derive(Default)]
struct Run {
    state: State,
    seq: u64,
}

impl Run {
    fn write(&mut self, body: Body) {
        body.validate().unwrap();
        self.seq += 1;
        self.state.apply(&Event {
            origin: "one".into(),
            seq: self.seq,
            at: 0,
            name: Name {
                line: "one".into(),
                n: self.seq,
            },
            body,
        });
    }

    fn settle(&mut self, machine: &str, claims: &[Held], failed: Option<&str>) -> Vec<Report> {
        let failure = |address: &str| (failed == Some(address)).then_some(FailReason::Error);
        let facts = Facts {
            machine,
            claims,
            same: &|a, b| a == b,
            failure: &failure,
            adopted: true,
        };
        let bodies = settle(&self.state, &facts, &mut |held| {
            Some(PhaseKey {
                item: held.artifact.clone(),
                workflow: "case/first".into(),
                artifact: held.artifact.clone(),
            })
        });
        let mut reports = Vec::new();
        for body in bodies {
            if let Body::Report(report) = &body {
                reports.push(report.clone());
            }
            self.write(body);
        }
        reports
    }
}

fn told(reports: &[Report]) -> Vec<(&str, &str, Reported, Option<FailReason>)> {
    reports
        .iter()
        .map(|r| {
            (
                r.phase.item.as_str(),
                r.machine.as_str(),
                r.status,
                r.reason,
            )
        })
        .collect()
}

#[test]
fn a_held_claim_gets_one_entry_and_the_entry_ends_with_it() {
    let mut run = Run::default();
    let claims = [
        held("plan:a", "c1", "m1"),
        held("plan:b", "c2", "m1"),
        held("plan:c", "c3", "m2"),
    ];
    let opened = run.settle("m1", &claims, None);
    assert_eq!(
        told(&opened),
        [
            ("plan:a", "m1", Reported::Running, None),
            ("plan:b", "m1", Reported::Running, None)
        ],
        "another machine writes its own"
    );
    assert!(opened[0].adopted);
    assert_eq!(
        run.settle("m1", &claims, None),
        [],
        "nothing changed, nothing written"
    );

    // One claim given back after its work, one after it failed.
    let ended = run.settle("m1", &claims[2..], Some("plan:b"));
    assert_eq!(
        told(&ended),
        [
            ("plan:a", "m1", Reported::Done, None),
            ("plan:b", "m1", Reported::Failed, Some(FailReason::Error))
        ]
    );
    assert_eq!(run.settle("m1", &claims[2..], None), []);

    // The same claim held again, as one with no id of its own reads, opens another entry.
    let again = run.settle("m1", &claims[..1], None);
    assert_eq!(told(&again), [("plan:a", "m1", Reported::Running, None)]);
    assert_ne!(again[0].entry, opened[0].entry);
}

/// An id that was forgotten is unknown to the ledger, so it carries the step and is never given again.
#[test]
fn a_restarted_run_under_an_old_claim_gets_a_new_entry_also_after_the_old_one_is_forgotten() {
    let mut run = Run::default();
    let claims = [held("plan:a", "c1", "m1")];
    let first = run.settle("m1", &claims, None)[0].entry.clone();
    run.settle("m1", &[], None);
    let forgotten = run.state.forgetting(&Forgetting {
        now: FORGET_AFTER_SECS + 1,
        keep_secs: 0,
        seat_epoch: 1,
    });
    run.write(forgotten.expect("the ended entry is old"));
    let again = run.settle("m1", &claims, None);
    assert_ne!(again[0].entry, first);
    assert_eq!(
        run.state.started().len(),
        1,
        "the new entry stands, the old one is gone"
    );
}

#[test]
fn a_claim_taken_over_fails_the_old_entry_as_machine_lost_and_opens_a_new_one() {
    let mut run = Run::default();
    run.settle("m1", &[held("plan:a", "c1", "m1")], None);
    let taken = [held("plan:a", "c2", "m2")];
    assert_eq!(run.settle("m1", &taken, None), [], "the taker says it");
    let reports = run.settle("m2", &taken, None);
    assert_eq!(
        told(&reports),
        [
            (
                "plan:a",
                "m1",
                Reported::Failed,
                Some(FailReason::MachineLost)
            ),
            ("plan:a", "m2", Reported::Running, None)
        ]
    );
}

#[test]
fn a_start_the_seat_listed_runs_under_the_listed_entry() {
    let mut run = Run::default();
    run.write(Body::Assigned(Assigned {
        step: 1,
        entry: "listed".into(),
        phase: PhaseKey {
            item: "i".into(),
            workflow: "case/listed".into(),
            artifact: "plan:a".into(),
        },
        machine: "m1".into(),
        seat_epoch: 1,
        decision: Decision::default(),
        waiting: None,
    }));
    let reports = run.settle("m1", &[held("plan:a", "c1", "m1")], None);
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].entry, "listed");
    assert_eq!(reports[0].phase.workflow, "case/listed");
}
