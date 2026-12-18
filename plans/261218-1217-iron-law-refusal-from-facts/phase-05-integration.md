# Phase 5: Integration: the combined tree passes the closing gate

Capability: `code:test`.

## Inputs

- `plan.md` of this directory: acceptance criteria 1 to 6, Unattended run, Phases (census and overlap notes).
- The plan branch with phases 1, 2, 3 and 4 merged.

## Footprint

`packages/git/contracts/mutation-census.v1.json`, `plans/261218-1217-iron-law-refusal-from-facts/reports/`.

## Steps

1. On the plan branch, refresh against `main` per the coding doctrine (`domains/coding/AGENTS.md`, Pre-land
   verification). If `261218-1049-merge-consent-plan-footprint` has landed, resolve the text conflict in
   `human_gate.rs`, `land.rs` and `supervision_verbs.rs` by keeping its approved-scope consent and this plan's removal
   of the Iron Law; keep OSP phase 14's `routing.rs` tests (on main since `2cff766ed6`) and this plan's one land argv test. On a
   conflict in the mutation census or a skill render, take the target's copy.
2. Run `verify.regenerate.run` once on the combined tree and commit what it changed (the census, the renders).
3. Run every verify command of phases 1 to 4 on the combined tree, exactly as written; each test command must report
   more than 0 passed.
4. Run `rg -n "acknowledge.iron.law|iron-law-unacknowledged|IronLaw|iron_law|ironLaw" -- apps packages domains core .agents .claude plugins scripts`
   and check every hit is one of: the retired rows and golden cases of phase 2, the recorded fixture
   `packages/workflow/contracts/propose/propose.v1.json`, or none. Then run `cargo test -p fgos-workflow --test
   propose` (the fixture still names the renamed reference as recorded input).
5. Run `fgos coding plan check plans/261218-1217-iron-law-refusal-from-facts`, then the closing gate:
   `fgos release check --worktree <plan worktree>`; no new red against the branch point.
6. Write the closing report `reports/lead-<date>-closing-report.md` with the gate result, the red and green lines
   of each phase, the live-proof follow-up of criterion 6 (owner: supervisor), and, under `## Named debt`, anything a
   `debt-ok` path or risk 2 left; ask the secretary for the backlog rows.

## Verify

`fgos release check --worktree <plan worktree>` shows no new red against the branch point; step 4 shows no live use.

## Rollback

Nothing to undo in this phase beyond its regenerate commit; the plan's rollback is one revert of its land commit.
