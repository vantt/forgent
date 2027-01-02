---
contract: plan-v1
title: "A branch land that writes a plan's claim lines is already refused and tested: confirm it on main and close the row"
status: withdrawn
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

1. [core] A test proves the claim-line rule on a branch land. In one Linux CI job (`ci.yml`, `cargo (workspace)`) on a
   commit of `main` that is `a2e777c867` or later, these three are `ok`, each by name:
   - the command: `a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves`
     (`apps/fgos/tests/supervision_verbs.rs`), which runs `fgos land` and checks that `main` did not move;
   - the check that command calls:
     `the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip`
     (`apps/fgos/src/wiring/head_relay.rs`);
   - the rule: `plan_guard::a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass`
     (`packages/supervision/rust/tests/plan_guard.rs`).
   A run in an fgOS sandbox does not count: there the first test skips itself and still prints `ok`.
2. [core] The report `reports/confirm-claim-line-guard.md` in this directory names the CI run, job and commit and the
   three log lines, and is on `main`.

## Non-goals

- Retiring or changing the claim-line rule (D1).
- Adding or changing a test (D2), or making the sandboxed test run instead of skip.
- Defining the "paths rule" the row compares with (D3: the row's Done when does not depend on it).
- Correcting the comment above `plan_file_change_in`, which still says a branch land is judged "with the marker rule
  alone"; the code below it applies the claim rule too. It misleads a reader but changes no behaviour.

## Approach

Read the three results from Linux CI, write one short report, close the row through this plan (D2). Rejected: retiring
the rule (D1). Rejected: a new test (D2, one owning proof per behaviour). Rejected: closing the row with no plan, because
a row closes done only through a done plan.

D2 asks for the discussion's verify command outside a sandbox. CI runs the same tests outside a sandbox as part of
`cargo test --workspace`. The command as written cannot be used: its first half names a test target that no longer
exists (see Facts). The lead and its workers are sandboxed, and the closing gate runs no Rust test for a change that only
adds a report.

| Component | Risk | Proof |
|---|---|---|
| claim rule (`packages/supervision/rust/src/plan_guard.rs`) | low, read only | criterion 1 |
| its place in `fgos land`, before the merge (`apps/fgos/src/wiring/land.rs`, `packages/land/rust/src/land.rs`) | low, read only | criterion 1, the command test |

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
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| D2 says to run the discussion's verify command outside a sandbox. The plan reads the same tests from a Linux CI job instead, because no agent of the plan can run them unsandboxed. | asked with the approval |

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: a change to the land after the CI commit breaks the refusal and the row still closes; the same test then
turns red in the next CI run that reaches its tests. The plan has no formula or threshold.
Not checked: the command test run by hand outside a sandbox; `gh` inside a lead's sandbox (it works in a planner's); the
row's automatic close at the checkpoint.

| finding | disposition |
|---|---|
| Reading CI instead of running the verify command narrows D2 but was not under Beyond the rule | accepted: listed there and asked with the approval |
| The CI facts were stale: a newer run, 51625735213, also passed the three tests though its job is red for another test | accepted: Facts updated; the phase says a red job counts when the three lines are `ok` |
| The comparison with an older CI commit left out `packages/land`, which changed since | accepted: comparison and fallback removed; only `a2e777c867` or later counts |
| The phase allowed a replacement test where the criterion names each test | accepted: a missing name now means the criterion is not met |
| An `ok` in a CI log does not show that the test did not skip | accepted: the report states why a CI runner cannot skip it, see Facts |
| Some phase commands lacked the job lookup, `--ref` or `--reason` | accepted: written out in full |

## Risks and rollback

- CI may stop before its tests, as it did on the finished runs from 2026-12-24 17:18 UTC until `a2e777c867` fixed the
  lint error. The phase then waits for a run that reaches them; it never falls back to an older commit.
- A test may be red. That is a real defect: the row stays open and the lead reports it.
- Rollback: `git revert` of the report's land commit. A closed row is not reopened; a later defect gets a new row.

## Facts

Checked while planning:

- On `a2e777c867` in a sandbox, the rule test (`cargo test -p fgos-supervision --test all ...`) and the check test
  (`cargo test -p fgos --bins ...`) passed. The command test printed `skip: ... running under the fgOS gate`, then `ok`.
- The discussion's `--test plan_guard` fails with "no test target named `plan_guard`"; the crate has one target, `all`.
- CI run 51895787122, job 160451258686, on `a2e777c867` has finished and its log shows the three lines `ok`, so it meets
  criterion 1. The job is red for another test,
  `a_paths_land_of_files_the_trunk_already_holds_answers_nothing_to_land_without_the_merge_slot`.
- Earlier CI runs where all three are `ok`: 51625735213 (`b86e8e2957`; the job is red only for
  `portfolio::every_contract_plan_of_this_repo_reads`), 51615941604 (`b43b69343e`) and 51581947126 (`546a36b868`).
- The command test skips only when process 1 is the fgOS gate (`confined_by_os` in
  `packages/identity/rust/src/proc_tree.rs`). A GitHub runner has no such process, so there an `ok` is a real run.
- `plans/261217-2113-land-plan-guard-reads-declared-plan-models/reports/lead-261218-0011-closing-report.md` item 5: the
  command test ran without its skip line and turned red when the plan model was removed.
