# Phase 3 result: the lock driver, the addon and the land door on Windows

## Causes and fixes (one commit each)

| cause | cases | fix |
|---|---|---|
| The addon's lock call, release and Git loans existed only on Unix; a Node descriptor of the C runtime means nothing to the addon on Windows (the measured call ended the process with exit code 0xC0000409) | 60+ in `test/git/**`, `test/runner/worktree-ports`, full-suite queue | `fgos_holder_lock::lock_file_at` opens the lock file in the addon (the Node process, which is the process a `LockFileEx` lock belongs to) and locks it through the same body as `lock_fd`; `holderLock.lockPath` is its Windows door; `tryLockFile` in `scripts/lib/native-door.mjs` is the one JavaScript entry for the Git ports and the queue; a Git loan on Windows duplicates the addon's handle and never unlocks (`BorrowedHandle::from_node_lock`). The queue no longer refuses on Windows. |
| Every Git port but one ran its borrowed child with `node.exe` as the job-keeper helper, which never acknowledges (`borrow-spawn-failed`) | `install-git-hooks` 4, `repository-config` 1, all borrowing ports | each port that runs a borrowed child (worktree, scoped commit, sync, safe restore, recovery, land, repository config) takes the host executable as its trailing constructor argument, filled from `nativeHelperExe(addon)` |
| A lock the addon holds has no descriptor, so the loan carried `null` where a number was expected | ~40 | the loan carries -1 and the Windows loan uses the handle |
| `ref` file flush needs write access on Windows; a drive path `C:\x` was read as an scp host | `identity mint d-adr`, 5 identity tests (hand-over from the identity phase) | `sync_ref_file` opens with `.write(cfg!(windows))`; `remote_target` classifies a drive path as `file` |
| Fixtures: the runner's `core.autocrlf` turned LF bytes into CRLF | land 2, sync, scoped commit | every fixture repository sets `core.autocrlf=false` |
| Test portability | ~8 | spawn spy names product frames with `/` (declarations spell paths so); path expectations resolved with `path.resolve`; fixture stack frames are file URLs; second addon copy is loaded in a child (a loaded DLL cannot be deleted on Windows); file modes are read back only where they exist; the rewritten file in the safe-restore case is dated apart (coarse timestamp tick made it racily clean); the Windows refusal text for a publication port is the handover cause; the queue test runs with the parent's environment (staging needs `SystemRoot`) ; the unreadable-layout case needs a mode that can make a file unreadable |
| Names Windows cannot hold (`*`, tab, newline) | 3 | skipped by name on Windows |

## Named gaps

| gap | row | tests |
|---|---|---|
| `restore-links-modes` (`test/cli/helpers/windows-gaps.mjs`): after a rejected hook the restore of a replaced symlink and of permission bits does not complete on Windows | `p-jihuyhzlpn` (P2) | 1 ScopedCommit case; two more cases (permission bits, `chmod 000` directory) are skipped by name because Windows has no such mode |
| `confinement` (existing, row `p-5pyfijglea`) | existing | the 2 confined fake-worker cases in `e2e-consumer-noncoding` (their guessed cause: bwrap; the exit code 4 was not traced) |

The former `borrowed-hooks` gap (row `p-ohogugiojk`) is closed, see the reopened part below.

## Proof

Windows scratch runs (branch deleted): 50635807306 (groups of `test/git/**`, holder-lock, queue, scripts and cargo `fgos-holder-lock fgos-git fgos-land`
+ `windows_borrow windows_git_custody windows_lock_hold_route`: all green except two named below), 50638986974 (re-run of the two last
groups after the final test fixes), 50640300645 (`cargo test -p fgos-git` green; `fgos-identity` green except the case below; `test/identity/mint-door.test.mjs` green). Linux: `npm test` of every touched file green (168 + 66 + 18 cases); `cargo test -p fgos-git --lib remote` green.

## Not done / hand-overs

- `test/cli/fgos-lock-fence.test.mjs:33` (phase 6): the message names no holder pid on Windows because holders of a lock are not listable there (holder-lock spec). The test should expect the pid only where holders are listable.
- `test/git/native-load.test.mjs:144` (`real append and read go through the raw store handle`) was red with `event-store-unsupported-platform` in the last run of this phase, taken before the Event Store phase landed; re-measure after it.
- `packages/identity/rust/tests/project.rs:266` (`the_main_root_answers_the_shared_root_table`, identity owner): the root comes back as `\\?\C:\...` where the test expects `C:\...\home/proj`; a verbatim-path spelling difference, not touched here.
- Footprint overlaps, all test files: `test/cli/helpers/windows-gaps.mjs` (+ `borrowed-hooks`), `test/helpers/git-spawn-spy.mjs`, `test/scripts/test-git-config-guard.test.mjs`.
- Spec: `docs/platform/holder-lock/spec.md` and `docs/platform/git/spec.md` state the Windows door; the Git spec still lists hook execution on Windows under E4 "only after driver".

## Reopened: the intermittent borrow failure and the hooks that never ran

**Hooks never ran through the port on Windows: cause found and fixed.** A trace of the real port (`GIT_TRACE` plus the child's argv)
showed `-c core.hooksPath=<state root>\git-empty-hooks`, the driver's own empty directory, on the commit. `repository_hooks` read the
repository's hook directory from the config list and skipped the driver's own `-c` entry by comparing the value with
`self.hooks.to_string_lossy()`; Windows spells that directory another way in the list, so the skip failed, the last entry (the driver's)
won, and the repository's hooks were never run. The command-line origin is excluded instead of comparing spellings. The probes that ruled
out the rest (plain git with hidden window, scrubbed environment, the same flags, the borrow layer with piped stdio and cleared environment,
all running hooks) are what pointed at the driver. Result on Windows: the 8 hook-dependent ScopedCommit and Sync cases that were skipped
pass; 3 cases keep a skip (above).

**`borrow-io-failed: a borrowed stream stayed open after the job ended` (row `p-n42gaj6lc2`).** Not reproduced: 8 full runs of
`fgos-event-store` (184 tests each) on `windows-latest` in 2 parallel jobs before the change, none red (run 50667134773); a third job
and a diagnostic that would print the holder of the pipe never fired. The cause by reading the code: the readers waited for the last
write end of the child's pipe to close. `fgos_process::spawn` hands the child only its three standard handles through a handle list, but
the child's end is made inheritable for the instant before `CreateProcess`, and any other thread in the process that starts a child with
`std::process::Command` (`bInheritHandles = TRUE`, no list) in that instant inherits it and keeps the pipe open after the job ended.
Event-store tests start such children in parallel with seals. Starvation of a reader thread is the other candidate; the fix covers both.
Fix: every process that wrote for the borrow is in the job, so when the job is empty the readers (now `PeekNamedPipe` based) drain what is
in the pipe and end, whoever else holds a write end; a leftover that could not be killed still keeps the wait and its error. Proof: unit
test `a_write_end_held_outside_the_job_does_not_hold_a_finished_borrow_open`; `cargo test -p fgos-holder-lock` and `windows_borrow` green;
12 consecutive green full runs of `fgos-event-store` (3 parallel jobs x 4 runs, run 50672240507). Honest limit: the failure was not seen
before the change in my runs, so the 12 green runs show no regression, and the reason to believe the race is fixed is the code and the unit test.
