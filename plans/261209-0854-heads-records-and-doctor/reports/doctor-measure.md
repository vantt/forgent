# Doctor measure: three timed runs on the current release

Phase 4, step 1. Criterion 7.

## Method and conditions

- Release: `sha256:0fc3fba9baed…` (activated 2026-12-09T21:51Z). That is after group 3 landed its count-only journal
  read and per-key `ssh-keygen` reuse (`9b6150386e` and `f807f60531`, 2026-12-08), so the release contains the
  earlier fixes.
- An unconfined `lead:SUPERVISOR` session ran the measurement from the main checkout on fg-server2, as the owner
  answered on q-sejlmlut2v (option B). It ran three times
  `systemd-run --user --scope -q -p MemoryMax=4G fgos doctor --json`, then once under `strace -f -c -e trace=execve`.
  Raw outputs are in `.fgos/runtime/tmp/261209-0854-doctor-measure/` (untracked, on fg-server2).
- Started at 2026-12-10T00:01:20Z, with 47 GB of disk free. The load averages (1, 5 and 15 minutes) at the start of
  each run were 4.19 / 13.79 / 18.34, 3.50 / 12.01 / 17.47 and 11.74 / 12.96 / 17.51.
- Run 3 started at a 1-minute load above 8, so it is marked unreliable. Its row times match runs 1 and 2 within
  noise. It was not repeated: no head persona holds `doctor`.

## Totals

| run | wall | user + sys | peak RSS | sum of rows | rows failed |
|---|---|---|---|---|---|
| 1 | 48.9 s | 26.7 + 19.3 s | 1.27 GB | 48.6 s | 1 |
| 2 | 52.9 s | 27.8 + 21.2 s | 1.26 GB | 52.6 s | 4 |
| 3 (unreliable) | 52.6 s | 25.6 + 18.9 s | 1.26 GB | 52.3 s | 4 |

All 125 rows ran, and the rows run one after another (the sum of rows is the wall time). Memory stays far under the
4 GB cap. The failing rows are machine-state findings, not doctor cost: `active-release-matches-checkout` in every
run, and `workflow-capabilities-configured`, `seat-binding-dry-bind` and `blind-steps-use-proven-pools` in runs 2
and 3.

Spawns: the strace run counted 10 190 `execve` calls, 2 094 of them failed (PATH probes). That run took 171 s of row
time under strace. The run recorded only the total, not a count per program, so the split per program is missing
from this measurement. The bisect in step 2 counts the spawns per row instead.

## Rows by seconds (mean of three runs)

| row | mean | runs |
|---|---|---|
| event-store-machine-id | 22.77 s | 21.12, 22.54, 24.65 |
| delivered-not-on-trunk | 5.90 s | 5.34, 6.77, 5.59 |
| event-store-open-root | 4.06 s | 2.95, 6.12, 3.10 |
| git-repository-config | 3.09 s | 3.27, 2.99, 3.01 |
| blind-steps-use-proven-pools | 1.81 s | 1.72, 1.75, 1.95 |
| observe-write-health | 1.59 s | 1.58, 1.52, 1.66 |
| git-operation-journal | 1.58 s | 1.56, 1.61, 1.57 |
| work-classification-vocabulary | 1.27 s | |
| seat-binding-dry-bind | 1.20 s | |
| every other row | under 0.8 s each | |

The rows `identity-ssh-keygen` (0.05 s) and `identity-shared-directory` (0.15 s) are no longer causes, which
confirms that group 3's `ssh-keygen` reuse took effect.

## Top three causes

1. **The event store's status snapshot, about 22 s.** `event-store-machine-id` calls `ctx.status()`
   (`apps/fgos/src/wiring/doctor/event_store.rs`) only to read `machineRefShared`. The snapshot is computed once and
   cached for the run (`OnceCell`), so `event-store-incidents` reads it at 0 ms. Making the machine-id row cheap
   alone would only move the 22 s to the incidents row. The cost is in `fgos_event_store::diagnostics::status`
   (`packages/event-store/rust/src/diagnostics.rs`):
   - a verified walk of every `refs/fgos/**/events/*` ref to discover stream names (2 482 refs under `refs/fgos/`
     on this checkout);
   - a full verified read of every stream (`read_without_concurrent_pairs`);
   - a second verified walk of the mirror tip, which yields `machineRefShared`.

   A fix that shrinks the snapshot touches the event-store crate, outside this phase's footprint, so it needs a
   widen.
2. **`delivered-not-on-trunk`, about 6 s.** This checkout has no `fgw/*` branch (`git for-each-ref refs/heads/fgw/`
   lists 0). The row still folds the whole work view and asks git per item. Producers of `fgw/<id>` still exist
   (`src/intake/plan.mjs`, `src/state/drift-status.mjs`), so the row's subject is live: skip or batch it, do not
   retire it.
3. **Building the event-store context, about 4 s.** The first row of the group (`event-store-open-root`) pays for it:
   `diagnostics::facts` for the remote, plus repository resolution.

Fourth, outside the top three: `git-repository-config`, about 3 s.

The goal is 12 s. Removing causes 1 and 2 entirely would leave about 20 s, so reaching 12 s also needs cause 3 and the
rows between 1 and 3 s.
