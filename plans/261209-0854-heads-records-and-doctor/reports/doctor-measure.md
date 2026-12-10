# Doctor measurement on the activated release

Release `sha256:0fc3fba9baed`, built from main `d3d7b1d2a9`, which contains group 3's commits, so the dependency
check passes. Method as in the baseline: three runs of `fgos doctor --json` under
`systemd-run --user --scope -p MemoryMax=4G`, plus one `strace -f -c -e trace=execve` run. Raw files:
`.fgos/runtime/tmp/261209-0854-doctor-measure/` (outputs of the supervisor-run host steps).

Host at start (2026-12-10T00:01:20Z): load 4.68 / 15.58 / 19.14, disk free 47 G.

## Wall time and memory

| run | wall | peak RSS | load (1 / 5 / 15 min) | exit |
|-----|------|----------|-----------------------|------|
| 1 | 48.88 s | 1.27 GB (1 269 288 kB) | 4.19 / 13.79 / 18.34 | 0 |
| 2 | 52.94 s | 1.26 GB (1 260 108 kB) | 3.50 / 12.01 / 17.47 | 0 |
| 3 | 52.64 s | 1.26 GB (1 257 224 kB) | 11.74 / 12.96 / 17.51 | 0 |

Mean wall 51.5 s. Every run stayed under `MemoryMax=4G`. Runs 1 and 2 started below the load-8 line the brief sets.
Run 3 began at a one-minute load of 11.74, so it is marked unreliable; it differs from run 2 by 0.3 s, so the
figure is steady. Against the baseline the memory problem is gone (1.27 GB, was a 16 GB blow-up); the time is not.

## Rows by seconds (mean of three runs)

| mean | row | runs (s) |
|------|-----|----------|
| 22.77 | event-store-machine-id | 21.12, 22.54, 24.65 |
| 5.90 | delivered-not-on-trunk | 5.34, 6.77, 5.59 |
| 4.06 | event-store-open-root | 2.95, 6.12, 3.10 |
| 3.09 | git-repository-config | 3.27, 2.99, 3.01 |
| 1.81 | blind-steps-use-proven-pools | 1.72, 1.75, 1.95 |
| 1.59 | observe-write-health | 1.58, 1.52, 1.66 |
| 1.58 | git-operation-journal | 1.56, 1.61, 1.57 |
| 1.27 | work-classification-vocabulary | 1.28, 1.29, 1.24 |
| 1.20 | seat-binding-dry-bind | 1.33, 1.09, 1.19 |
| 0.78 | supervision-pace | 0.78, 0.77, 0.79 |
| 0.75 | doc-locate-index | 1.05, 0.13, 1.08 |
| 0.67 | root-drift | 0.66, 0.56, 0.78 |

Every remaining row is under 0.8 s (full list: `rows-by-seconds.txt` in the raw directory).

## Spawns

One `strace -f -c -e trace=execve` run: 10 190 `execve` calls, 2 094 of them errors, 2.32 s inside `execve`.
Per-program counts were not captured, so the split by program (`git`, `ssh-keygen`, `bwrap`) is not in this report.

## Top three causes

(a) `event-store-machine-id`, 22.8 s (44 % of the wall time). The row reads `ctx.status()`, the event store's full
status snapshot, only to take `machineRefShared`. The snapshot walks and verifies every event ref, reads every
stream and walks the mirror tip again.

(b) `delivered-not-on-trunk`, 5.9 s. `unmergedDeliveries` resolves a `fgw/<id>` ref per delivered item, one Git run
each, and skips the item when the ref does not exist; this checkout holds no `fgw/*` branch, so all of that is
wasted.

(c) `event-store-open-root`, 4.1 s. This is the first row to ask for the event store context, so it pays for
`build_context`: `diagnostics::facts` runs the Git floor verdict, fetch refspecs, push refspecs, remote URL and the
fetch-mapping provenance (several Git runs), and runs them a second time when the configured remote is not `origin`.

Cause (c) of the brief (`identity-shared-directory`, the 962 `ssh-keygen -Y verify` checks) is gone: that row now
takes 0.15 s, so it is not in the list above and needs no cache.
