# Phase 2: evidence shape of review and validate receipts

## Inputs
- `plan.md`, Outcome 2.
- Prior art: `git show 471aa547aa^:src/runner/operation-choice.mjs` lines 1130-1480.
- Task specs (read only): `domains/coding/task-specs/review-item.md`, `validate-plan.md`.
- Reused: `packages/execution/rust/src/declared_stamp.rs` (result kinds), `packages/workflow/rust/src/admission/port.rs`
  (`receipts_from_evaluations`, `proposed_achievements`), `projection.rs` (`is_valid_receipt`).

## Footprint
See the phase table in `plan.md`, row 2.

## Steps
1. `declared_stamp.rs`: `result_kind_of(operation)`; the stamp reads it.
2. `run_result/evidence.rs`: `evidence_gaps(result_kind, claim, report_text, plan_text, exists)` with the old rules:
   review needs a diff ref and a verify ref in `evidenceRefs`; validate needs a six-dimension reality gate (PASS or
   FAIL plus a concrete citation each) and a cited feasibility row per medium+ risk of the plan
   (`medium_plus_risks(plan_text)`), from the claim's structured keys or the report text.
3. `port.rs`: at settle, for an activity whose operation's result kind is `review-verdict` or `gate-verdict`, read
   each seat's claim and report; when no seat passes, its verdict receipts get `passed: false` and `evidenceGaps`,
   and every milestone it produces is refused `receipt-evidence-missing`.
4. Workflow spec: RUL-WF-43 and a decision-history entry.

## Verify
`cargo test -p fgos-execution --test run_result evidence`, `cargo test -p fgos-workflow --test admission`, then
`node scripts/test-affected.mjs run --base origin/main`.

## Rollback
`git revert` the phase commit.
