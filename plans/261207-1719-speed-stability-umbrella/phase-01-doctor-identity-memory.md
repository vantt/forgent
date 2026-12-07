# Phase 1: Doctor identity row and memory under 4 GB

Rows: p-724nd5ouro, spawn part of p-eiwz6yypdg. Discussion §3 rows 3, 14. Capability: `code:implement`.

## Inputs
- `apps/fgos/src/wiring/doctor/identity.rs` (`judge_rows`: `identity-shared-directory` calls `shared_directory_row(root)`
  with the clone root; every sibling passes `state_root`).
- `apps/fgos/src/wiring/identity_log.rs` :167-193 (full event-store read, the other memory suspect).
- `plans/261205-1653-stabilize-speed-resources-and-flaky-tests/reports/phase-11-measurements.md` (56.4 s, 13 441
  spawns, 10 578 `ssh-keygen`).
- `docs/platform/identity/spec.md`.

## Footprint
`apps/fgos/src/wiring/doctor/identity.rs`, `apps/fgos/src/wiring/identity_log.rs`,
`plans/261207-1719-speed-stability-umbrella/reports/m0-doctor-memory.md`,
`changelog.d/261207-1719-umbrella-doctor-identity.md`.

## Steps
1. Measure first, on a worktree build (`npm run fgos:dev -- doctor --json`): peak RSS and spawn counts under
   `systemd-run --user --scope -p MemoryMax=4G`, once as is and once with the `identity-shared-directory` row
   skipped locally (not committed). Record both in `reports/m0-doctor-memory.md`.
2. Make the row read the state root like its siblings, so the fold recognises this machine's own events and caches
   them as verified. Do not write `identity/` or `tmp/signing-*` into the clone root.
3. If step 1 shows the memory is the event-store read, bound that read in `identity_log.rs` (stream, not collect)
   inside the existing function; no new module.
4. Extend the row's existing unit test (inline `#[cfg(test)]` in `identity.rs`): a state root distinct from the clone
   root, events signed by this machine, second run spawns no `ssh-keygen` for them.
5. Write the changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos identity` green; `systemd-run --user --scope -p MemoryMax=4G npm run fgos:dev -- doctor --json`
exits 0; the report names the memory user and the spawn count before and after. Pass: all three.

## Rollback
`git revert` the phase commit.
