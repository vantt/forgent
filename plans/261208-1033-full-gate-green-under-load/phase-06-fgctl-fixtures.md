# Phase 6: fgctl fixtures: own PID namespace and explicit modes

Parked: the umask 002/022 suite runs need an unconfined seat; the gc-in-own-PID-namespace half is named debt (reports/phase-06-fgctl.md in its worktree); lifts: q-7ecqswecdn (an unconfined lead:SUPERVISOR seat on fg-server2).

Rows: p-k4tf5aerpc, p-5d2e1c9a.

## Inputs

- `test/rust-host/fgctl-upgrade.test.mjs:716` (gc case; fails `git-predecessor-writer-live: process scan
  incomplete` when an unrelated process on the machine hides its argv), `test/rust-host/fgctl-init-download-sources.test.mjs`,
  `test/rust-host/fgctl-init.test.mjs`, `test/runner/dispatch.test.mjs` ("codex's cli-bypass invocation consumes
  model placeholder" reads the machine's config).
- Row p-k4tf5aerpc notes: owner answer q-hpop5mji6y keeps a production scan scope or port out; `could_hold` in
  `packages/distribution/rust/src/git_gate.rs` (read only).
- `test/scripts/mailbox-live-confined.test.mjs` `HAS_WORKING_BWRAP` probe (read only): how tests detect a working
  namespace backend.

## Footprint

`test/rust-host/fgctl-upgrade.test.mjs`, `test/rust-host/fgctl-init-download-sources.test.mjs`,
`test/rust-host/fgctl-init.test.mjs`, `test/runner/dispatch.test.mjs`.

## Steps

1. gc case: run the fgctl process under test inside a PID namespace the test owns (`bwrap --unshare-pid` or
   `unshare --pid --fork --mount-proc`), so its quiesce scan sees only the test's own processes. No production
   option is added. Where no namespace backend works, the case reports its skip reason and the criterion stays
   named debt (debt-ok).
2. umask: re-measure first:
   `umask 002; node scripts/run-tests.mjs test/rust-host/fgctl-init-download-sources.test.mjs test/rust-host/fgctl-upgrade.test.mjs test/runner/dispatch.test.mjs`.
   Fix each fixture to create the directories it hands the Git component with an explicit mode, and make the
   dispatch case read a fixture config instead of the machine's. If the re-measure is already green, record that
   and change nothing for umask.
3. Record one run under umask 002 and one under 022 in `reports/phase-06-fgctl.md`.

## Verify

The four files pass under `umask 002` and `umask 022`; the gc case passes while another process with an unreadable
argv runs on the machine (the report says how that was arranged).

## Rollback

Revert the phase's commits.
