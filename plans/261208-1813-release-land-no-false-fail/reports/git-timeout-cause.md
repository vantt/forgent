# Source-set git read under load: measurement (p-7ww4jlg745)

Date 2026-12-08. Host: 24 cores, load average 30 to 110 while other sessions built and tested (well above 6; no load
was generated). Target: the main checkout (14,358 tracked paths, 41 untracked entries, 105,789 entries under the
ignored `.fgos/`). Host binary: the working-tree debug `fgos`.

## Result: not reproduced

`fgos internal source-payload <root> --protocol 1`, 10 runs:

| run | wall | load |
|---|---|---|
| 1 (cold page cache) | 2.61 s | 109 |
| 2-10 | 0.15-0.20 s (0.147, 0.152, 0.155, 0.168, 0.172, 0.175, 0.178, 0.198, 0.200) | 103-109 |

No run timed out, so no `git-timeout` step breakdown (prepare, spawn, run) could be captured. The deadline of a
contained read covers only the Git child's run step (`invoke_input`, `packages/git/rust/src/driver.rs`), so a
`git-timeout` always means the child ran 30 s; prepare, spawn, lock wait, `require_floor` and `preflight` happen before
the deadline starts and cannot cause one. That already rules out the lock-wait, spawn-queue and host-start-up
candidates for a refusal that says `git-timeout`.

The three Git calls the payload makes, run under `time` with the driver's own flags (`core.fsmonitor=false`), 10 runs:

| call | range | load |
|---|---|---|
| `ls-files -z --cached --full-name` (`tracked_paths`) | 5.6-8.5 ms | 29-31 |
| `status --porcelain=v2 -z --untracked-files=all --ignored=no` (`status`, the payload's read) | 28-149 ms | 29-31 |
| `status ... --ignored=traditional` (the ignored read, not made by the payload) | 0.11-0.29 s; two outliers 3.7 s and 75.0 s | 29-31 |

Paging cost: `tracked_paths` and `status` re-run the whole Git command for every page of 4096 entries (the cursor is
checked against the output hash). The payload reads 4 pages of paths plus one of status: about five 10-150 ms
commands, each with its own 30 s deadline. The index-moved retry (`STALE_CURSOR_ATTEMPTS` = 5) restarts the read, and
each Git call again has its own 30 s, so a retry never shares or extends a deadline.

The `dev-host` wrapper itself (`npm run fgos:dev`) took 183-221 s per call here, all of it waiting for the shared
cargo target lock held by concurrent builds; that is not the Git read and is not a `git-timeout`.

## Cause

Not proven. The only slow Git step measured is the Git child's own directory walk when the page cache is cold under
heavy load: the ignored read went from 0.12 s to 75 s on the same tree (the walk covers the 105k ignored entries). The
payload's read excludes ignored paths, so it did not reproduce, but an untracked-not-ignored tree that is large and
cold would take the same run-step path on `status --untracked-files=all`. This matches the existing diagnosis
(time spent in the Git child), and no wait outside the run step exists to fix.

## Decision

Per the phase, stop at diagnosis: no change to `inspect_command` or the paging, no longer deadline, no retry, no new
key, and no new inspect test (a fixture that delays a step would reproduce the contained-run timeout already owned by
the step-timing case in `packages/git/rust/src/driver.rs`, "A Git that stalls in its run step refuses by name"). The
criterion (cause measured and fixed) stays open for the owner; the batched question is in the closing message.

## Staging proof

`buildRustDistribution` cleanup already had one owner (`test/distribution/native-addon.test.mjs`: absent stays
absent, empty stays empty, occupied is refused untouched). What was missing was the retry: that case now also stages a
second time into the directory the failed build emptied and asserts it succeeds. No duplicate case was added in
`test/rust-host/release-tree.test.mjs`.
