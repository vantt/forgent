# Phase 7: The event-store gate items get their measurements

Parked: the --cli-append bench (landed at d8918b74ee) must run from a host shell, because fgctl init refuses inside agent PID namespaces (git-predecessor-writer-live); criterion 8 waits on that run; lifts: q-j2u4g4rmhe

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-4cwsrjwf5f` (core), `p-ban7xykmtf` and
`p-ychq22hffn` (debt-ok).

## Inputs

- `plan.md` Outcome 7, criteria 8 and 9; the three rows (Done when, Notes).
- `docs/platform/event-store/spec.md` §23.2 status table (item 8 part a measured: p95 43.5 ms at 20 sessions
  in-process; part b unmeasured; item 5 local bare remote only; items 9 and 10 Linux ext4 only).
- `scripts/event-store/v-spawn-bench.mjs` (the in-process bench; extend it, no second harness);
  `scripts/event-store/forge-probe.sh`, `power-loss.sh`.

## Files it may write

`scripts/event-store/v-spawn-bench.mjs`, `docs/platform/event-store/spec.md` (the §23.2 table and its Implementation
line only), and its report.

## Steps

1. Add a CLI mode to `v-spawn-bench.mjs` that appends through the `fgos` CLI at 1, 10 and 20 concurrent sessions in a
   throwaway store, and record p50 and p95 against the §23.2 budget in the report. Cite it in the table; a missed
   budget opens a row with `fgos backlog add`.
2. Do not run `forge-probe.sh` (it needs the owner's forge credentials) or the non-Linux runs (no such hosts). Mark
   items 5, 9 and 10 in the table as waiting on those rows, and write in the report what each needs.

## Verify

`node --test test/scripts/doc-health.test.mjs`; the bench run in the report. Pass condition: criterion 8;
criterion 9 is named debt.

## Rollback

Revert the phase's merge commit.
