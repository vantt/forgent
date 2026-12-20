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
| `borrowed-hooks` (new in `test/cli/helpers/windows-gaps.mjs`): a commit made through the borrowed Git child on Windows never runs the repository hooks | `p-ohogugiojk` (P1) | 11 hook-dependent ScopedCommit and Sync cases |
| `confinement` (existing, row `p-5pyfijglea`) | existing | the 2 confined fake-worker cases in `e2e-consumer-noncoding` (their guessed cause: bwrap; the exit code 4 was not traced) |

`borrowed-hooks` is a real product defect, not a test problem. Measured on `windows-latest` with five probe runs: plain `git` (the same
`git.exe`, with the full and with a minimal environment, relative, absolute and default hooks path) runs the hook and honours its
rejection; the same repository committed through the port leaves no trace of the hook in any of the path forms. The borrow layer itself
runs hooks (`apps/fgos/tests/windows_borrow.rs` passes), so the difference is in what the Git driver passes. Not separated yet: the
driver's argv (`--git-dir` of a linked worktree, `-c` set), the scrubbed environment, or the child's creation flags. Next step in the row.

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
