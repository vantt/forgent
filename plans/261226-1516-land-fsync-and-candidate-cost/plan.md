---
contract: plan-v1
title: "A land fsyncs only what it wrote and builds its candidate from the changed files only"
status: draft
blockedBy:
  - 261226-1233-drop-declared-files-from-land-and-sync
footprint:
  - packages/git/rust/src/objects.rs
  - packages/git/rust/src/remote.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/tests/incidents.rs
  - test/git/land.test.mjs
  - docs/platform/git/spec.md
  - changelog.d/261226-1516-land-fsync-and-candidate-cost.md
  - plans/261226-1516-land-fsync-and-candidate-cost/**
base: 25ec247faefae0b98cb620a49e63b6251551e3aa
source:
  - plans/discussions/ds-cis7ty6l73-discover-p-itlgrtnm4n/DISCUSSION.md
  - p-itlgrtnm4n
created: 2026-12-26
---

# A land fsyncs only what it wrote and builds its candidate from the changed files only

Mode: standard (2 flags: durability after a power cut, existing covered behaviour). Not smaller: a mistake in either
part would lose data without a visible error, so each part has its own phase and proof.

## Outcome

`fgos land` puts finished work on `main`, one land at a time. Two costs are paid on every land:

- **fsync**, the call that forces a file or directory to disk so that it survives a power cut. A land makes 367 to 544
  of them. About 258 are one loop that syncs all 256 object directories of the repository after every fetch, although a
  fetch writes to a few.
- **The candidate**, the temporary checkout in which a branch land builds its merge. It holds all 17,256 files, although
  the merge touches only the changed ones.

After this plan a land syncs the directories it wrote to, and the candidate holds only the files the merge changes and the
`.gitattributes` files. What the land itself writes stays as safe in a power cut as today (D3); one accidental side effect
goes, see Beyond the rule. The remaining fsyncs are recorded with the reason for each.

## Acceptance criteria

1. [core] On the plan's measurement, a paths land makes at most 130 fsync calls (367 today) and a branch land at most
   285 (544 today). `reports/after.md` gives both counts, the elapsed fsync time, the times of both lands and the loads,
   before and after (D1, D2, D4), and names the guarantee each remaining group carries. Command:
   `measure/measure-lands.sh <checkout> <empty directory>`.
2. [core] After a fetch, every object directory that holds a loose object between the old and the new tip was synced
   before the ref moves, and so were `objects/pack` and `objects/`. All object directories are synced as today when there
   is no old tip, the list cannot be read, or a listed object file is damaged. A symlink among the object directories is
   still refused. An object whose directory alone was synced still gets its file synced when a scoped commit asks for it.
   Proof: `a_fetch_syncs_the_directories_of_what_it_brought_and_all_of_them_when_it_cannot_tell` and
   `an_object_synced_by_directory_only_still_gets_its_file_synced` in `packages/git/rust/src/objects.rs`, and one wiring
   case in `packages/git/rust/tests/refs_remote.rs`.
3. [core] A ref's directories are synced up to the first one already durable, and the common directory always. A
   directory that was removed and made again counts as new, also when that happens between reading the chain and syncing
   it. Proof: `a_ref_chain_is_synced_up_to_the_first_durable_directory_and_the_common_directory_always` in
   `packages/git/rust/src/refs.rs`.
4. [core] A land candidate holds exactly the files the merge adds or changes and the tracked `.gitattributes` files, with the
   bytes and modes of a full checkout. Its merge answers as it does in a full checkout of the target: same tree, or a
   conflict in the same files. The test covers a modified, added, deleted and renamed file, a directory replaced by a
   file, a symlink, a file with `eol=crlf`, a tracked `.fgos/` file changed and unchanged, and the merge rules `-merge`,
   `merge=union` and one in a nested `.gitattributes`, and a repository whose main checkout is sparse. Proof:
   `a_candidate_holds_only_the_files_the_merge_changes_and_merges_like_a_full_checkout` in
   `packages/git/rust/tests/land.rs`.
5. [core] An edit in the candidate is noticed as today, in a file the merge changed and in one that was never put on disk (a
   plain file put where an unchanged directory belongs is seen by cleanup, not by publish, which commits frozen content):
   publish refuses `land-candidate-dirty`, and cleanup and `fgos worktree remove` keep the candidate; cleanup names the
   file. Proof:
   `mismatch_and_candidate_edits_never_publish` with both kinds of file, and the existing tests about kept candidates in
   `packages/git/rust/tests/incidents.rs` and `land_crash_matrix.rs`, no assertion weakened.
6. [core] A land stopped at any recorded step recovers as today. Proof: `land_crash_matrix.rs`, with a new case that kills Git
   at each command of the candidate's creation. A half-made candidate is kept and recorded, as an interrupted checkout is
   today, and the next land goes through.
7. [core] `cargo test -p fgos-git -p fgos-land -p fgos-durable-file` passes.
8. [core] `docs/platform/git/spec.md` states the new rules and why the remaining fsyncs stay.

## Non-goals

- Removing an fsync that carries a guarantee: journal records, object files, pins, the target ref.
- Building the merge with no worktree at all (see Alternatives rejected).
- The event store's own fetch in `publication.rs`. It is not part of a land and keeps syncing every object directory.
- `create_detached_worktree` for other callers, which keeps its full checkout.

## Design

Numbers and method: [reports/planner-261226-1516-baseline.md](reports/planner-261226-1516-baseline.md).

### Fsyncs

**After a fetch.** The land lists the objects between the old and the new tip and syncs the directories that hold them,
through the function that already does this for commits (`sync_loose_objects`). Wherever it cannot tell, it syncs all
directories as today. That function remembers what it made durable; it must now remember separately whether the file
itself was synced, because a fetched object may already lie in the clone, written by plain Git without any fsync.

**What this gives up.** Today's loop also syncs, by accident, directories that other programs wrote to: a plain
`git commit` in another worktree, or a plain `git fetch` or `git push` that moved the old tip. In the last 200 moves of
`origin/main` here, 19 were plain fetches or pushes. After this plan nothing syncs those directories for them. The land
still syncs what it writes and pins. The owner decides this, see Beyond the rule.

**How much a live land saves.** It depends on how far the checkout is behind. One commit behind touches 7 object
directories in the median (250 at most), ten commits 135, forty nearly all 256. So a land soon after another saves
almost all of the loop, and the first land after hours saves little.

**Ref directories.** A new pin changes its own directory and the one above it. The directories higher up have nothing
new, so syncing them again adds nothing. The journal already remembers which directories this process made durable; ref
directories use the same memory. The common directory (`.git`) is always synced, because deleting a ref can rewrite
`packed-refs` there. After the syncs, the directory where the chain stopped is looked at again; if another process removed
or replaced it meanwhile, the whole chain is synced. The syncs of one step run at the same time, as Publication already
does.

### Candidate (D5)

Who reads the files in `LandCandidate.worktree`? The merge, the publish check (`git status`), cleanup, and the proof that
recovery uses, which reads the changed paths only. Nothing builds or tests there: since 2026-12-16 the land runs no
command, and the land crate never uses the path. So a full checkout is not necessary.

The candidate stays a linked worktree with the same journal steps, pins and removal. It starts with an index equal to the
target, every entry marked skip-worktree (Git's mark for "absent on purpose"), and no files on disk except the tracked
`.gitattributes`. Git's own merge then writes exactly the files it changes. Three things make it behave like a full one,
each tried with raw Git:

- **`.gitattributes` on disk.** Git reads merge rules from the disk only. Without these files a rule such as `-merge` is
  ignored and a conflict merges silently. With them, four rule cases gave the result of a full checkout.
- **The mark is cleared on the changed files after the merge.** Git leaves it on modified files, and `git status` ignores
  edits to marked files.
- **The candidate's status reads run with `core.sparseCheckout=true`** on that one command. Git then reports a marked file
  that is on disk after all. The setting is never written to a configuration, and other worktrees are read as today.

Creating, merging and removing took about 0.2 s instead of 2.2 s in raw Git.

### Alternatives rejected

- **Always keep the fetched pack** (`fetch.unpackLimit=1`): only two directories to sync, but one more pack per fetch,
  and automatic repacking is off, so every later Git read gets slower.
- **Sync all object directories at once instead of in turn**: less elapsed time, same count, still work for nothing.
- **`syncfs`**: one call, but it flushes the whole disk, including the builds of every other agent.
- **No worktree at all** (`merge-tree` and `commit-tree`): saves little more time. Recovery's proof would need another
  way to know the bytes on disk, and the journal records name the worktree.
- **A sparse checkout set up in the configuration**: it changes the repository's configuration and needs the list of
  changed files first.
- **Keep the full checkout and record it as necessary** (allowed by D5): no risk, but about 2 s of every branch land stay,
  most of them while other lands wait.

### Prior art

`sync_loose_objects`, `sync_ref_dirs`, the journal's memory of durable directories, `update-index --skip-worktree` and
the journalled worktree creation all exist and are reused. The full candidate dates from the time when the land ran tests
in it; plan `261215-1220-land-trunk-transaction-only` removed that use. `git log -S no-checkout` finds no earlier small
candidate in this crate.

### Order

This plan waits for `261226-1233-drop-declared-files-from-land-and-sync`, which is running. That plan removes the code
that writes caller-supplied files into the candidate, in the same functions of `land.rs`; with it gone, only the merge
writes there. The draft `261226-1015-land-protects-submodule-and-nested-git-content` also edits `refs.rs` and
`tests/land.rs`, in other functions; whichever lands second merges.

### Risk map

| Component | Risk | Proof |
|---|---|---|
| the list of fetched objects misses a directory | high: an object lost in a power cut, seen only later | criterion 2; anything unreadable falls back to syncing all |
| a ref directory wrongly taken as durable | high: a pin or its removal lost | criterion 3; identity is device, inode and birth time, as the journal uses |
| the small candidate merges differently from a full one | high: a wrong tree on main | criterion 4 compares it with a full checkout, merge rules included |
| an edit in the candidate goes unnoticed | high: lost work | criterion 5 |
| a crash leaves a half-made candidate | medium: a leftover directory | criterion 6 |

impact-analysis: full (GitNexus present). The callers named here come from a text search, repeated by the lead before
each edit.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Rule for the object directories a fetch must sync, and the one full sweep | `git` | survivor: git; retired: `sync_downloaded_objects` in remote.rs and the body of `sync_all_objects` in publication.rs; at: packages/git/rust/src/objects.rs |
| Ref directories use the journal's memory of durable directories | `git` | extends `sync_ref_dirs`; at: packages/git/rust/src/refs.rs |
| Candidate creation with only `.gitattributes` on disk, and the status read that sees unexpected files | `git` | crate-private, through the existing journalled creation; at: packages/git/rust/src/worktree.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Fsync only what the step wrote](phase-01-fsync-what-changed.md) | - | packages/git/rust/src/objects.rs, packages/git/rust/src/remote.rs, packages/git/rust/src/publication.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/wal.rs, packages/git/rust/tests/refs_remote.rs | 1 | draft |
| 2 | [The candidate holds only the changed files](phase-02-small-candidate.md) | - | packages/git/rust/src/worktree.rs, packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/land_crash_matrix.rs, packages/git/rust/tests/incidents.rs, test/git/land.test.mjs | 1 | draft |
| 3 | [Measure again and record the reasons](phase-03-measure-and-record.md) | 1, 2 | docs/platform/git/spec.md, changelog.d/261226-1516-land-fsync-and-candidate-cost.md, plans/261226-1516-land-fsync-and-candidate-cost/** | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the plan branch | fgos land 261226-1516-land-fsync-and-candidate-cost/plan | lead |

### Cleanup
Standing rule. The work directories of the measurement (about 1 GB each) are the lead's own scratch and go when phase 3
ends.

### Beyond the rule
| item | question |
|---|---|
| D3 is read as covering what the land writes and pins. The accidental sync of directories that plain Git commands wrote to goes away. | asked in the approval question |

### Split
Two independent changes in parallel, then one phase that measures the combined tree. One land: each change is undone by
a revert, and neither changes a stored format.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Reader: two fresh agents that did not write the plan, one for the reality check and one red team. Neither wrote a file.
Worst case: a power cut right after a land could lose an object that a plain Git command wrote shortly before and that
today's loop would have synced by accident; main or a branch then names a missing object. What is on origin can be fetched
again. For the candidate, a merge rule or an edit that the tests do not cover could go unnoticed; the red team found one
such case, now in criterion 4.
Not checked: a real power cut; any Rust or Node test, since nothing is built yet; macOS, Windows and other filesystems; the
limits of criterion 1, which are estimates (about 119 and 255 to 266 calls); the lead's own permission to run `strace` and
`fgos coding verify` (`can-i` answers for the planner only); the overlap with the plan `261224-0746`, which also edits `wal.rs` and `worktree.rs`.

| finding | disposition |
|---|---|
| Without `.gitattributes` on disk the small candidate ignores merge rules, and a conflict can merge silently | accepted: the files are put on disk first; the cases are in criterion 4, compared with a full checkout |
| Git keeps the mark on modified files, so an edit is not seen by the publish check | accepted: the mark is cleared after the merge; criterion 5 |
| An edit to a file that was never on disk is not seen, and cleanup would delete it | accepted: the status reads of the candidate use `core.sparseCheckout=true`; criterion 5; `incidents.rs` joined the footprint |
| The memory of durable objects would skip the file sync a scoped commit needs | accepted: the two facts are remembered separately; criterion 2 |
| A chain cut short can miss a removal when another process prunes directories meanwhile | accepted: the last directory is checked again after the syncs; criterion 3 |
| "Objects behind the old tip are durable" is false when plain Git moved it, and this narrows D3 | accepted: the text is corrected and the owner is asked, Beyond the rule |
| A half-made candidate is not removed, and the rollback text was wrong about it | accepted: criterion 6 and the rollback say it is kept, as an interrupted checkout is today; every gap is tested |
| A damaged object would now refuse the fetch, and symlinked directories outside the list would pass | accepted: damage falls back to the full sync, and all entries are still checked for symlinks |
| The limit of 275 for a branch land has little margin | accepted: 285; without the ref change the estimate is 296, so the limit still proves it |
| The staged-tampering test of the plan before this one would fail | accepted: solved by clearing the mark; phase 2 names the test |
| The crash test's way in was not named | accepted: phase 2 names it |
| A live land may save less than the measurement | accepted: said in the Design with the reader's numbers |
| Second reading: falling back after a failed fsync could hide a disk error | accepted: only three named refusals fall back; phase 1 step 3 |
| Second reading: `fgos worktree remove` on a kept candidate would still miss an edit | accepted: the shared check decides; criterion 5 |
| Second reading: a user setting could switch the detection off, and a sparse repository would refuse lands | accepted: both settings are fixed per command, tried with raw Git; criterion 4 |
| Second reading: Git's own check in `git worktree remove` would miss an edit made just before it | accepted: the settings are passed there too; phase 2 step 4 |
| Replacement refs could hide fetched objects | rejected: the Git driver passes `--no-replace-objects` on every call (`driver.rs`) |
| Submodule entries are not in criterion 4 | rejected: the merge gave the same tree, and a candidate with submodules is already refused removal today |

## Risks and rollback

- A power cut cannot be simulated here. The proof is which directories are synced and in what order, not a real cut.
- The counts depend on the measured repository. Criterion 1 is judged on the plan's script only; a live land with a
  larger fetch syncs more directories, at most as many as today.
- Rollback: `git revert` of the land commit. Journal records keep their form, so releases before and after can read each
  other's records. An older release removes a finished small candidate like any other, but does not notice an edit to a file
  that was never on disk. A revert does not repair a wrong merge that already reached main; criterion 4 guards that.
