# Phase 3: Briefs carry their own domain

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-menbgsmgoc`; scan defect DF1.

## Inputs

- `plan.md` Outcome 3, criterion 3; the row (Done when).
- Claim instructions rendered twice: `assignment/brief.rs:351` and `assignment/builder.rs:887` both call
  `render_agent_result_claim_instructions`.
- Domain leak: `assignment/builder.rs:204` `domain.unwrap_or("coding")` (the call at `:777` may pass `None`);
  `assignment_runner/execute.rs:1086` `.unwrap_or("code:implement")`.
- Tests: `tests/assignment.rs` (brief vectors), `tests/assignment_runner.rs`.

## Files it may write

`packages/execution/engine/src/assignment/brief.rs`, `packages/execution/engine/src/assignment/builder.rs`,
`packages/execution/engine/src/assignment_runner/execute.rs`, `packages/execution/engine/tests/assignment.rs`,
`packages/execution/engine/tests/assignment_runner.rs`, and its report.

## Steps

1. Render the claim instructions once and reuse them.
2. List every caller that can reach the two defaults (report). Make domain and capability required inputs; a missing
   one is refused by name. A caller that cannot supply one: fix it here if it is in this footprint, else ask the
   lead to widen.
3. The brief vectors change only by the removed duplicate; one test per refusal.

## Verify

`cargo test -p fgos-execution-engine`; the `rg` of criterion 3. Pass condition: criterion 3.

## Rollback

Revert the phase's merge commit.
