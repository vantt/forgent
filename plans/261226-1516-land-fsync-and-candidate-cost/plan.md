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
  - packages/git/rust/tests/worktree.rs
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
  Git reads only the changed ones.

After this plan a land syncs the directories it wrote to, and the candidate holds only the files the merge changes. What
fgOS guarantees after a power cut stays the same (D3). The remaining fsyncs are recorded with the reason for each.

## Acceptance criteria

1. [core] On the plan's measurement, a paths land makes at most 130 fsync calls (367 today) and a branch land at most
   275 (544 today). `reports/after.md` gives both counts, the elapsed fsync time, the times of both lands and the loads,
   before and after (D1, D2, D4), and names the guarantee each remaining group carries. Command:
   `measure/measure-lands.sh <checkout> <empty directory>`.
2. [core] After a fetch, every object directory that holds a loose object between the old and the new tip was synced
   before the ref moves, and so were `objects/pack` and `objects/`. With no old tip, or a list that cannot be read, all
   object directories are synced as today. A symlinked object directory is still refused. Proof:
   `a_fetch_syncs_the_directories_of_what_it_brought_and_all_of_them_without_an_old_tip` in
   `packages/git/rust/src/objects.rs`, and one wiring case in `packages/git/rust/tests/refs_remote.rs`.
3. [core] A ref's directories are synced up to the first one already durable, and the common directory always. A
   directory that was removed and made again counts as new. Proof:
   `a_ref_chain_is_synced_up_to_the_first_durable_directory_and_the_common_directory_always` in
   `packages/git/rust/src/refs.rs`.
4. [core] A land candidate holds exactly the files the merge adds or changes, with the bytes and modes of a full checkout,
   and its commit's tree equals `git merge-tree`. The test covers a modified, added, deleted and renamed file, a
   directory replaced by a file, a symlink, a file with `eol=crlf`, and a tracked `.fgos/` file changed and unchanged.
   Proof: `a_candidate_holds_only_the_files_the_merge_changes` in `packages/git/rust/tests/land.rs`.
5. [core] What the publish checks today is still refused: an edited or staged file in the candidate gives
   `land-candidate-dirty`. Proof: the existing `mismatch_and_candidate_edits_never_publish` passes unchanged.
6. [core] A land stopped at any recorded step still recovers as today. Proof: `land_crash_matrix.rs` passes with no
   assertion changed, and a new case in `packages/git/rust/tests/worktree.rs` stops while the small candidate is being
   created and shows that recovery removes it or names it, and that the next land goes through.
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
through the function that already does this for commits (`sync_loose_objects`). Objects behind the old tip were made
durable when that tip was recorded, so they need nothing. A first fetch has no old tip and syncs everything.

**What this gives up.** Today's loop also syncs, by accident, directories that other programs wrote to, for example a
plain `git commit` in another worktree. fgOS never promised those, and Git gives no such promise either. The land still
syncs the objects and pins it names itself.

**Ref directories.** A new pin changes its own directory and the one above it. The directories higher up have nothing
new, so syncing them again adds nothing. The journal already remembers which directories this process made durable; ref
directories use the same memory. The common directory (`.git`) is always synced, because deleting a ref can rewrite
`packed-refs` there. The syncs of one step run at the same time, as Publication already does.

### Candidate (D5)

Who reads the files in `LandCandidate.worktree`? The merge, the publish check (`git status`), and the proof that recovery
uses, which reads the changed paths only. Nothing builds or tests there: since 2026-12-16 the land runs no command, and
the land crate never uses the path. So a full checkout is not necessary.

The candidate stays a linked worktree with the same journal steps, pins and removal. It starts with an index equal to the
target and no files on disk, each entry marked skip-worktree, which tells Git that the file is absent on purpose. Git's
own merge then writes exactly the files it changes. This was tried with raw Git on nine kinds of change; the trees and
bytes were equal, and creating, merging and removing took about 0.2 s instead of 2.2 s.

### Alternatives rejected

- **Always keep the fetched pack** (`fetch.unpackLimit=1`): only two directories to sync, but one more pack per fetch,
  and automatic repacking is off, so every later Git read gets slower.
- **Sync all object directories at once instead of in turn**: less elapsed time, same count, still work for nothing.
- **`syncfs`**: one call, but it flushes the whole disk, including the builds of every other agent.
- **No worktree at all** (`merge-tree` and `commit-tree`): saves little more time. Recovery's proof would need another
  way to know the bytes on disk, and the journal records name the worktree.
- **Git's sparse-checkout setting**: it writes to the repository's configuration and needs the list of changed files
  first.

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
| the small candidate merges differently from a full one | high: a wrong tree on main | criterion 4 compares it with `git merge-tree` |
| a crash leaves a half-made candidate | medium: a leftover directory | criterion 6 |

impact-analysis: full (GitNexus present). The callers named here come from a text search, repeated by the lead before
each edit.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Rule for the object directories a fetch must sync, and the one full sweep | `git` | survivor: git; retired: `sync_downloaded_objects` in remote.rs and the body of `sync_all_objects` in publication.rs; at: packages/git/rust/src/objects.rs |
| Ref directories use the journal's memory of durable directories | `git` | extends `sync_ref_dirs`; at: packages/git/rust/src/refs.rs |
| Candidate creation without files on disk | `git` | crate-private, through the existing journalled creation; at: packages/git/rust/src/worktree.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Fsync only what the step wrote](phase-01-fsync-what-changed.md) | - | packages/git/rust/src/objects.rs, packages/git/rust/src/remote.rs, packages/git/rust/src/publication.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/wal.rs, packages/git/rust/tests/refs_remote.rs | 1 | draft |
| 2 | [The candidate holds only the changed files](phase-02-small-candidate.md) | - | packages/git/rust/src/worktree.rs, packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/worktree.rs, test/git/land.test.mjs | 1 | draft |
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
None.

### Split
Two independent changes in parallel, then one phase that measures the combined tree. One land: each change is undone by
a revert, and neither changes a stored format.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Pending: a fresh reader reads the landed draft.

## Risks and rollback

- A power cut cannot be simulated here. The proof is which directories are synced and in what order, not a real cut.
- The counts depend on the measured repository. Criterion 1 is judged on the plan's script only; a live land with a
  larger fetch syncs more directories, at most as many as today.
- Rollback: `git revert` of the land commit. Journal records keep their form, so releases before and after can read each
  other's records, and an older release removes a leftover small candidate like any other.
