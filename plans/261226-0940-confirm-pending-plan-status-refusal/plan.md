---
contract: plan-v1
title: "A pending plan status is already refused with the fix: confirm it on main and close the row"
status: running
lead: head:lead-forgent-261226-0940-confir-3f809
host: fg-server-sqs7es
base: 6c0dc6e6fb6a234b082d2b064bea5ded44590e5b
blockedBy: []
footprint:
  - plans/261226-0940-confirm-pending-plan-status-refusal/**
source:
  - plans/discussions/ds-2wtoh47ykq-discover-p-efs4d6tw4k/DISCUSSION.md
  - p-efs4d6tw4k
created: 2026-12-26
---

# A pending plan status is already refused with the fix: confirm it on main and close the row

Mode: tiny

## Outcome

ak-plan, an outside planning tool, writes `status: pending`, a word fgOS does not accept. The row asks that the refusal
name the accepted values and the fix. That is on `main` since 2026-12-17: the plan check, a step of the verification
the coding doctrine requires before a land (`fgos land` does not enforce it), lists the accepted statuses and says `write "draft"`, and `fgos land` itself does not judge a plan's status. After this
plan a report records the proof on the then-current `main` and row `p-efs4d6tw4k` closes as done. No code changes.
The person or agent who wrote the plan still changes one word by hand; the owner approved that with the discussion
(`q-ztbmvcjmk5`).

## Acceptance criteria

1. [core] On the then-current `main`, the plan check built from that tree, run on a plan with `status: pending`, exits 1,
   listing the accepted statuses and `write "draft"`; after that one word is changed it exits 0. Owning proof:
   `a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker` in
   `domains/coding/rust/tests/plan_check.rs` passes. That test does not assert the list of statuses; the live check does.
2. [core] `fgos land` refuses no plan for its status word. Owning proof:
   `a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status` in
   `packages/land/rust/tests/land.rs` passes. It covers the land transaction with an invalid plan already on `main`; for
   the host around it (the plan-file guard and the record reads) the report cites the source it read.
3. [core] The report `reports/confirm-pending-plan-status-refusal.md` in this directory names the commit tested and both
   results, and is on `main`.

## Non-goals

- Accepting ak-plan's words as statuses, or rewriting them automatically (decision D2).
- Putting a check back into `fgos land`, or adding a new check (decision D1).
- Editing ak-plan, any code, any test or any contract.

## Approach

Run the two owning tests and one live check, write one short report, close the row through this plan (discussion §7).
Rejected: mapping ak-plan's words (D2: it changes the plan contract, and the supervisor's plan reader would have to
learn the words too). Rejected: closing the row with no plan, because a row closes done only through a done plan.

| Component | Risk | Proof |
|---|---|---|
| plan check (`domains/coding/rust/src/plan/rules.rs`) | low, read only | criterion 1 |
| land door (`packages/land/rust/src/land.rs`) and its plan-file guard | low, read only | criterion 2 and Facts |

impact-analysis: full, not needed: no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the refusal confirmed belongs to the coding pack's plan check | `coding-domain` | adds nothing, changes nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Confirm and record](phase-01-confirm-and-record.md) | - | plans/261226-0940-confirm-pending-plan-status-refusal/** | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Criterion 2 is narrower than the discussion's "`fgos land` reads no plan status". A land does read whether a plan is `running`: a head's paths land, to refuse a change of that plan's `host`; and a branch land, from the work-item record, to find the plan the branch serves (its claim, `claim-lost`; its sibling branches, `land-sibling-unlanded`; the scope of the merge consent). None refuses a plan for its status word. | q-m24dlp3lse, answered Approve on 2026-12-26 |

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

- `q-m24dlp3lse`: approve the plan, which confirms the refusal on `main` and closes the row, with the narrower wording of
  criterion 2. Answered Approve on 2026-12-26.
- `q-6pewbkuj2p`: approve the same plan with its run frame corrected to at most 8 dispatches, 2 of them writing, rigor
  floor `low`; the first question named a word the door refuses. Answered Approve on 2026-12-26.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: someone skips the plan check and lands a `pending` plan; the supervisor's plan reader then refuses that plan
until the word is fixed. The plan has no formula or threshold. No `plan.md` on `main` holds `pending`, `in-progress` or
`completed` today.
Not checked: a real `fgos land` of a `pending` plan; the two writes (report, temporary directory) from a lead's own
sandbox; the row's automatic close at the checkpoint.

| finding | disposition |
|---|---|
| The live check ran the installed release, not the code of `main` | accepted: criterion 1 and the phase now run the binary built from the tree; run once while planning, see Facts |
| The owning test of criterion 2 lands no `pending` plan and does not cover the plan-file guard around the transaction | accepted: criterion 2 says what the test covers, and the report must cite the source for the rest |
| Beyond the rule named one status read, but a branch land also reads `running` from the work-item record | accepted: confirmed in `apps/fgos/src/wiring/land.rs` (`running_plans`); the row now names every read |
| The owning test of criterion 1 does not assert the list of accepted statuses | accepted: criterion 1 says the live check proves the list |
| "Runs before a land" is a required step, not something the land enforces | accepted: Outcome says so |

## Risks and rollback

- `main` may change either behaviour before the plan runs. The phase runs the proofs on the then-current `main`; a red
  proof is a real defect, so the row stays open and the lead reports it.
- Anyone who skips the plan check can still land a `pending` plan; the supervisor's plan reader then refuses that plan
  until someone fixes the word (discussion §3).
- Rollback: `git revert` of the report's land commit. A closed row is not reopened; a later defect gets a new row.

## Facts

Checked while planning, on `d048557e50`:

- `cargo test -p fgos-coding --test all plan_check`: 44 passed, 0 failed, the owning test of criterion 1 among them.
  The discussion's command `--test plan_check` no longer works: the crate has one test target, `all`.
- `cargo test -p fgos-land --test land`: 76 passed, 0 failed.
- Live, with the installed `fgos`, a plan as ak-plan writes it: `pending`, `in-progress`, `completed` and `cancelled`
  each exit 1 with the list and `write "draft"`, `"running"`, `"done"` and `"withdrawn"`; `draft` exits 0.
- The same check from the tree at `a63a647c8b` (`cargo run -p fgos-coding -- plan check <dir>`): `pending` exits 1 with the
  list and `write "draft"`; `draft` exits 0.
- `fgos-coding` does not link in this head's sandbox (`undefined symbol: OrtGetApiBase`) unless `ORT_LIB_LOCATION` names
  the pinned archive directory; the phase file gives the command.
- The plan-file guard (`packages/supervision/rust/src/plan_guard.rs`) judges footprint, host, marker, lane and claim
  lines. Its only status read is the `running` test of the host rule, which only a paths land asks for
  (`plan_file_change_at` in `apps/fgos/src/wiring/head_relay.rs`). `running_plans` in `apps/fgos/src/wiring/land.rs` is
  the other read, from the work-item record.
