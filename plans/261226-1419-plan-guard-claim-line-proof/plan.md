---
contract: plan-v1
title: "The claim-line rule on branch lands is already proven: run the proofs on main and close the row"
status: running
lead: head:lead-forgent-261226-1419-plan-g-3b4b7
host: fg-server2-jdp2bv
base: 554e13b8f90c80ba23e8f2598b7f3e93c3a3b2b9
blockedBy: []
footprint:
  - plans/261226-1419-plan-guard-claim-line-proof/**
source:
  - plans/discussions/ds-3lyloqtojo-discover-p-3wx2u7adyr/DISCUSSION.md
  - p-3wx2u7adyr
created: 2026-12-26
---

# The claim-line rule on branch lands is already proven: run the proofs on main and close the row

Mode: tiny (0 flags: no code, contract, config or permission changes).

## Outcome

The claim lines of a plan (`lead`, `planner`, `host`, `base`) say who holds it, and only the claim door may write them.
The row says no test proves that a branch land which writes one is refused. Such tests are on `main` since 2026-12-16
(`f099808dbf`). After this plan a report records that they ran and passed on the then-current `main`, and row
`p-3wx2u7adyr` closes as done. No code or test changes.

## Acceptance criteria

1. [core] A test proves the claim-line rule on a branch land: on the then-current `main`,
   `a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves`
   (`apps/fgos/tests/supervision_verbs.rs`) ran outside the fgOS gate and passed, with no `skip:` line. It runs a real
   `fgos land`, expects `claim-not-held` and an unmoved trunk (D1, D2).
2. [core] The two proofs below it pass on the same source tree, in the same run:
   `a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass`
   (`packages/supervision/rust/tests/plan_guard.rs`, the rule's own cases) and
   `the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip`
   (`apps/fgos/src/wiring/head_relay.rs`, the branch and paths arms).
3. [core] `reports/claim-line-proof.md` in this directory names the commit and quotes the three results of
   `reports/claim-line-proofs.txt`, and both files are on `main`.

## Non-goals

- A new test, or any change to the rule, the guard or the land (D1, D2).
- Deciding what the row means by "paths rule": its Done when names only the claim-line rule on a branch land (D3).

## Approach

Run the three existing proofs, write one short report, close the row through this plan (D2). The first proof skips
itself inside the fgOS gate, where a lead lives, and a skipped test still reports `ok`. So the supervisor, whose
session is not under that gate, runs all three with one script, [proof/run-claim-line-proofs.sh](proof/run-claim-line-proofs.sh),
on one tree. The script counts a skip, a missing test, a red one or a changed source tree as not proven. The discussion's
verify command names two of the tests; the third, the port test, is added.

| Alternative | Why not |
|---|---|
| Add a test | D2: the behaviour has its owning proof already |
| Retire the rule | D1: it is wired on branch lands and works |
| Accept the lead's own run of the first proof | It would be a skip that reads as a pass |
| Close the row with no plan | A row closes done only through a done plan |

| Component | Risk | Proof |
|---|---|---|
| plan-file guard on branch lands | low, read only | criteria 1 and 2 |
| the run outside the gate | low: the supervisor's sandbox may refuse the build | its guide passes such work to the unconfined `lead:SUPERVISOR` session |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the behaviour confirmed belongs to the land | `land` | adds nothing, changes nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Run the proofs and record them](phase-01-run-and-record.md) | - | plans/261226-1419-plan-guard-claim-line-proof/** | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| ask the supervisor to run the proofs | fgos supervisor raise --kind coordination-chore --ref plan:261226-1419-plan-guard-claim-line-proof --reason <text> | lead |
| land the output of the proofs | fgos land --paths plans/261226-1419-plan-guard-claim-line-proof/reports/claim-line-proofs.txt --message <text> | supervisor |
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the report | fgos land <plan branch> | lead |
| close the phase | fgos backlog set plan:261226-1419-plan-guard-claim-line-proof#phase-1 --status done | lead |
| close the plan | fgos backlog set plan:261226-1419-plan-guard-claim-line-proof --status done | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase: there is one thing to confirm. The raw output lands first, because only the supervisor can produce it.

## Owner questions

The approval question of this plan.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file, 2026-12-26.
Worst case: the supervisor's sandbox refuses the run and no unconfined session answers; the plan stalls and the row
stays open. A false close is unlikely: a skip, a missing test and a red one all read as not proven. There is no formula
or threshold.
Not checked: the first proof outside the gate during planning; the live supervisor's sandbox and its shell time limit;
whether `lead:SUPERVISOR` is reachable. The reader did not read the corrected text or the script.

| finding | disposition |
|---|---|
| The output path `.fgos/runtime/tmp` is not writable from a head's sandbox, so nothing would run | accepted: the output goes to this plan's `reports/`, which the supervisor may write; it lands the file, so no untracked copy blocks a later land |
| "The same commit" was neither guaranteed nor checked | accepted: one script runs all three proofs on one tree, and checks that the commit is on `origin/main` and the sources are unchanged |
| The verify covered only the first proof | accepted: the script judges all three |
| The supervisor's guide has no procedure for `coordination-chore` | accepted: the request now says where the result goes, to keep the event open, and whom to pass it to |
| The plan ran only one of the discussion's two tests outside the gate, without saying so | accepted: all three now run there |

## Risks and rollback

- `main` may change the behaviour before the plan runs. The proofs run on the then-current `main`; a red one is a real
  defect, so the row stays open and the lead reports it. Nothing is fixed here.
- Rollback: `git revert` of the report's land commit. A closed row is not reopened; a later defect gets a new row.

## Facts

Checked while planning, on `d009f1cac2`:

- `packages/supervision/rust/tests/plan_guard.rs`: the rule's cases passed (1 passed, 0 failed). The discussion's command
  `--test plan_guard` no longer works: the crate has one test target, `all`.
- `apps/fgos/src/wiring/head_relay.rs`: the port proof passed (1 passed, 0 failed).
- `apps/fgos/tests/supervision_verbs.rs`: the first proof printed `skip: ... running under the fgOS gate` and still
  reported `1 passed`, so its result from a head proves nothing.
- `fgos` does not link in a head's sandbox (`undefined symbol: OrtGetApiBase`) unless `ORT_LIB_LOCATION` names the pinned
  archive directory; the phase file sets it.
- A session is under the gate when pid 1 of its process space is `fgos internal gate` (`confined_by_os`,
  `packages/identity/rust/src/proc_tree.rs`); a launch with peer sessions, the supervisor's, keeps the host's space.
- The script, run in this head, answered `not proven (a proof skipped itself)` as it must there, with the three tests found.
- Plan `261217-2113-land-plan-guard-reads-declared-plan-models` ran the first proof outside the gate on 2026-12-18 and
  saw it turn red when the plan model was removed (its closing report, criterion 5).
- On a branch land the guard judges each plan file the branch itself changed, from the merge base, with the claim rule
  on; on a paths land that rule is off (`plan_file_change_at`, `apps/fgos/src/wiring/head_relay.rs`).
