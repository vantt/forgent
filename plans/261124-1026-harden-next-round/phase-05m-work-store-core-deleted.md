# Phase 5m: Work store core and rebuild deleted

Parked: waits for the gate door plan, which edits or depends on files this phase deletes or rewires (plan.md, revision 2026-12-14); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (store). Size: 2 agent session(s). Depends on: 5l. Wave 33.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: route `rebuild`; Node ~5,400 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-7, §5 Q6

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/state/`
- `src/verbs/events/`
- `src/setup/doctor-bridge.mjs`
- `scripts/`
- `test/cli/helpers/fgos-cli-harness.mjs`
- `test/state/`
- `test/event-store/`
- `packages/event-store/contracts/consumers.v1.json`
- `packages/holder-lock/contracts/lock-registry.v1.json`
- `packages/component-authority/model/doors/read-and-clear-a-hot-mutex-record.yaml`
- `packages/component-authority/model/doors/footprint-write-scope-overlap-rule.yaml`
- `packages/component-authority/model/components.yaml`
- `packages/work-state/rust/src/work_source.rs`
- `apps/fgos/src/wiring/metrics_sources.rs`
- `bin/fgos.mjs`
- `packages/host-runtime/contracts/command-routes.json`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-5m.md`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Delete the Work store core (`store`, `replay`, `work`, `status-fsm`, `work-event-store`, `consumer-event-gate`, `hot-lock`, `event-log`) and `rebuild` (fold into native `events` if a caller remains, else delete).
2. Repoint the event-store tests that used the Work consumer to another consumer; drop `cachePath`/`rebuildModule` of Work from `consumers.v1.json` (event types stay registered); retire the `state.json` channels of `WorkSource`.
3. Close `read-and-clear-a-hot-mutex-record` (Rust `hot_record.rs` only) and the last Node entries of `footprint-write-scope-overlap-rule`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm test`
- `cargo test --workspace`
- `fgos authority check --all`
- `rg -n "src/state/" src bin scripts` prints only domain-registry leftovers

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. `.fgos/cache/state.json`, `event-history.json`, `locks/state.hot` are left on disk unchanged.
