# Phase 6: Integration and closing gate

Capability: `code:test`. Runs on the plan branch after phases 1-5 are merged into it.

## Inputs

- `plan.md` acceptance criteria 1-6; `reports/plan-output-before-after.md` from phase 3.

## Footprint

plans/261219-2224-coding-toolchain-port-rust-first/reports/integration.md

## Steps

1. Refresh the plan branch against main per the coding domain doctrine.
2. Re-run phase 3 step 1's `fgos coding test plan --json` commands on the combined tree; compare with the "before"
   output.
3. Run each acceptance criterion's named command; write the command, its result and the commit into the report.
4. `fgos coding authority check --diff <branch point>`.
5. Closing gate: `fgos release check --worktree <plan worktree>`; record `noNewRed` and any trunk-red origin.

## Verification

- Pass: every criterion's command passes, the plan JSON is unchanged, authority check passes, `noNewRed` is true.

## Rollback

Nothing to undo: this phase writes only its report.
