# Phase 13: Contract check at takeover; proposal intent

Backlog `p-f367pplkhu`. Decisions: OS-D21 (1) (a foreign plan that breaks the contract is refused with a reason) and
(2) (mapping at execution; the approved frame), workflow spec §2.2 (an approved frame holds the intended outcome and
the non-goals). The planner decided the proposal copies the plan's Outcome and Non-goals (plan.md "Decided here").
Runs after phase 12 (both write the coding plan reader).

## Inputs

- `apps/fgos/src/wiring/workflow.rs` (the propose verb: builds `SliceProposal` and calls `propose_from_slices`).
- `packages/workflow/rust/src/propose/mod.rs` (`propose_from_slices`, the refusal codes `plan-missing`,
  `guide-activity-missing`, `slice-cycle`, ...; `questions_for` builds the owner's five-part question).
- `apps/fgos/src/wiring/backlog_host.rs` `plan_check` and `apps/fgos/src/pack_exec.rs` `ask_plan_check` (the one
  door that runs the covering pack's plan check); read only.
- `domains/coding/rust/src/plan/mod.rs` (the check's JSON per plan) and `read.rs` (`PLAN_SECTIONS`).
- `docs/platform/workflow/spec.md` §2.2 and §7.8; `core/skills/fgos-cook/references/propose.md` (the refusal list).

## Footprint

`apps/fgos/src/wiring/workflow.rs`, `apps/fgos/tests/workflow_verbs.rs`, `packages/workflow/rust/src/propose/`,
`packages/workflow/rust/tests/propose.rs`, `domains/coding/rust/src/plan/mod.rs`,
`domains/coding/rust/tests/plan_check.rs`, `core/skills/fgos-cook/references/propose.md`.

## Steps

1. Coding plan check: each plan in its JSON answer also carries `intent: { outcome, nonGoals }`, the text of its
   Outcome and Non-goals sections (empty when absent).
2. `fgos workflow propose --plan <plan.md>`: before slicing, the wiring asks `backlog_host::plan_check` for the plan.
   A failure is a refusal `plan-contract-broken` in the proposal, naming each broken rule as the check reported it,
   so a foreign planner can act on it. A plan no shipped pack covers is not checked (as the land guard does).
3. A passing plan's `intent` goes into the proposal (`intent` key) and into the "what is happening" part of the
   owner's question. No new digest.
4. Add `plan-contract-broken` to the refusal list in `fgos-cook/references/propose.md`.

## Verify

`cargo test -p fgos-workflow --test propose`, `cargo test -p fgos --test all workflow_verbs`,
`cargo test -p fgos-coding --test all plan_check`, plus `fgos coding test run --base <branch point>`. Pass: propose on
a plan missing its Non-goals section is refused `plan-contract-broken` naming the section; a valid plan's proposal has
`intent` equal to its sections and its question shows the outcome.

## Rollback

Revert the phase commit; propose returns to the unchecked plan and counters-only proposal.
