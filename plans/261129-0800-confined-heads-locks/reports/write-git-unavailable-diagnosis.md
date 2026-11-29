# write-git-unavailable diagnosis

## Root and repair

The Git feature-floor probe required write access to the state-root directory even for repository inspection. `GitDriver::probe_floor` created its disposable `git-floor-<pid>-<serial>` repository under `self.state_root`. With a prepared but read-only state root and a cold floor verdict, `resolve_repo` triggered that probe and failed creating its scratch directory with EACCES. `GitDriver::new` alone did not warm the floor verdict.

The fix puts only disposable probe scratch under the canonical OS temporary directory. The existing private directory creation, feature checks and cleanup remain unchanged. The optional persistent floor-verdict record stays in the state root; `recorded_floor` already treats failure to write that record as a performance cost, not an operation failure. No mutation authority, repository trust check, lock or floor check is bypassed.

The publisher now preserves the failing step (`driver`, `resolve-repo`, or `hash-object`), the underlying Git result code, cause and optional structured diagnostic. The existing outer request refusal code remains unchanged.

## Red/green evidence

Ran as uid 1000, without a cage, in this worktree. Temporarily restored only the old `self.state_root.join(...)` scratch location; left the new test and diagnostic intact:

```sh
set -o pipefail
cargo test -p fgos --test session_write_publish a_write_with_a_read_only_prepared_state_root_probes_git_and_publishes -- --exact 2>&1 | tail -45
```

Exit 101, expected failure. The real supervisor request socket returned:

```text
write-path-unreadable: write-git-unavailable: resolve-repo: Refused: git-floor-probe-failed: git-driver-io: Permission denied (os error 13)
```

The test expected `done` and received `refused`. Its child process guarantees a cold process-global floor cache. The fixture prepares hooks and writable lock storage before making the state-root directory mode 0500, then restores permissions before asserting. This isolates scratch-directory creation from lock initialization and avoids relying on test ordering.

Restored the temp-directory fix and ran:

```sh
cargo test -p fgos --test session_write_publish 2>&1 | tail -30
cargo test -p fgos-git 2>&1 | tail -30
```

Both exit 0 (pipeline statuses checked with `pipefail` and `PIPESTATUS`). Publisher suite: 7 passed, including the read-only-state-root case and real driver/resolve-repo diagnostic assertions. Git crate: all test binaries and doc tests completed successfully. The first publisher-suite run exposed a stale new assertion expecting `hooks-directory-not-empty`; corrected it to the production cause `trusted-hooks-not-empty`, then reran both suites successfully. Existing third-party `arraydeque` lifetime warnings remain unrelated. `git diff --check` passes.

## Supervisor log evidence and its limit

The requested bounded search was attempted once in this linked worktree:

```sh
rg -l write-git-unavailable .fgos/assignments/head-supervisor-forgent-*/runs/*/supervisor.log | head -3
```

The glob had no files here. A bounded fallback at `/home/vantt/projects/forgent/.fgos/assignments/head-supervisor-forgent-*/runs/*/supervisor.log` found no matching log files. No live refusal lines were available to quote; no whole logs were printed. Consequently the reproduction proves this failure mechanism, but does **not** establish that the historical supervisor incident had the identical filesystem permissions. The discussion's R8/E9 records the historical refusal without its underlying cause; it cannot fill that evidence gap. The enriched refusal makes a future incident distinguishable without inference.

## Why it can fail outside the cage

The publisher runs in the host supervisor, but being outside the worker cage does not override ordinary OS permissions on its selected state root (`fgos_holder_lock::state_root`, including `FGOS_STATE_ROOT`). A read/inspect operation unexpectedly attempted to create scratch there. The uncaged red run demonstrates that mode 0500 alone is sufficient; no sandbox restriction is needed. A cached floor verdict can hide the fault in a warm process, explaining why this needs a fresh-process owning proof rather than another call in an already warm fixture.

## Scope and review

Reused the existing Git probe, scratch lifecycle, optional verdict cache and real publisher socket fixture. Prior art: `git log -S 'fn probe_floor'` identifies `dc6c912497` as the original hardened-driver implementation; no second probe mechanism was added. Source call-chain review: `git_floor_verdict` → `recorded_floor` → `probe_floor`; the publisher's `open` is shared by its read/catch-up/publish paths. Thus scratch placement affects all cold Git-driver consumers, not only session write, and the full Git-crate suite was run.

Impact-analysis capability is degraded: `fgos dispatch decide --for impact-analysis --json` returned `mechanism: unavailable`, `tool.missing` for GitNexus. Indexed blast radius is unconfirmed; source callers were checked instead. No commit, release activation, main-checkout modification or Work lifecycle operation was performed. Full workspace/npm suites were not run; the two phase-specific required suites passed. Plan and program-board status were not edited because they are outside this assignment's write scope. The required report preview was attempted with `mdview open`, but failed because MDView's database is read-only; no preview URL was produced.
