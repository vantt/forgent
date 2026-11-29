# write-git-unavailable diagnosis

## Root and repair

The Git feature-floor probe required write access to the state-root directory even for repository inspection. `GitDriver::probe_floor` created its disposable `git-floor-<pid>-<serial>` repository under `self.state_root`. With a prepared but read-only state root and a cold floor verdict, `resolve_repo` triggered that probe and failed creating its scratch directory with EACCES. `GitDriver::new` alone did not warm the floor verdict.

Scratch now stays under the verified state root by default. Only scratch creation failing with EACCES or EROFS falls back to the canonical OS temporary directory; other errors still fail. An AlreadyExists collision retries with a random suffix (at most four exclusive creation attempts per root), never reusing or deleting the pre-existing entry. The existing private directory permissions, feature checks and cleanup remain unchanged.

The noexec trade-off is explicit: temp storage may have different mount/execution permissions, so its hook or transport controls may fail even when the normal state filesystem supports them. Such a verdict remains only in the process-global cache, whether supported or unsupported; it is never persisted to the state root. An unwritable TMPDIR can still fail that fallback invocation, but cannot poison later processes. Ordinary writable-state-root probing does not consult TMPDIR. The optional persistent floor-verdict record stays in the state root, and inability to write it remains a performance cost, not an operation failure. No mutation authority, repository trust check, lock or floor check is bypassed.

The publisher now preserves the failing step (`driver`, `resolve-repo`, or `hash-object`), the underlying Git result code as its serde wire token (for example `refused`, not Rust Debug's `Refused`), cause and optional structured diagnostic. The existing outer request refusal code remains unchanged.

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

The test expected `done` and received `refused`. Its child process guarantees a cold process-global floor cache. The fixture prepares hooks and writable lock storage before making the state-root directory mode 0500. This isolates scratch-directory creation from lock initialization and avoids relying on test ordering.

That initial red/green run used unconditional temp scratch. Review identified the noexec/persisted-verdict hazard above; the revised repair uses state scratch first and temp only on EACCES/EROFS. The reproduction now explicitly verifies that scratch creation in the state root fails with EACCES, keeps `state/locks` writable (and proves a write there succeeds), publishes through the real socket, and asserts no persistent floor record appears. A Drop guard restores the original chmod even on panic. The parent also asserts its re-executed child's stdout contains `1 passed`.

The driver-level owning proof `a_floor_probed_in_temp_is_not_recorded_even_if_the_state_root_becomes_writable` computes a real fallback verdict, restores write permission before invoking the persistence door, and verifies that no record is written. Its control then permits persistence and reads the record back, so absence is proved by policy, not by a write failing. `probe_scratch_retries_a_precreated_name_without_touching_it` proves collision retry and preservation of the foreign entry. The existing feature-floor proof also asserts that a writable state root produces a persistable verdict.

After the review repair, ran with `pipefail`:

```sh
cargo test -p fgos --test session_write_publish 2>&1 | tail -20
cargo test -p fgos-git 2>&1 | tail -20
```

Both exit 0 (`pipefail` enabled). Publisher suite: 7 passed, including the read-only-state-root case and real driver/resolve-repo diagnostic assertions. Git crate: all test binaries and doc tests completed successfully. The first publisher-suite run exposed a stale new assertion expecting `hooks-directory-not-empty`; corrected it to the production cause `trusted-hooks-not-empty`, then reran both suites successfully. Existing third-party `arraydeque` lifetime warnings remain unrelated. `git diff --check` passes.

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
