# Phase 14: Doctor remaining time

Row: rest of p-eiwz6yypdg. Discussion §3 row 3. Capability: `code:implement`. Criterion 12 is debt-ok.

## Inputs
- `reports/m0-doctor-memory.md` (spawns after phase 1), phase-11 report of the speed plan (seat-binding host spawns,
  `lock-status`, `getMainFgosDir`).
- `apps/fgos/src/wiring/doctor/**`, `src/state/runtime-coordination.mjs` (`getMainFgosDir`).
- `plans/261209-0854-heads-records-and-doctor/reports/closing.md` is authoritative for p-eiwz6yypdg's state: doctor
  measured 51.5 s, fixes landed in `1b444781d2` but not re-measured on a release. Keep the row open (no close in
  phase 15) until a release carrying `1b444781d2` is measured against the row's target.

## Footprint
`apps/fgos/src/wiring/doctor/**`, `src/state/runtime-coordination.mjs`,
`plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md`,
`changelog.d/261207-1719-umbrella-doctor-time.md`.

## Steps
1. Measure doctor wall time and spawns on rc2 (`strace -f -c` or the doctor's own row timings).
2. Fix the costs that stay inside an existing row or helper (repeated host spawns, repeated `getMainFgosDir`
   resolution); extend the touched row's existing test where behaviour changes.
3. Record the time against the 12 s target in `reports/m2-doctor-time.md`; whatever remains is named debt.

## Verify
`cargo test -p fgos doctor` green; the report states the measured time and the 12 s target.

## Rollback
`git revert` the phase commit.
