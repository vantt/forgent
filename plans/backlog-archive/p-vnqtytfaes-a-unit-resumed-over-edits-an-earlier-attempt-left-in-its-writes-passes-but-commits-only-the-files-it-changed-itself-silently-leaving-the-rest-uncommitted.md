---
id: p-vnqtytfaes
title: A unit resumed over edits an earlier attempt left in its writes passes but commits only the files it changed itself, silently leaving the rest uncommitted
status: done
priority: P1
area: runner
created: 2026-12-04
createdBy: lead:fgos-4uep@fg-server2
---

# Why

On 2026-12-04 (plan 261204-0825 tier 8, phase 5) attempt 1 of a code:implement unit edited src/runner/work-compat.mjs, its test and two specs, then died on a provider timeout. A second unit in the same worktree, told to finish from those edits, passed (unit-run-1796364671461-74d1eeb2, ticket c-11914-1796364670863) and the runner committed 384384f839 with only the report file it wrote; the four pre-existing edits stayed uncommitted and the run record names none of them. This looked like a regression of p-764oahrzmy and p-x6xff73pgh (both done).

That incident ran on a release built before the fix 51da293ce3 (`preExistingDirt`), so the stale-Why read was wrong: that fix had already changed how inherited edits are judged. What was actually left, and what plan 261204-2320 fixed, is a missing owning test for the resumed-after-failed-attempt case beside a silent exclusion: when the baseline recorded no before-state, inherited files inside the declared writes were dropped without a word and so never reached the commit beside the unit's own work.

# Done when

A unit that starts over uncommitted edits inside its writes either commits them after a passing round (recorded in its evidence) or refuses at launch by name; a passing verdict never leaves declared-writes edits uncommitted without naming them. One test owns the resumed-after-failed-attempt case.

# Notes

Workaround used: diff saved to plans/261204-0825-tier-8-delivery/reports/p05-uncommitted.patch and re-applied by a fresh unit in worktree 261204-0825-tier-8-delivery-p05b (85b3228c1e, landed fe73f22126). Related: p-764oahrzmy, p-x6xff73pgh.

2026-12-05, plan 261204-2320: `pre_existing_dirt_of` (`packages/execution/engine/src/settlement/pipeline.rs`) no longer drops inherited files inside the declared writes when the baseline recorded no before-state; they are judged as unrecorded and refused by name as `pre-existing-dirt-unrecorded`, and files outside the writes are named whether or not a before-state was recorded. `round_did_nothing` replaces `inherited_is_only_work` and also requires no edited sync conflicts. Owning tests in `packages/execution/engine/tests/unit_run.rs` — inherited plus own edits committed after a passing round, and inherited edits with no recorded before-state refused by name with nothing committed — with the settlement-layer proof in `packages/execution/engine/tests/settlement.rs` (5c7173627f). The other half (a retried unit commit with no settled run result) is row p-pkznweczr4.
