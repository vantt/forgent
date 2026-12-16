# Phase 1c: Commit beacon in holder-lock

Layer: T2–T3 session (holder-lock). Size: 0.5 agent session(s). Depends on: 1b. Wave 4.

Retires: nothing yet; the Node writer goes in 5o.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 B
- packages/holder-lock/rust/src/status.rs (`parse_beacon`, :765-830)
- src/runner/main-checkout-activity.mjs
- .githooks/pre-commit:816-882

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/holder-lock/rust/src/beacon.rs`
- `packages/holder-lock/rust/src/status.rs`
- `packages/holder-lock/rust/src/route.rs`
- `packages/holder-lock/rust/tests/beacon.rs`
- `packages/holder-lock/contracts/internal-route.lock-fd.v1.json`

## Steps

1. Split the beacon reader out of `status.rs` into `beacon.rs` and add the writer: judge-write and clear-own, with this fail table as tests: same writer passes; other writer in window refuses; corrupt or unreadable file fails open (as today); a failed write warns and passes (as today, `.githooks/pre-commit:876-882`); identity or lock errors refuse.
2. Expose both as ops of the existing `fgos internal lock-fd` route (no new verb); extend `internal-route.lock-fd.v1.json`.
3. Change no caller: `.githooks/pre-commit` and `bin/fgos.mjs` keep the Node writer until 5o. The hook runs the activated host (`core.hooksPath` is main's `.githooks`), so the switch waits until a release carrying the op is active; the Rust op ships at least one release ahead.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-holder-lock beacon`
- `cargo test -p fgos --test internal_lock_routes`

## Outcome (2026-12-14)

- `packages/holder-lock/rust/src/beacon.rs`: `parse_beacon`, `read_beacon`, `judge_beacon`, `write_beacon`,
  `clear_beacon_if_own`, `judge_and_write` (the hook's step: judge, then write only when allowed) and `beacon_path`.
  `status.rs` reads the beacon through it. The write goes through `fgos_durable_file::replace_durably` (the one
  atomic-replace door) instead of a hand-rolled temp-and-rename.
- Route: `fgos internal lock-fd --protocol 2 --beacon-judge-write <fgosDir> --writer <id> --window-ms <ms>
  [--writer-source <text>]` (allow exit 0, refuse exit 10, warnings listed) and `--beacon-clear-own <fgosDir>
  --writer <id>` (cleared, no-beacon, not-owner, corrupt). A missing writer or window is a usage error (exit 2), so a
  hook without an identity refuses. No caller changed.
- Owning proof: `packages/holder-lock/rust/tests/beacon.rs` (contract vectors, moved from a `status.rs` unit test;
  the judge table; write and refused write; corrupt fails open; unreadable and failed write warn and allow; clear
  only by its writer). Wiring proof: `the_beacon_modes_judge_write_and_clear_the_commit_activity_beacon` in
  `apps/fgos/tests/internal_lock_routes.rs`.
- Verify: `cargo test -p fgos-holder-lock beacon` and `cargo test -p fgos --test internal_lock_routes` pass.

Deviations:
- Outside the footprint: `lib.rs` (module), `Cargo.toml`/`Cargo.lock` (durable-file dependency), the beacon door row
  (the reader moved from `status.rs` to `beacon.rs`; tests name the path through `beacon_path`), the beacon contract's
  reader list, holder-lock spec §14's beacon paragraph, and the route wiring test.
- Warnings: an unreadable beacon gives one warning (it is overwritten), not a read warning and a corrupt warning.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. The beacon file stays v1.
