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

## Done ahead on `plan/harden-next-round-side` (2026-12-15)

- `packages/questions/rust/src/free_text.rs` holds the template check (part labels, NFC, letter boundary, per-stage
  required parts, the template text) and the AskUserQuestion verdict over the turn's text; reading the transcript tail
  is the wiring's. `packages/questions/contracts/decision-question-vectors.v1.json` records 96 check cases and 30 hook
  answers from the Node check and hook before deletion (generator kept out of the tree).
- `fgos hook decision-question` is a native hook kind (`apps/fgos/src/wiring/decision_question_hook.rs`,
  `HookKind::DecisionQuestion`, `native_subcommands` of `hook`); argv and protocols unchanged. `bin/fgos.mjs`
  `handleHook` now only names the native kinds.
- Deleted: `src/runner/hook.mjs`, `scripts/decision-question-hook.mjs`, `test/scripts/decision-question-hook.test.mjs`
  (owned now by `packages/questions/rust/tests/free_text.rs` for the check and `apps/fgos/tests/decision_question_hook.rs`
  for every recorded hook answer as a process; panic per format: unit test in the wiring module).
- Outside the footprint: `changelog.d/261214-2000-harden-5l.md`; the questions spec §8 names the hook; reading-map,
  executor-model and vision drop the deleted file; the packaging spec decision row pins it (`78869105f`); census rewritten.
- Verify: `cargo test -p fgos-questions free_text` 3/3; `cargo test -p fgos --test decision_question_hook` 1/1;
  clippy `-D warnings` clean on both crates; run-one `test/cli/hook-native-kinds.test.mjs test/setup/agent-hooks.test.mjs
  test/rust-host/command-routes.test.mjs test/architecture.test.mjs test/cli/fgos-manifest.test.mjs` 119/119;
  authority check 0 new.

**Remaining after 5h and 5m:** delete `src/state/decision-question.mjs`. Its callers are Work files: the `ask` validator
in `src/state/status-fsm.mjs` and `src/state/store.mjs` (5h deletes `ask`, 5m the store), and
`src/intake/discovery.mjs`, `src/intake/plan.mjs` (5g). When the last goes, delete the module and drop it from
`test/node-files-baseline.txt`; the questions spec §8 sentence naming the Node copy goes with it. Then mark 5l done.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
