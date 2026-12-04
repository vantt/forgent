---
id: p-fkx5mdmt42
title: A unit resumed over edits an earlier attempt left in its writes passes but commits only the files it changed itself, silently leaving the rest uncommitted
status: dropped
priority: P1
area: runner
created: 2026-12-04
createdBy: lead:fgos-4uep@fg-server2
---

# Why

On 2026-12-04 (plan 261204-0825 tier 8, phase 5) attempt 1 of a code:implement unit edited src/runner/work-compat.mjs, its test and two specs, then died on a provider timeout. A second unit in the same worktree, told to finish from those edits, passed (unit-run-1796364671461-74d1eeb2, ticket c-11914-1796364670863) and the runner committed 384384f839 with only the report file it wrote; the four pre-existing edits stayed uncommitted and the run record names none of them. This looks like a regression of p-764oahrzmy and p-x6xff73pgh (both done): a passing run must commit or refuse by name a file dirty before it started.

# Done when

A unit that starts over uncommitted edits inside its writes either commits them after a passing round (recorded in its evidence) or refuses at launch by name; a passing verdict never leaves declared-writes edits uncommitted without naming them. One test owns the resumed-after-failed-attempt case.

# Notes

Workaround used: diff saved to plans/261204-0825-tier-8-delivery/reports/p05-uncommitted.patch and re-applied by a fresh unit in worktree 261204-0825-tier-8-delivery-p05b (85b3228c1e, landed fe73f22126). Related: p-764oahrzmy, p-x6xff73pgh.

Closed 2026-12-05 as a duplicate of p-vnqtytfaes (same title and same cause, already in plan 261204-2320), at the owner's order relayed by lead:SUPERVISOR. All work and evidence go on p-vnqtytfaes.

Dropped 2026-12-05 as a duplicate of p-vnqtytfaes (same incident, unit-run-1796364671461-74d1eeb2), which plan 261204-2320-stabilize-land-heads-units phase 6 carries. Owner order relayed by the supervisor 2026-12-05 06:10.
