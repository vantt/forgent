# Phase 2: Prove or correct case inheritance across phase worktrees

Row `p-tdbr3heele`. Wave 1.

## Inputs
- `packages/workflow/rust/src/inherit.rs` (`inherit_from`, `inherit_candidates`), and `packages/workflow/rust/tests/case_state.rs` section 4 (`inherit_from_refuses_each_moved_condition_by_name_and_takes_over_only_what_may_be`, ~line 1366): the existing owning proof of the refusals and take-over.
- `docs/platform/workflow/spec.md` RUL-WF-31; `core/skills/fgos-lead/SKILL.md` lines about the frame approved once per plan and `--inherit`; `core/skills/_shared/plan-contract.md` Execution bullet ("every other phase's case continues it with `--inherit`").
- `packages/run-supervisor/contracts/head-request.v1.json` `workflow start` (own-worktree rule).
- Prior art: `git log -S'inherit' -- packages/workflow` and the retired `case-inherit.mjs`.

## Footprint
`packages/workflow/rust/tests/case_state.rs`, `core/skills/fgos-lead/SKILL.md`, `core/skills/_shared/plan-contract.md`, `docs/platform/workflow/spec.md`, and the regenerated skill surfaces (`npm run build:skills`).

## Steps
1. Facts: what does `--inherit` take over? Milestones from a closed same-guide, same-request, same-base case; it carries no owner approval. The owner's frame approval is the lead's question, not a case fact. Write down which sentence of the skill and of the contract says otherwise.
2. Note the ordering consequence: a source case must be closed (`inherit-source-open`), so parallel phases of one wave cannot inherit from a sibling that is still open; only a later wave (or a case opened after the judge/validate case closed) can.
3. Extend the existing test (do not add a second one for the same behaviour): two successor cases from `<plan dir>-p01` and `<plan dir>-p02` over one closed source each take over the same milestones; the open source refuses. If the test runner shows it passes without code change, that is the proof; if the code refuses, stop and report (no code change in this plan).
4. Correct the three texts to what the code does (frame approval stays a lead question per plan; `--inherit` is for a later-wave case after the source case closed). Regenerate skills.

## Verify
`cargo test -p fgos-workflow --test case_state inherit`, `npm run build:skills` shows no drift, plus `fgos coding test run --base <branch point>`.

## Rollback
Revert the commit (test and text together).
