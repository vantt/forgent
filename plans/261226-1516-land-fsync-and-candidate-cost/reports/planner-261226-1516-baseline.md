# Baseline: what a land's fsyncs and its candidate cost today

Taken on fg-server2, 2026-12-26 15:07-15:20 (Asia/Saigon), 24 CPUs, ext4 on NVMe, Git 2.53.0, on `25ec247fae`.

## Method

`measure/measure-lands.sh <checkout> <empty directory>` in this plan's directory. It builds a small program that calls
the land crate, clones `main` (17,256 files) with a bare origin, gives the clone the 2,600 loose objects the live main
checkout holds, and lands for real. Before each land, origin gets two new commits. Each kind of land runs three times
untraced for the times, and once under `strace` for the counts. The run took 86 seconds.

## Times

| land | load | whole land | slot held | candidate removal |
|---|---|---|---|---|
| paths 1 | 24.0 | 1,767 ms | 1,364 ms | - |
| paths 2 | 22.9 | 1,087 ms | 1,008 ms | - |
| paths 3 | 21.3 | 1,652 ms | 1,587 ms | - |
| branch 1 | 24.0 | 5,626 ms | 4,072 ms | 804 ms |
| branch 2 | 22.0 | 5,160 ms | 3,175 ms | 1,179 ms |
| branch 3 | 21.3 | 6,218 ms | 3,496 ms | 824 ms |

## fsync calls, one traced land each

| place | paths land | branch land |
|---|---|---|
| object directories (256 `xx`, `pack`, `info`) | 263 | 267 |
| `objects/` itself | 4 | 10 |
| object files | 16 | 8 |
| journal records and directories | 56 | 137 |
| ref directories and files | 23 | 114 |
| other | 5 | 8 |
| **total** | **367** | **544** |
| elapsed under strace | 2.9 s | 7.1 s |
| ref directories synced again with nothing new in them | 7 | 47 |

## What the numbers say

1. **About 258 of the calls in either land are one loop.** `sync_downloaded_objects`
   (`packages/git/rust/src/remote.rs`) runs after every fetch that brings something. It fsyncs every directory under
   `objects/`, one after another, whatever the fetch wrote. The 230 calls of the 2026-12-18 trace fit the same loop.
   A land whose origin did not move skips it: the same branch land then made 289 calls.
2. **A ref's whole directory chain is synced each time**, up to seven directories. A branch land makes and drops
   several pins, so `refs` and `refs/fgos` are synced again and again with nothing new in them.
3. **The candidate is a full checkout.** The `reset --hard` of the old trace is run by `git worktree add` itself, which
   confirms the discussion's guess: the trace shows `reset --hard --no-recurse-submodules --quiet` as its child, 3.9 s
   of a 13.7 s land under strace.

## The candidate, two shapes, raw Git

Three alternating runs at load 21 to 22, on a branch that adds three files. `measure` does not cover this comparison;
the commands were `git worktree add`, `git merge --no-commit --no-ff`, `git write-tree` and `git worktree remove`.

| shape | create | merge and write the tree | remove | files on disk |
|---|---|---|---|---|
| full checkout (today) | 900 to 1,081 ms | 884 to 1,128 ms | 240 to 384 ms | 17,278 |
| changed files only | 67 to 109 ms | 95 to 161 ms | 11 to 19 ms | 4 |

Both produced the same tree.

The simplest form of the small shape was then tried on a separate repository: an index equal to the target with every
entry marked skip-worktree and no file on disk, then a plain `git merge`. Git wrote exactly the files the merge
changes. The branch in that test modified, deleted, renamed and added files, replaced a directory by a file, changed a
symlink, changed a tracked `.fgos/` file and changed a file with `eol=crlf`; main had changed two of the same files.
The tree equalled `git merge-tree`, every changed file had the bytes and mode of a full checkout, `git status` was
clean after the commit, and Git removed the worktree without force. After a conflict and `merge --abort`, and after
`reset --hard` to the target, `git status` was clean too.

## Not measured

- Other filesystems, macOS and Windows.
- A real power cut.
- Loads above 35.

## Corrections after the readers' findings (15:22 to 15:35)

Raw Git in scratch repositories, same shape, three more checks:

- **Edits.** After the merge a modified file keeps its mark, and `git status` does not report an edit to it. Clearing the
  mark on the changed files fixes that. An edit to a file that was never on disk is reported only when the read runs with
  `core.sparseCheckout=true`. With both, edits to five kinds of file were all reported, and a clean candidate stayed
  clean. That read took 30 ms on this repository.
- **Merge rules.** With no `.gitattributes` on disk, `-merge` (top level and nested) merged a conflict silently, and
  `merge=union` gave a conflict. With the tracked `.gitattributes` on disk, both and a branch that changes the file itself
  gave the result of a full checkout.
- **A candidate edited by hand and then put back** can stay "deleted" in Git's eyes, because a status that may write the
  index clears the mark. The land's own reads do not write it (`--no-optional-locks`).
