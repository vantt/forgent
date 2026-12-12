---
id: p-eiwz6yypdg
title: Some legacy calls still spawn the host or Git many times (Host surface, performance, priority medium)
status: done
priority: P2
area: host-surface
created: 2026-11-17
---

# Why

Measured at the T9 baseline and not changed by it: the seat-binding doctor rows spawn the host 98 and 84 times, `fgos lock-status` takes 349 ms, and `getMainFgosDir` starts five Git processes. Doctor takes about 15 s in a release root against a 12 s target. S4 measured the doctor in the host (release build, 15 runs, median, 2026-11-17, through the activated shim): in a fresh project `fgos doctor --json` 4.36 s (4.65 s on the base release that ran it in Node) and `--fix` 5.14 s (4.86 s; one Node rows-bridge call for the checks and three for the fix segments, four in all); in a clone of this repository `--json` 3.80 s (4.08 s) and `--fix` 25.2 s (24.6 s; single runs range from 5.9 s to 25.7 s on both releases, so one step of about 20 s comes and goes in both). The seat-binding rows still run in Node until S5.

# Done when

Each of the three is measured before and after on one load class and brings the call count to one per fact; `fgos doctor` reaches the 12 s target or the owner accepts the figure.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Update (plan 261209-0854-heads-records-and-doctor, phase 4): `fgos doctor --json` measured at a mean of 51.5 s and 1.27 GB peak (`reports/doctor-measure.md`). Two fixes in `1b444781d2`: `delivered-not-on-trunk` makes one `for-each-ref` call instead of one Git run per work item, and the event store `status` verifies each ref history once. The after-time is an estimate of about 28-31 s against the 12 s goal, not re-measured, because every release is held by owner question q-jwwi3gcfrr (`reports/doctor-final.md`). Next causes: `event-store-open-root` facts (4.1 s), `git-repository-config` (3.1 s), the non-walk part of `status`. Stays proposed; re-measure after the next release.

2026-12-12, plan 261207-1719-speed-stability-umbrella: 288550ad0c (identity-row spawns); the remaining doctor time is measured in reports/m2-doctor-time.md and stays named debt (criterion 12, debt-ok: 140 s against 12 s, Wal::scan); landed in afffec011d, released in v0.2.0-rc.22 (a3c6726463, sha256:ea63f9d9).
