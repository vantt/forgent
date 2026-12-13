# Phase 1: Fast-lane rules as data and the plan check

Waits on owner question 1 (`reports/question-1.json`). Serves acceptance criteria 1 and 6.

## Inputs

- `plan.md` of this plan (Outcome, criteria 1 and 6, Authority map).
- `core/skills/_shared/plan-contract.md` (all) and `core/instructions/ready-plan-runs-unattended.md`.
- `scripts/plan-contract-check.mjs` (`checkPlanDir`, `checkPhaseTable`, `checkAuthorityMap`, `checkUnattendedRun`,
  `ANSWERED_STATES`) and `test/scripts/plan-contract-check.test.mjs`.
- `packages/supervision/contracts/plan-vocabulary.v1.json` and its Rust reader (`rg -n plan-vocabulary packages/supervision/rust`).
- `land.regenerate.files` in `.fgos/config.yaml` (read through `fgos config get land.regenerate.files --json`).

## Files this phase may write

`packages/supervision/contracts/plan-vocabulary.v1.json`, `scripts/plan-contract-check.mjs`,
`test/scripts/plan-contract-check.test.mjs`, `test/scripts/fixtures/fast-lane-plan/**`,
`core/skills/_shared/plan-contract.md`, `core/instructions/ready-plan-runs-unattended.md`.

## Steps

1. Add to `plan-vocabulary.v1.json`: `"lanes": ["fast"]` and `"fastLane": { "maxPhases": 1, "maxFiles": 6,
   "guarded": [...] }` with the guarded globs `**/contracts/**`, `packages/component-authority/model/**`,
   `core/instructions/**`, `docs/platform/platform-foundations.md`, `core/config-schema/**`, `.fgos/config.yaml`,
   `packages/execution/engine/src/confinement/**`, `src/session-host/head-grants.mjs`, `.github/**`, `.githooks/**`.
   Run `cargo test -p fgos-supervision` once to prove the Rust reader still parses the file (it must ignore or accept
   the new keys; if it denies unknown keys, stop and widen to its reader file through the lead).
2. Write the golden fixture `test/scripts/fixtures/fast-lane-plan/plan.md` and `phase-01-*.md`: the exact text the
   fast-lane door of phase 2 will render from a row (frontmatter `contract`, `title` = row title, `lane: fast`,
   `status: running`, `priority`, `blockedBy: []`, `base`, `host`, `lead`, `source: [<row>]`, `footprint:
   [plans/<dir>/**]`, `created`; body: Outcome = the row's Why, one criterion `[core]` = the row's Done when plus one
   `[core]` "the land gate passes with the tests the lead names", Non-goals, Authority map with one row naming the
   row's `area`, the one-phase table, Unattended run with host step `fgos land <branch> --test <path>` by `lead`,
   Cleanup `Standing rule.`, Beyond the rule `None.`, Split one sentence, Owner questions `None.`, Risks and rollback).
   The phase file is the fast-lane brief: read the row, widen, one unit, one review, land, done, escalate.
3. In `plan-contract-check.mjs`, for a plan whose frontmatter has `lane` (any status): refuse a `lane` not in
   `VOCABULARY.lanes`; for `fast`, add errors starting `fast-lane:` for more phase rows than `maxPhases`; more code
   paths than `maxFiles` (code paths = footprint entries outside `plans/<own dir>/` and outside
   `land.regenerate.files`, read once through the config door the script already uses or the host's `config get`); a
   glob code path; a code path matching a `guarded` glob or any `plans/` path outside its own directory; any
   `declare:` row in the Authority map; a Beyond-the-rule table. Reuse the existing glob matcher of the script
   (`rg -n "glob|minimatch|matchesGlob" scripts/plan-contract-check.mjs src/portfolio`); add none.
4. Extend `test/scripts/plan-contract-check.test.mjs`: the fixture passes; one case per rule above fails with its
   `fast-lane:` error; a plan without `lane` is unchanged. Confirm the existing `ANSWERED_STATES` cases already prove a
   state other than `answered`/`acked` (such as a future `defaulted`) is not answered; add one case only if none does.
5. `plan-contract.md`: section 2 gains the `lane` key (optional; `fast` only; rendered by `fgos supervisor fast-lane`,
   never hand-written); section 3 gains one paragraph on the fast-lane rules and that the data lives in
   `plan-vocabulary.v1.json`.
6. `ready-plan-runs-unattended.md`: one paragraph: for a `lane: fast` plan the closing gate is its branch land
   (`fgos land <branch> --test <path>`) with the land gates on the diff; `fgos release check --worktree` is not run; the
   release still certifies the trunk.
7. Commit in the phase worktree.

## Verify

`node --test test/scripts/plan-contract-check.test.mjs` passes; `cargo test -p fgos-supervision` passes;
`node scripts/plan-contract-check.mjs --plan plans/261213-0816-fast-lane-and-unblocking` reports no new error other
than the pending q- ids.

## Rollback

Revert the phase's land commit; no plan carries `lane` before phase 2, so nothing else depends on it.
