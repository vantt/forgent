# Phase 09: Integration: combined gate and live proofs

Rows: all ten (closing), live proofs of p-bzx55qofsm, p-7r4yxkqx3e, p-56oslt7ejt, p-7b6bx27ggp. Capability: `code:test`.

## Inputs

- plan.md (Acceptance criteria, Unattended run).
- The plan branch `supervisor-and-lead-self-driving/plan` with phases 01 to 08 merged (07 as answered, or left
  parked and named in the closing report).

## Footprint

`plans/261220-0028-supervisor-and-lead-self-driving/reports/**`.

## Steps

1. On the plan branch worktree run `fgos release check --worktree <path>`; `noNewRed` must be true against the
   branch point. A red that also fails on the branch point is trunk red: raise it
   (`fgos supervisor raise --kind coordination-help --ref plan:261220-0028-supervisor-and-lead-self-driving --reason "trunk red: <check>"`).
2. Land the plan branch (`fgos land --branch supervisor-and-lead-self-driving/plan`).
3. Write `reports/closing.md`: evidence per core criterion; under `## Named debt` the live-proof criteria 2, 8, 12, 14
   as one follow-up each with owner `supervisor`, and criterion 13 if it was not met, each naming its row id; ask the
   secretary to open the follow-up rows, and put those source rows in `keepOpen`.
4. After a release carries the plan, the supervisor records the live proofs with event ids in
   `reports/live-proof.md` (criterion 2 counted through the door of plan 261219-2355).

## Verify

`fgos release check --worktree <path>` answers `noNewRed: true`; `fgos coding plan check plans/261220-0028-supervisor-and-lead-self-driving` passes.

## Rollback

Revert the land commit of the plan branch.
