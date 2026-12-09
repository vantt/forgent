# Phase 4: Doctor, re-timed on a current release, then the largest remaining causes fixed

Parked: no head persona may run the three timed fgos doctor runs; lifts: an unconfined lead:SUPERVISOR session live on fg-server2 (owner answered q-sejlmlut2v B, 2026-12-09 18:35: that session runs the three timed runs and the strace run of the question's option A command, outputs under .fgos/runtime/tmp/261209-0854-doctor-measure/; the supervisor mails it the job once it is live)

Row: p-eiwz6yypdg (remainder). Criteria 7 and 8 (7 core, 8 debt-ok). Wave 2.
Capability: `code:implement` after a measurement step.

## Dependency and order

The memory fix this phase relies on is in main: umbrella phase 1 (`afffec011d`) fixed the 16 GB doctor blow-up
(p-724nd5ouro; `reports/m0-doctor-memory.md` shows 0.70 GB under `MemoryMax=4G`), and umbrella phase 14 is `done`
with no further fix. Group 3 (`plans/261208-1153-p2-small-faults-group3`) landed the count-only journal read and the
per-key `ssh-keygen` reuse and did not re-time. The umbrella plan is still `ready` only for its rc, gate and close
phases, which hold no doctor code, so it is not in `blockedBy`. This phase starts with a check that the activated
release contains group 3's commits (`fgos doctor --json` through the shim, release digest newer than group 3's
landing); if it does not, the phase stops with "waiting for a release that contains group 3" in
`reports/doctor-measure.md` and the lead raises a coordination-help (Host steps). That is the one wait.

## Inputs

- `plans/261208-1153-p2-small-faults-group3/reports/doctor-baseline.md` (ranked causes; the rows' own `elapsedMs`),
  `doctor-final.md` ("not re-measured"; expected about 30 s) and
  `plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md`.
- `apps/fgos/src/wiring/doctor/event_store.rs` (`machine_id` calls `ctx.status()`, the event store's full status
  snapshot, only to read `machineRefShared`), `apps/fgos/src/wiring/doctor/mod.rs`, `bridge.rs`.
- `src/setup/registrations.mjs` `checkDeliveredNotOnTrunk` (about line 899) and `unmergedDeliveries` in
  `src/state/drift-status.mjs`: it walks work items and looks for branch `fgw/<id>`; this checkout holds no
  `fgw/*` branch, yet the baseline counted about 2 600 `git` runs through `bwrap` in that row, so the spawns are
  not per branch: find what spawns (`doctorWorkView`, `inspectRepo`, `resolveMainCheckout`).
- `packages/distribution/contracts/doctor-registry.v1.json` (a row's owning layer), the install/setup/doctor gate
  (a rule about the repo's own files goes to `npm test`, not doctor).
- `docs/platform/identity/spec.md` for the `ssh-keygen -Y verify` rows (962 real signature checks).

## Footprint

`apps/fgos/src/wiring/doctor/**`, `src/setup/registrations.mjs`,
`plans/261209-0854-heads-records-and-doctor/reports/doctor-measure.md`,
`plans/261209-0854-heads-records-and-doctor/reports/doctor-final.md`,
`changelog.d/261209-0854-heads-records-doctor-doctor.md`. A fix that needs a file outside these (the identity
signing code, the event store status) is widened with `fgos supervisor widen` and named in the report, or recorded as
named debt, never edited silently. `src/state/drift-status.mjs` is added by widening only if the bisect shows the
spawns are there.

## Steps

1. Measure on the activated release (asked for through the plan's coordination-help Host step: no head persona holds
   `doctor`), load average and disk recorded, three runs of `fgos doctor --json` under
   `systemd-run --user --scope -p MemoryMax=4G` (same method as the baseline so the numbers compare). Write
   `reports/doctor-measure.md`: wall time, peak RSS, per-row `elapsedMs` sorted by seconds, spawn counts by program
   from one `strace -f -c -e trace=execve` run, and the top three causes by seconds. Runs at a load average above 8 are
   marked unreliable and repeated when the host is quieter.
2. Bisect each of the top causes below its row before changing anything. Expected from the baseline (confirm or
   replace by the new measurement): (a) `event-store-machine-id`: time `ctx.status()` against the machine id read
   alone; if only the machine-ref-shared flag is wanted, read that flag without building the whole snapshot, inside
   the existing row. (b) `delivered-not-on-trunk`: find the spawn loop; batch it into one `git` call
   (`for-each-ref`, `merge-base --is-ancestor` only for refs that exist) or skip the walk when there is no
   `fgw/*` ref, inside the existing function. Ask first whether the row still has a live subject: if the item model
   it checks (`fgw/<id>` branches) has no branch and no producer anywhere in the tree, the answer may be to retire
   the row through its component's door (RUL104 allows a simplification; L10 says delete the old path), decided from
   `git log -S'fgw/'` and recorded in the report. (c) `identity-shared-directory` `-Y verify`: the 962 checks are real
   verifications; cache by entry digest only if the identity spec allows a doctor-lifetime cache, else name it debt.
3. Fix each cause inside its row. New logic is Rust in `apps/fgos/src/wiring/doctor/`; a spawn reduction in an
   existing Node row stays in that Node function (no new Node file). Each fix keeps the row's failing case.
4. Re-measure the same way; write `reports/doctor-final.md` with the before and after per row and the verdict against
   the 12 s goal. If the goal is not reached, state the measured figure and the next cause for the owner
   (debt-ok); do not change the goal.
5. Changelog fragment `changelog.d/261209-0854-heads-records-doctor-doctor.md`: one `- Changed:` bullet naming the rows
   made faster and the measured time.

## Owning proofs (design principle 8)

One per fix, in the test file that already owns the row:
- `event-store-machine-id`: `apps/fgos/src/wiring/doctor/event_store.rs` tests (it already has `text(&judge(&run,
  "event-store-machine-id")...)`), test "the machine id row reports a shared machine ref without building the status
  snapshot".
- `delivered-not-on-trunk`: `test/setup/checks.test.mjs`, test "the delivered-not-on-trunk check runs a bounded
  number of git commands however many work items there are" (count the spawns through the existing `run` port).
  If the row is retired instead, the test that listed it (`checks.test.mjs:52`) and its registry row go in the same
  change.
- Each test names why no existing test proves it: the row tests assert the verdict, not the cost.
The timing itself is proven by the report, not by a time-based test (no flaky timing assertion).

## Verify

`cargo test -p fgos doctor` and `npm test -- test/setup/checks.test.mjs` (the repo's narrow runner form; confirm in
`package.json`) exit 0; `fgos doctor --json` exits 0 under the 4 GB cap and its row count is unchanged except a
retired row named in the report. Pass: criterion 7 is met by the measure report; criterion 8 by the final report.

## Rollback

`git revert` the phase commit; reports stay as evidence.
