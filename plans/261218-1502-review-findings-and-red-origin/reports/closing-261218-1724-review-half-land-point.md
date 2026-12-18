# Closing report: review half (phases 1 and 3), first land point

Plan `261218-1502-review-findings-and-red-origin`, branch `plan/rf15`, 2026-12-18. Plan status stays `draft`.

**Phase 2 (red check origin) is not done and remains.** It waits on owner question `q-qmfoj45uwe`; criterion 4 is
open. Under option C of that question it leaves the plan as named debt on row `p-fitrhijwu5`.

## What landed on the branch

| Phase | Change |
|---|---|
| 1 | `review_gaps` (`packages/execution/rust/src/run_result/evidence.rs`) reads `assessment.verdict` and the `findings` table of a review claim. Gaps: a verdict that is neither `pass` nor `findings`; no table; a malformed row (named by id, or position); `findings` with no open P0/P1; `pass` with an open P0/P1. A P0/P1 row is open unless `rejected` or `deferred`. |
| 1 | `APPROVED \| REJECT` retired from `domains/coding/task-specs/review-item.md`, the assignment prompt (`builder.rs`) and its two recorded fixtures (L10). `rg -n "APPROVED \| REJECT" domains/coding packages/execution` prints nothing. |
| 1 | Owning proof extended and renamed: `a_review_claim_needs_a_diff_ref_a_verify_ref_and_a_finding_table_its_verdict_agrees_with` (red recorded first: `nit_blocks` 0 gaps vs 1 expected). Wiring proof `a_review_or_validate_verdict_without_its_evidence_shape_is_no_receipt` gains the P3-on-pass passing receipt and the blocked-review-has-no-receipt case (evaluations built by `evaluations_of`). |
| 3 | Decision id minted: **D-ADR0097**. RUL-WF-43 in `docs/platform/workflow/spec.md` states the table rule; decision-history entry under D-ADR0097. Changelog fragment `changelog.d/261218-1502-review-findings-and-red-origin.md`. |

## Decisions taken inside the frame

- A claim whose `assessment.verdict` is neither `pass` nor `findings` is a gap: the table cannot be checked against
  a missing verdict, and the assessment-role prompt already requires the key.
- The blocked-review case lives on its own case (`wf-b`) in the same test function: a third admission on `wf-e`
  exhausts the case frame (`frame-exhausted`).
- `docs/decisions/index.md` gets no row: D-ADR0097 is an area decision held in the workflow spec, as D-ADR0084 to
  D-ADR0096 are; `fgos decision-index` leaves no diff.
- Decision-history labels D1-D5 are written (a)-(d) inline, per the citation drift check (decision 0017).

## Criteria

| # | State | Evidence |
|---|---|---|
| 1 | met | `cargo test -p fgos-execution --test all run_result::a_review_claim`: 1 passed |
| 2 | met | `cargo test -p fgos-workflow --test admission a_review_or_validate_verdict`: 1 passed; `--test definition`: 25 passed |
| 3 | met | rg prints nothing; `cargo test -p fgos-execution-engine --test all assignment::`: 17 passed |
| 4 | open | phase 2, parked on `q-qmfoj45uwe` |
| 5 | met on branch; locate after land | spec + fragment name D-ADR0097; `fgos decision-index --check` unchanged. `fgos doc locate` reads the main checkout's index, which was still building (`partial`) and cannot see the branch before land. |
| 6 | debt-ok, later | read over the next 10 closed plans |

## Affected tests (`fgos coding test run --base origin/main`), red classified

The run exited non-zero. Every red is environment (machine load / concurrent addon rebuild), none is this change:

- Node: 49 failing cases in 9 files (38 `git-addon-unavailable: digest mismatch`, plus ETIMEDOUT, event-store lock
  timeout, manifest verification). Rerun alone on this branch: all 9 files green (21/21 and 65/65; doc-health green
  on the runner's own rerun).
- Rust: `fgos` bin `wiring::mailbox_body::...` failed once (`git-driver-io` ENOENT), green alone. `fgos-workflow
  case_state::a_reader_without_the_hold_waits_out_an_append_in_flight...` failed once in the crates run
  (`workflow-ledger-unterminated`, a timing proof), green 3 of 3 alone.
- Not run here: `fgos` integration tests (cargo stopped at the bin failure). The closing gate covers them.

The closing gate (`fgos release check --worktree`) and the land are the lead's steps and were not run.
