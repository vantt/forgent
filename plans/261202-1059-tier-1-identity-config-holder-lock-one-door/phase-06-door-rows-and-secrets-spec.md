# Phase 6: Door rows and the secrets spec line

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-gikx34d7bh`, `p-5qpb7pas5b`; scan defect D-T1-1.

## Inputs

- `plan.md` Outcome 7, criterion 8.
- The two rows under `plans/backlog/`; phase 0 ("door-row owners") of draft plan `plans/261124-1026-harden-next-round/`.
- `grep -h '^retiredBy' packages/component-authority/model/doors/*.yaml`: the prose lines in
  `agent-hook-table.yaml`, `derive-executor-facts.yaml`, `process-facts-proc.yaml`,
  `node-callers-reach-execution-only-through-its-seam-never-into-the-node-execution-closure.yaml`, and
  `global-fgos-directory.yaml` (its debt reason names `p-n22bigucgp`, its `retiredBy` names `S7`).
- `event-store-maintain-policy.yaml` (`sync_due`; the function is `packages/event-store/rust/src/lifecycle.rs:68`)
  and `packaging-doctor-judgments.yaml` (`version_row`, `launcher_row`, `curl_row`; the functions are in
  `apps/fgos/src/wiring/doctor/packaging.rs`).
- The `NAMED_DOOR_DEBT` guard in `test/architecture.test.mjs` (read only).
- `docs/platform/secrets/spec.md` header (lines 5-18) and `packages/secrets/` (the crate) and its consumer in
  `packages/execution/engine/Cargo.toml`.

## Files it may write

The seven door rows named in the plan's phase table, `docs/platform/secrets/spec.md`, and its report.

## Steps

1. Rewrite each prose `retiredBy` to start with exactly one owner (a live plan, a phase, or a `p-` id), with the prose
   after it. Point no row at a closed plan or a report; where the named owner is closed, name the open row that holds
   the rest, or open one through the secretary and record it.
2. Replace the four generic patterns with patterns that match only the owning function (its full signature or a
   path-anchored form). Keep the allowed counts true.
3. Correct the secrets spec "Implementation" line to what main has (crate, size, consumer). Leave "Design status"
   unsigned; signing is the owner's.
4. Tell the planner of `261124-1026` in the report that its phase 0 is met here.

## Verify

`node --test test/architecture.test.mjs` passes, with the `NAMED_DOOR_DEBT` guard green; `grep -h '^retiredBy'
packages/component-authority/model/doors/*.yaml` matches criterion 8.

## Rollback

Revert the phase's merge commit.
