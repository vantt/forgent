# Phase 5o: Low-layer Node facades deleted; scripts read through the host

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (low facades; T9 hand-over F1). Size: 1.5 agent session(s). Depends on: 5n. Wave 35.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 F1, §7, §8 Q2

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/holder-lock/`
- `src/event-store/`
- `src/config/`
- `src/observe/`
- `src/util/`
- `src/cli/`
- `src/native/`
- `scripts/`
- `scripts/lib/yaml.mjs`
- `.githooks/pre-commit`
- `package.json`
- `test/`
- `packages/component-authority/model/doors/`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `src/runner/main-checkout-activity.mjs`
- `bin/fgos.mjs`

## Steps

1. Delete `src/native/**` (except what bin still needs; `human-gate-door.mjs` goes once its callers are gone, else in 5p), `src/holder-lock/**`, `src/event-store/**`, `src/config/**`, `src/observe/**`, `src/util/**`, `src/cli/**` and their tests; the Rust owners carry the shared vectors.
2. Switch `.githooks/pre-commit` and the five `clearBeaconIfOwn` sites to the Rust beacon op shipped in 1c (by now on the activated release), delete `src/runner/main-checkout-activity.mjs` and its unit test, keep `test/e2e/main-checkout-activity-beacon.test.mjs` as the wiring proof; give every guard of the hook one named e2e proof (beacon, borrower check, fail-closed lock verdict, staged `.fgos` deletion guard). Repoint `scripts/run-tests.mjs`, `lib/test-deps.mjs`, `lib/test-file-watchdog.mjs`, `run-rust-dev-host.mjs`, `lib/full-suite-queue.mjs`, `git-one-door-scan.mjs` to host verbs or script-local code.
3. YAML for scripts (D-R10): a host verb with `--json` where one serves; else `scripts/lib/yaml.mjs` as the repo-tooling door (amend `yaml-parser-loads`).
4. Close the Node entries of `take-a-holder-lock-from-node`, `parse-cli-arguments`, `record-a-malformed-call`, `start-a-detached-event-store-child`, `read-*`, `write-a-yaml-*`, `process-*`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- `cargo test --workspace`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
