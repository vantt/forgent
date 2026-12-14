# Phase 5l: decision-question hook native

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (questions). Size: 0.5 agent session(s). Depends on: 5k. Wave 32.

Retires: `hook decision-question` native; Node ~220 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-8
- src/state/decision-question.mjs
- src/runner/hook.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/questions/rust/src/free_text.rs`
- `packages/questions/rust/src/lib.rs`
- `packages/questions/rust/tests/free_text.rs`
- `apps/fgos/src/wiring/decision_question_hook.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `src/state/decision-question.mjs`
- `src/runner/hook.mjs`
- `scripts/decision-question-hook.mjs`
- `test/scripts/decision-question-hook.test.mjs`
- `test/cli/hook-native-kinds.test.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `bin/fgos.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Port the free-text check (part labels, NFC, letter boundary, per-stage required parts) to `packages/questions/rust/src/free_text.rs`; add the native hook kind `decision-question` (argv unchanged).
2. Delete the Node module, `src/runner/hook.mjs` and the hook script; move the test to `tests/free_text.rs` plus one wiring test.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-questions free_text`
- run-one `test/cli/hook-native-kinds.test.mjs test/setup/agent-hooks.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
