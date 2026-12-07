# M2 doctor time against the 12 s target (phase 14)

Measured 2026-12-07 on a worktree dev build (not rc2: rc2 is not built yet; the dev build is unoptimised, so absolute
numbers are pessimistic), on a loaded host (load average 12, swap full). The host binary was run directly with the
launcher's `FGOS_*` variables, because `npm run fgos:dev` first stages 760 MB twice. Per-group times come from a
temporary log (reverted).

| Run | Wall | Peak RSS |
|---|---|---|
| `fgos doctor --json`, whole | does not finish: killed at the 4 GB cap in the event-store group (see `m0-doctor-memory.md`) | 4 GB |
| same, event-store group skipped | 140 s, exit 0 | 390 MB |

Group times with the event-store group skipped: git 63 s, identity 22 s, documentation 6 to 10 s, execution 4 s,
confinement 2 to 5 s, terminal 1 s, the rest under 1 s. The remainder of the 140 s is the bridged Node rows.

Against the 12 s target the measured time is 140 s (without the event-store group), so the target is not met.

## Fixes made in this phase

None. The three costs the phase names were checked against the measurement:

- Seat-binding host spawns, `lock-status` and `getMainFgosDir`: none shows up as a group over 1 s. `holder-lock` is
  0.2 s and `lock-kernel-semantics` 0.2 s. They are not where the time is.
- The two groups that carry the time, git (63 s) and identity (22 s), spend it in the git operation journal scan
  (`packages/git/rust/src/wal.rs`, `Wal::scan` and `compacted` over 158 987 ledger files, run several times per doctor)
  and in the event-store read (`packages/event-store/rust/src/order.rs`). Both are outside the footprint of
  `apps/fgos/src/wiring/doctor/**` and `src/state/runtime-coordination.mjs`.

## Named debt

1. `packages/event-store/rust/src/order.rs:178`: materialised concurrent-pair list, quadratic memory, unused by
   `diagnostics::status` (memory blocker, criterion 1).
2. `packages/git/rust/src/wal.rs` `Wal::scan`: validates every compacted-ledger file on every call; a doctor run calls it
   several times (63 to 83 s). Share one scan per run, or count ledger files without decoding them when only the
   count is wanted. Related to the git compaction work of phase 10.
3. Identity group 22 s: not bisected below the group.
