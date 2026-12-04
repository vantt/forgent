# Phase 15: Where the CLI's per-call time goes for move and settle (read only)

Capability: `code:review`. Wave 1. Row: `p-4cwsrjwf5f` (stays open). Owner direction 2026-12-04 12:2x: no council,
option A in Rust; this phase decides whether that move is worth planning. It changes no code.

## Inputs

- The 2026-12-04 bench: commit `17a347fef9` (`scripts/event-store/v-spawn-bench.mjs`), its result
  `/var/tmp/r/cli-bench-3.json` on fg-server2, and the p95 table it fed in `docs/platform/event-store/spec.md` section
  23.2 (item 8 part b: move misses at 1, 10 and 20 sessions, settle at 10 and 20).
- The baseline rows and the 2026-10-24 seal hand-off in spec section 23.2 (move spent its time in Node start, host
  resolution, git children and `fsync`: `plans/reports/phase-lead-261023-2250-work-cli-move-overhead.md`).
- D-ADR0082 section 6 (the Work store frozen as history), in `docs/platform/runner/decisions/h-36d872fbb0e5.md` near
  2044; which verbs `move` and `settle` (`return`) are and which store they append to (`bin/fgos.mjs` Work arms, the
  route data in `packages/host-runtime/contracts/command-routes.json`).
- The phase must not run on another machine without the bench file: if it is missing, rerun the bench with the
  arguments recorded in `plans/261203-1922-tiers-0-3-late-rows/reports/` (phase 7), from a scratch directory under
  `${TMPDIR:-/tmp}/fgos-work/`.

## Files it may write

Its report under `plans/261204-1134-tiers-0-8-late-rows/reports/` only.

## Steps

1. Split each verb's per-call time at 1, 10 and 20 sessions into Node start and module load, host resolution, the lock
   wait, the append and its `fsync`, and the rest. Use the bench data first; where it does not separate them, time one
   call with the existing trace or an `strace -c`/`--cpu-prof` run on a scratch store, never on the project store.
2. State whether `move` and `settle` append to the Work store frozen by D-ADR0082 section 6, and whether either verb is
   still called by live heads or leads (search the skills under `core/skills/` and the runner).
3. Verdict, one line: **go** when most of the time is Node start and load and both verbs stay live; otherwise **stop**.

## Verify

The report has the table of step 1, the answer of step 2 with file and line, and the verdict. A stranger can rerun step 1
from the report.

## Exit

- **go:** the lead asks the supervisor (`fgos supervisor raise --kind coordination-help`) for this plan's planner to add
  the Rust move as a following phase; it is not written here because its shape depends on step 1.
- **stop:** the lead records the verdict in the row's Notes at close and asks the secretary to put the owner question
  (the time is not where option A helps, or the verbs belong to the frozen store).
