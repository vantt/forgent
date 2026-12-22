---
contract: plan-v1
title: "The keeper holds the steps of a case someone else drives and of a failed case, instead of raising or starting them"
status: running
blockedBy: []
footprint:
  - plans/261222-1351-keeper-holds-driven-and-failed-cases/
  - packages/workflow/rust/src/records.rs
  - packages/workflow/rust/tests/projection.rs
  - docs/platform/workflow/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261222-1351-keeper-holds-driven-and-failed-cases.md
source:
  - p-7ow6cecyge
  - p-4oqzqvx4nl
  - p-5qreqhts4k
  - p-vpaiwcp6fh
  - p-urjgorvo2f
  - p-xqje7x5kg3
lead: head:lead-forgent-261222-1351-keeper-ebab6
host: fg-server2-jdp2bv
base: 457d6eb2518a718803dde9cd368250952838f751
created: 2026-12-22
---

# The keeper holds the steps of a case someone else drives, and of a failed case

Two things to know before running this plan:

- **No code lands before 2026-12-23T03:25Z.** The 24-hour wake measure of plan
  `261219-2355-measure-supervisor-wakes-true-false` is open until then, and this change alters which events the keeper
  raises. The owner lifted the plan on 2026-12-22 (chat, option A): implement, test and review now in the worktree, and
  land only after that instant. Nothing enforces the time, so the lead checks `date -u` right before `fgos land` and
  waits if it is earlier.
- **A failed run raises no event at all.** Row p-urjgorvo2f allows "at most one". The reason for choosing none is in
  Decisions, item 3; the owner can still object there.

## What is wrong, and why

All causes are in what the Workflow crate hands the keeper, not in the keeper's own decision
(`keeper::decide`, `packages/supervision/rust/src/keeper.rs`), which is correct for the records it gets.

| Row | Event | Cause found |
|---|---|---|
| p-4oqzqvx4nl, p-vpaiwcp6fh | 18 `needs-missing` for steps of plans that are done or withdrawn | `records_of_case` (`packages/workflow/rust/src/records.rs`) fills `needs` only from a capability. The steps of `coding/deliver` name a role and no capability, so each eligible step is a record with neither `needs` nor `hold`. The case ledgers were never closed, so the steps stay eligible after the plan ends |
| p-xqje7x5kg3 | the same event while a live lead drives the case | the same missing field; the plan's state does not matter |
| p-urjgorvo2f | `round-cap` for a run that failed days ago | the step of a Playbook case has a capability, so the keeper starts it. Admission refuses every such start with `playbook-case-admits-via-proposer-only`, because only the case's own proposer may run its steps. Each refused start uses one round, until the case's dispatch cap is reached |
| p-5qreqhts4k | `needs-missing` for `coding/discover` | already fixed on main by `ac9c471ae5`: the record carries `hold: case-runner:coding/discover` |

Measured on fg-server on 2026-12-22, from `.fgos/runtime/keeper/runs.log` and `fgos workflow records`:

- The log holds 96 refused starts over 8 cases, all 8 of them failed Playbook runs and all with that one refusal. It
  holds no other line, so no keeper start of a case step has worked in the period the log covers.
- Three of those cases have no round cap and were started 27, 23 and 22 times. They never raise an event; they only
  repeat.
- All 298 `coding/discover` records carry the hold.

Prior art: `hold` was added to the scheduling record by plan `261220-1401-orchestration-reacts-faster`, phase 03, for an
all-parked plan and a case-run hop. This plan reuses that field for the records that change missed. `keeper.rs`,
the record contract and the keeper's hold test need no edit.

## Outcome

The keeper never starts a step it may not run, and never asks a supervisor to supply a need for a step that a lead or a
proposer already drives. Such a step is held with a reason that names its driver, or says that the case failed. The
reason is visible in `fgos supervisor records`.

## Decisions

1. An open step of a Playbook case carries `hold: "case-driver:proposer"` and no `needs`.
2. An open step of a conductor (guide) case that binds no single capability carries `hold: "case-driver:conductor"`. A
   guide step that does bind one keeps its `needs`; no shipped workflow has one, but a project's own guide may.
3. An open step of a case whose run status is `failed` carries `hold: "case-failed:<outcome>"` and no `needs`. No event
   is raised. Reasons: all three `round-cap` wakes on failed runs that the rows describe needed no action; the
   session that opened the run reads the failure from `fgos workflow status`; and an event the supervisor could follow
   up would need a new read grant. A resumed run is no longer `failed`, so its steps go back to decision 1.
4. No link from a case to its plan is added. Holding by driver covers done, withdrawn and running plans with one
   rule. A running plan whose lead is gone is still handled by the `plans` source.
5. A step parked at a gate that has only prose keeps raising one event, as RUL-WF-42 says: a waiting gate is a real
   reason, and the owner-question source does not report gates.
6. The second half of p-5qreqhts4k (who starts discovery) is a new ability, not a wrong raise. It moves to its own row,
   so that p-5qreqhts4k can close here as the umbrella row asks. The row is not open yet: `fgos backlog add` answered
   `verb-timeout` twice on 2026-12-22 from the planner's session. Its input is ready in
   `reports/discovery-start-row.json`. If the row still does not exist when the plan closes, the lead lists
   p-5qreqhts4k in `keepOpen` instead of closing it.

## Acceptance criteria

1. [core] In a conductor case whose guide steps bind no capability, each eligible step's record has
   `hold: "case-driver:conductor"` and no `needs`, and a step that binds one capability keeps its `needs`. Proof:
   `cargo test -p fgos-workflow --test all projection`.
2. [core] In a Playbook case that has not failed, an open step whose unit has a capability has
   `hold: "case-driver:proposer"` and no `needs`. Proof: the same command.
3. [core] In a Playbook case whose last event is `workflow.fail`, the failed step has `hold: "case-failed:<outcome>"`
   and no `needs`; after a resume it has `case-driver:proposer`. Proof: the same command.
4. [core] A step that waits on a question or a live run keeps its `waitingOn`, a finished step keeps its `outcome`
   with no `hold`, and a prose-only gate has neither `needs` nor `hold`. The recorded vectors in
   `packages/workflow/contracts/projection/fold.v1.json` pass unedited. Proof: the same command.
5. [core] On the ledgers of the main checkout, `npm run fgos:dev -- workflow records` run from the branch prints, for
   the ids `wf-run-*`, no record without all of `needs`, `hold`, `waitingOn` and `outcome` except step `close` of
   `wf-run-1792602194116-9d30a980`, and no `needs` on a Playbook case. The output is summarised in `reports/closing.md`.
6. [core] RUL-WF-42 in `docs/platform/workflow/spec.md` states the three holds, both specs carry a decision-history
   entry, and a changelog fragment exists. Proof: `rg -n "case-driver|case-failed" docs/platform changelog.d`.
7. [core][live-proof: supervisor] In the 24 hours after a release carrying this plan is activated, the keeper raises no
   `needs-missing` and no `round-cap` for a `wf-run-*` subject other than a waiting gate, and `runs.log` gains no
   `playbook-case-admits-via-proposer-only` line.

## Non-goals

- `p-rnutttikxh` (the watcher's default action). It is a different path: `packages/supervision/rust/src/keep.rs` picks
  the action for an event that exists, while this plan stops wrong records from becoming events.
- Closing the ledgers of finished plans' cases, or pruning old failed runs.
- Starting discovery for committed items (Decisions, item 6).
- Any change to `keeper::decide`, to the round cap, or to what a supervisor may read.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A case step's record names its driver or its failure in `hold` | workflow | inside `records_of_case`; reuses the existing `hold` field of `supervision/scheduling-record.v1`, no new field, function door or event kind |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Case records name their driver](phase-01-case-records-name-their-driver.md) | - | packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/projection.rs, docs/platform/workflow/spec.md, docs/platform/supervision/spec.md, changelog.d/261222-1351-keeper-holds-driven-and-failed-cases.md, plans/261222-1351-keeper-holds-driven-and-failed-cases/reports/closing.md | 1 | draft |

One phase, so there is no separate integration phase: its verification is the combined-tree check.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| open the row for starting discovery, unless it exists | fgos backlog add --input plans/261222-1351-keeper-holds-driven-and-failed-cases/reports/discovery-start-row.json | lead |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch, not before 2026-12-23T03:25Z | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase in one step: the rule is one function and its tests, and it touches no state outside the repository before it
lands. The way back is one `git revert`.

## Owner questions

None.

## Risks and rollback

- **A Playbook run whose proposer died between two steps goes quiet.** Today the refused starts raise `round-cap` by
  accident for some of these runs. After this plan nothing does; `fgos workflow status` still prints the resume hint. If
  that proves to matter, it is a detection of its own, with a true reason.
- **A failed run nobody looks at stays unseen.** The hold reason shows it in `fgos supervisor records`, but nobody is
  woken. This is the choice in Decisions, item 3.
- **History grows once.** On the first pass after activation the keeper records one hold per open case step. An
  unchanged hold is not recorded again.
- **Events already open are not withdrawn.** The supervisor handles those once.
- Rollback: `git revert` of the phase commit. No stored data changes shape.
