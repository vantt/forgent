# Phase 7: the release gate seat queues instead of failing

Parked: reviewed and committed on its branch (see reports/lead-261214-0039-wave-1-review-dispositions.md), but the land door refuses git-output-limit at prepare; lifts: supervisor

## Inputs

- Owner decision 2A (2026-12-13, question 2 records it): the queue must wait instead of failing after 30 minutes.
- Backlog row `p-oltzcvhioi`. Its file is `plans/backlog/p-oltzcvhioi-*.md`; `fgos backlog show p-oltzcvhioi`
  answers `unknown-item` on the installed release, so read the file. The row is marked `done`: the holder naming and
  the "a release run yields to a waiting check" parts landed with plan `261208-1033-full-gate-green-under-load`
  phase 4. The fail-after-1800-s remains. `docs/history/backlog-execution-reconciliation/RECONCILIATION.md:1045`
  records "queue priority remains open".
- `docs/platform/run-supervisor/spec.md:197-199`: the release gate pool, `waitSec`, and the waiting marker.
- Code:
  - `packages/run-supervisor/rust/src/head_request.rs:2762` (`GATE_WAIT_SEC_DEFAULT = 1800`), `:2822`
    (`read_fresh_waiting(lock_root, wait_sec)`: freshness tied to `waitSec`), `:2954` (`gate_settings`), `:2983-3070`
    (`take_gate`);
  - `core/config-standard/release.yaml` (`release.gate.waitSec: 1800`), `core/config-schema/release.schema.yaml`
    (`waitSec`: integer, minimum 0, `global-only`).
- Owning tests: `packages/run-supervisor/rust/tests/head_request.rs` (lines ~1851, ~2259 and ~7045 configure
  `waitSec`).

## Footprint

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`core/config-standard/release.yaml`, `core/config-schema/release.schema.yaml`, `docs/platform/run-supervisor/spec.md`.

## Steps

1. **Unset means "wait in line".** In the standard, `release.gate.waitSec` becomes `null` (unset), and the schema
   accepts `integer | null`. `gate_settings` returns `Option<u64>`. With `None`, `take_gate` keeps waiting while the
   pool is full, and fails only on `gate-lane-unavailable` or `capacity-held` (unchanged). With `Some(n)`, the
   behaviour is exactly today's, `0` included. Delete `GATE_WAIT_SEC_DEFAULT`.
2. **Marker freshness no longer depends on `waitSec`.** A waiting check rewrites its marker's `since` every 10 s while
   it waits. `read_fresh_waiting` counts a marker as fresh when its `since` lies between 60 s behind now and a few
   seconds ahead. Name both numbers as constants. A crashed waiter's marker stops counting within 60 s, still with no
   liveness code.
3. **The waiting ticket stays current.** While it waits, the ticket is rewritten every 60 s with the holder (from
   `gate_busy_message`) and the seconds waited, so `fgos request result` shows a live queue position, not a silent wait.
4. **Tests** in `packages/run-supervisor/rust/tests/head_request.rs`:
   - "with waitSec unset a waiting check takes the seat when the holder frees it, however long it waited". The holder
     keeps the seat for 3 s, and the test asserts that no `gate-lane-busy` settles.
   - "a waiting marker refreshed by its waiter stays fresh past 60 s and a crashed waiter's marker stops counting".
   - Keep the existing `waitSec: 1` and `waitSec: 3` tests unchanged; they cover the bounded mode.
5. **Spec.** In `docs/platform/run-supervisor/spec.md:197-199`, describe the new default and the marker refresh. Add a
   decision-history entry dated 2026-12-13 (owner 2A, cause row `p-oltzcvhioi`, reverse: set `waitSec` to 1800 in the
   global config).
6. **Generated config docs.** If `land.regenerate` derives a reference from `core/config-standard`, do not edit the
   output by hand. Let the land regenerate it, and note this in the commit.

## Verify

```bash
cargo test -p fgos-run-supervisor --test head_request
cargo test -p fgos-config
```

Pass: green.

## Rollback

`git revert` the phase commit, or, on a running machine without a revert, set `release.gate.waitSec: 1800` in the
global config.
