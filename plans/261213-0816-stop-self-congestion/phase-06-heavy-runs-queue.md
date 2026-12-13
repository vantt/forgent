# Phase 6: heavy test runs queue on the full-suite lock

Parked: reviewed and committed on its branch (see reports/lead-261214-0039-wave-1-review-dispositions.md), but the land door refuses git-output-limit at prepare; lifts: supervisor

## Inputs

- Owner decision 2A (2026-12-13, question 2 records it). The machine has 24 cores, 30 GB of RAM, a full swap, a load
  of up to 233, and about 25 agent processes. Heavy jobs must run one at a time through the existing machine-wide
  queue, not a new one.
- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-3-tests.md` section 1, which describes the
  machine-wide one-at-a-time queue, and section 3, which shows the release check running `test-affected run` and its
  node part selecting about 377 files.
- Code:
  - `scripts/lib/full-suite-queue.mjs` (the `full-suite` holder lock, which waits with no limit and polls every 2 s;
    `QUEUE_HELD_ENV`, `QUEUE_SWITCH_ENV`);
  - `scripts/run-tests.mjs:1071-1200` (`queueAfterStaging` is taken only by a full run; `runChosenTests` takes none);
  - `scripts/test-affected.mjs:200-240` (`run`: a node child through `run-tests.mjs` with chosen files, then
    `spawnSync('cargo', ['test', ...])` with no queue).
- Lock row: `packages/holder-lock/contracts/lock-registry.v1.json`, `full-suite` (lease, machine scope, rank 80).
- `.fgos/config.yaml` `release.checks`. The release check runs both parts of `test-affected run` as children of the
  gate, with `FGOS_*` variables stripped, so those children take the queue themselves.

## Footprint

`scripts/lib/full-suite-queue.mjs`, `scripts/run-tests.mjs`, `scripts/test-affected.mjs`,
`test/scripts/full-suite-queue.test.mjs`, `test/scripts/run-tests.test.mjs`.

## Steps

1. **One heavy rule, in the queue module.** Export `isHeavyRun({ nodeFiles, rustScope })` from
   `full-suite-queue.mjs`, with two named constants: `HEAVY_NODE_FILES = 100`, and `HEAVY_CRATES = 6` or the whole
   workspace. A full run is always heavy. Do not add a config key: this is the repository's own harness. If a later
   owner wants it configurable, that is a separate item.
2. **`run-tests.mjs` chosen runs.** When the chosen file count is heavy, take `acquireFullSuiteQueue` after staging,
   as the full run does (reuse `queueAfterStaging`'s pattern; do not write a second acquisition), and release it at
   exit. Small chosen runs stay unqueued.
3. **`test-affected.mjs run`.** Compute the plan first, then take the queue once if `isHeavyRun` says so. Hold it
   across both the node child and the cargo child, and pass `FGOS_FULL_SUITE_QUEUE_HELD=1` to the node child so that
   `run-tests.mjs` does not wait on its own parent. Do not change selection, rerun or metrics logic: those belong to
   the sibling plan `261213-0816-narrow-test-evidence`. Keep the change to the acquisition and the env, so the sibling
   can rebase cleanly.
4. **The waiting line names the holder.** Reuse `holderText`, so a queued `test-affected` run prints the same
   "another full-suite run holds the machine-wide queue (pid N) -- waiting" line.
5. **Tests.**
   - `test/scripts/full-suite-queue.test.mjs`: "isHeavyRun calls a 100-file chosen run and a whole-workspace rust
     scope heavy, and a 5-file run light".
   - `test/scripts/run-tests.test.mjs`: "a heavy chosen run waits on the full-suite lock and a light one does not";
     "a test-affected heavy run holds the queue across node and cargo and its node child does not queue again". Use
     the existing injected `queue` / `lockRoot` seams, and no real suite.

## Verify

```bash
node scripts/run-tests.mjs test/scripts/full-suite-queue.test.mjs test/scripts/run-tests.test.mjs
```

Pass: green.

## Rollback

`git revert` the phase commit. `FGOS_FULL_SUITE_QUEUE=off` already skips the queue as an operator escape. Do not use
it in tests.
