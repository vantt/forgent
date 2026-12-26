---
contract: plan-v1
title: "A pending plan status is already refused with the fix: confirm it on main and close the row"
status: draft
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
name the accepted values and the fix. That is on `main` since 2026-12-17: the plan check, which runs before a land,
lists the accepted statuses and says `write "draft"`, and `fgos land` itself does not judge a plan's status. After this
plan a report records the proof on the then-current `main` and row `p-efs4d6tw4k` closes as done. No code changes.
The person or agent who wrote the plan still changes one word by hand; the owner approved that with the discussion
(`q-ztbmvcjmk5`).

## Acceptance criteria

1. [core] On the then-current `main`, `fgos coding plan check <plan dir>` on a plan with `status: pending` exits 1,
   listing the accepted statuses and `write "draft"`; after that one word is changed it exits 0. Owning proof:
   `a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker` in
   `domains/coding/rust/tests/plan_check.rs` passes.
2. [core] `fgos land` refuses no plan for its status word. Owning proof:
   `a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status` in
   `packages/land/rust/tests/land.rs` passes.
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
| 1 | [Confirm and record](phase-01-confirm-and-record.md) | - | plans/261226-0940-confirm-pending-plan-status-refusal/** | 1 | draft |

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
| Criterion 2 is narrower than the discussion's "`fgos land` reads no plan status". A paths land reads one status: when the plan on `main` is `running`, it refuses a change of the plan's `host`. No status word is judged there. | pending the approval question |

### Split
One phase and one land: there is one thing to confirm and one report to write.

## Owner questions

- The approval question of this plan; its id is written here when it is answered.

## Reality check

Pending: a fresh reader checks the landed draft.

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
- `fgos-coding` does not link in this head's sandbox (`undefined symbol: OrtGetApiBase`) unless `ORT_LIB_LOCATION` names
  the pinned archive directory; the phase file gives the command.
- The plan-file guard (`packages/supervision/rust/src/plan_guard.rs`) judges footprint, host, marker, lane and claim
  lines. Its only status read is the `running` test of the host rule, which only a paths land asks for
  (`plan_file_change_at` in `apps/fgos/src/wiring/head_relay.rs`).
