---
contract: plan-v1
title: "A branch land that writes a plan's claim lines is already refused and tested: confirm it on main and close the row"
status: draft
base: a2e777c86752615d0ff93de34fed9757519c9f3d
blockedBy: []
footprint:
  - plans/261226-1127-close-claim-line-guard-row/**
source:
  - plans/discussions/ds-3lyloqtojo-discover-p-3wx2u7adyr/DISCUSSION.md
  - p-3wx2u7adyr
created: 2026-12-26
---

# A branch land that writes a plan's claim lines is already refused and tested: confirm it on main and close the row

Mode: tiny

## Outcome

The claim lines of a plan file (`lead`, `planner`, `host`, `base`) say who holds the plan. Only the claim door may write
them, so `fgos land <branch>` refuses a branch that changes one (`claim-not-held`). The row says no test proves this on
a branch land. Commit `f099808dbf` (2026-12-16) added that proof, and it is on `main`. After this plan a report records
the proof on the then-current `main` and row `p-3wx2u7adyr` closes as done. No code or test changes.

## Acceptance criteria

1. [core] A test proves the claim-line rule on a branch land. On the then-current `main` these two pass, each by name:
   - the rule: `plan_guard::a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass`
     (`packages/supervision/rust/tests/plan_guard.rs`);
   - the branch-land check that `fgos land` calls:
     `the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip`
     (`apps/fgos/src/wiring/head_relay.rs`).
2. [core] The command itself is proven outside a sandbox:
   `a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves`
   (`apps/fgos/tests/supervision_verbs.rs`) passed in a Linux CI job on a commit of `main`, and the test, the check and
   its call in `fgos land` are the same on the commit tested for criterion 1. A sandboxed run of this test never counts:
   it skips itself and still prints `ok`.
3. [core] The report `reports/confirm-claim-line-guard.md` in this directory names the commit tested, the CI run and
   job, and each result, and is on `main`.

## Non-goals

- Retiring or changing the claim-line rule (D1).
- Adding or changing a test (D2), or making the sandboxed test run instead of skip.
- Defining the "paths rule" the row compares with (D3: the row's Done when does not depend on it).
- Correcting the comment above `plan_file_change_in`, which still says a branch land is judged "with the marker rule
  alone"; the code below it applies the claim rule too. It misleads a reader but changes no behaviour.

## Approach

Run the two tests a sandbox can run, read the third from Linux CI, write one short report, close the row through this
plan (D2). Rejected: retiring the rule (D1). Rejected: a new test (D2, one owning proof per behaviour). Rejected: closing
the row with no plan, because a row closes done only through a done plan.

D2 asks for the discussion's verify command outside a sandbox. This plan keeps that intent and changes two details: the
first half of the command names a test target that no longer exists (see Facts), and the unconfined run is read from CI,
because a lead and its workers are sandboxed and the closing gate runs no Rust test for a change that only adds a report.

| Component | Risk | Proof |
|---|---|---|
| claim rule (`packages/supervision/rust/src/plan_guard.rs`) | low, read only | criterion 1 |
| its call in `fgos land` (`apps/fgos/src/wiring/land.rs`) | low, read only | criterion 2 |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the behaviour confirmed belongs to the land | `land` | adds nothing, changes nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Confirm and record](phase-01-confirm-and-record.md) | - | plans/261226-1127-close-claim-line-guard-row/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Pending: a fresh reader checks this draft before the owner is asked.

## Risks and rollback

- `main` may change the rule before the plan runs. The phase tests the then-current `main`; a red proof is a real defect,
  so the row stays open and the lead reports it.
- Linux CI may not reach its test step: from 2026-12-24 17:18 UTC to the newest finished run seen while planning, it
  stopped at an earlier step. The passing run in Facts already meets criterion 2 while the compared code is unchanged;
  the phase says what to do if it changed.
- Rollback: `git revert` of the report's land commit. A closed row is not reopened; a later defect gets a new row.

## Facts

Checked while planning, on `a2e777c867`:

- `cargo test -p fgos-supervision --test all a_branch_that_writes_a_plan_claim_line`: 1 passed. The discussion's
  `--test plan_guard` fails with "no test target named `plan_guard`": the crate now has one test target, `all`.
- The branch-land check test in `apps/fgos` ran in this sandbox: 1 passed.
- The command test printed `skip: ... running under the fgOS gate`, then `ok`. It proved nothing here.
- Linux CI, workflow `ci.yml`, job `cargo (workspace)`, step `cargo test`: run 51615941604, job 159539541374, on
  `b43b69343e` (an ancestor of `main`): all three tests `ok`, 2026-12-24. Run 51581947126 on `546a36b868`: the same.
- Between `b43b69343e` and `a2e777c867` the command test, the function `plan_file_change_at`, its call in `fgos land` and
  `plan_guard.rs` are unchanged.
- `plans/261217-2113-land-plan-guard-reads-declared-plan-models/reports/lead-261218-0011-closing-report.md` item 5: the
  command test ran without its skip line and turned red when the plan model was removed.
