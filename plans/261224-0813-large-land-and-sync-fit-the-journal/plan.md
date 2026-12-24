---
contract: plan-v1
title: "A land or sync of any number of files fits its journal record, and a pushed land never answers as failed"
status: draft
base: afd7f9fb3c7e3360231f148fd9ed8f11dd58d7e1
blockedBy: []
footprint:
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/sync.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/git/contracts/wal-record.v1.schema.json
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - docs/platform/land/spec.md
  - changelog.d/261224-0813-large-land-and-sync-fit-the-journal.md
  - plans/261224-0813-large-land-and-sync-fit-the-journal/**
source:
  - plans/discussions/ds-accws2xv53-discover-p-jratddrj7p/DISCUSSION.md
  - p-jratddrj7p
created: 2026-12-24
---

# A land or sync of any number of files fits its journal record, and a pushed land never answers as failed

Mode: standard (3 flags: data model, public contract, existing covered behaviour). Not smaller: it changes what crash
recovery reads.

## Outcome

fgOS writes each step of a Git operation to a journal, one record of at most 64 KiB per step. Two records list every
changed file, so they overflow at a few hundred files:

- Land (put a branch on main) overflows after the push. The work is on origin's main, yet the answer is a failure.
- Sync (merge main into a branch's checkout) overflows after the merge ran and leaves the merge open.

After this plan neither record grows with the number of files. And once the push of a branch land is known to have
reached origin, `fgos land` answers that the work is delivered. If moving the local main then fails, for any reason,
the answer carries a warning that names the repair.

## Acceptance criteria

1. [core] A land that changes 1,500 files publishes, and its `land-verified` record is under 4 KiB. Proof:
   `a_land_of_1500_changed_paths_publishes_with_a_bounded_record` in `packages/git/rust/tests/land.rs`; before the fix it
   fails with `record byte bound`.
2. [core] A land that changes more than 4,096 files publishes too; today it is refused `land-fingerprint-bound` at the
   same late point. Proof: a second case of the same test, with 4,200 small files.
3. [core] Recovery of a large land interrupted after its ref moved gives today's answers: an untouched old checkout is
   completed, a finished one is recognised, one with a user's edit is refused and left as it is. Land records already
   written with the file lists still recover the same way. Proof:
   `recovery_of_a_land_reads_the_digest_record_and_the_listed_record_alike` in
   `packages/git/rust/tests/land_crash_matrix.rs`, and the existing tests of that file pass with no assertion weakened.
4. [core] A sync that changes 1,000 files finishes, and each of its records fits the bound. Proof:
   `a_sync_of_a_thousand_paths_fits_the_record_bound` in `packages/git/rust/tests/scoped_commit_sync.rs`; before the fix
   it fails with `record byte bound`.
5. [core] A large sync that stops on a conflict can be continued, aborted, and retried after a hook refusal. Abort
   restores the files and their permission bits, and refuses a staged path that is not the sync's. Sync records already
   written with the lists still work. Proof: `a_large_conflicted_sync_continues_aborts_and_retries` in the same file, and
   the existing tests of that file pass with no assertion weakened.
6. [core] Once origin holds the commit, a branch land answers delivered: `Ok`, the landed commit, and a
   `checkout_warning` with the cause and `fgos git recover`. The operation stays open for recovery, and the branch and
   its worktree stay. Proof: `a_publish_that_fails_after_the_push_answers_delivered_and_names_the_recovery_verb` in
   `packages/land/rust/tests/land.rs`, which replaces the test that asserts a refusal there. A push whose result is
   unknown still refuses (`a_branch_land_whose_push_answer_is_lost_and_remote_unreadable_names_recover`).
7. [core] `cargo test -p fgos-git -p fgos-land` passes, and `docs/platform/git/spec.md` and `docs/platform/land/spec.md`
   state the new rules.

## Non-goals

- Raising the 64 KiB bound. Decision D2 asks for a refusal before anything happens, or records that do not grow.
- A very long `--writes` list. It sits in the land's first record, which is already checked before anything runs
  (`wal-record-too-large`), so it is refused with nothing published.
- Settling the open operation by itself after a failed local step. `fgos git recover` does that, as today.
- Undoing a merge when a later journal write fails for another reason, such as a full disk.
- The paths land (`fgos land --paths`): its commit record already holds a digest.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Digest form of the land's checkout proof, and its one comparison | `git` | replaces the listed form for new records; the old form is only read; at: packages/git/rust/src/land.rs |
| Journal step `sync-state-stored`, which names a Git blob holding the sync's lists, and the one reader of sync lists | `git` | reuses the durable blob write of Publication and the pin helpers of Refs; at: packages/git/rust/src/sync.rs |
| The new step in the journal schema | `git/wal-record.v1.schema` | adds one step; no existing step changes |
| A branch land answers delivered once origin holds the commit | `land` | extends the existing `checkout_warning`; no new field; at: packages/land/rust/src/land.rs |

## Design

### Land: digests (D3)

The record keeps the count of changed paths, one digest over the sorted pairs of path and fingerprint for the old state,
one for the next state, and the three index values it has today. Recovery lists the paths again with the same `git diff`
of target and candidate, both kept by pins, and compares digests. It never needed to name a single path. A listed record
is turned into the same digests when read, so there is one comparison. A side that holds an unreadable or unsupported
entry records no digest, and recovery refuses it as invalid, as today. The 4,096-path limit goes: it kept the record
small, and the 64 MiB limit on bytes read still bounds the work.

### Sync: a stored list (D3)

A digest is not enough here. Abort asks, path by path, whether a staged file belongs to the sync, and it restores
permission bits that nothing can recompute after the merge. So when the lists do not fit a record, they go into a Git
blob, written durably and held by a pin of the operation; the record is the new step `sync-state-stored` with the blob's
id and the index digest. The blob's id is its content hash, so damage is detected.

When the lists fit, the record is written as today: an ordinary sync costs no extra Git call, and an older release still
reads it. A separate step, not an optional field, makes the compiler show every reader.

### The answer (D2)

After an acknowledged push, or one read of origin that finds the commit, a failure of the local publish becomes a
delivered answer with a warning. The rule in the land spec stays: never rolled back, never pushed again, left for
`fgos git recover`.

### Alternatives rejected

- Splitting the sync lists over several records: a chain holds at most 16.
- Refusing large lands and syncs up front: D2 allows it, but such a plan could then never land.
- One stored list for land too: land needs no list, so it would add a pin for nothing.

### Prior art

`PathSet` (commit `98bb577ada`) did this for scoped commits, and `IntentFile` (2026-11-19) for declared files. The bound
dates from the first journal (`694ac49f90`). Both fixes reached only the first record of a chain.

impact-analysis: full (GitNexus present), but the evidence here is a text search: the readers of the two records are only
`land.rs`, `sync.rs`, `scoped_commit.rs` and `wal.rs` in `packages/git/rust/src`.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Bounded land and sync records](phase-01-bounded-records.md) | - | packages/git/rust/src/land.rs, packages/git/rust/src/sync.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/src/wal.rs, packages/git/rust/src/publication.rs, packages/git/rust/src/refs.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/land_crash_matrix.rs, packages/git/rust/tests/scoped_commit_sync.rs, packages/git/contracts/wal-record.v1.schema.json, docs/platform/git/spec.md | 1 | draft |
| 2 | [A pushed land answers delivered](phase-02-pushed-land-answers-delivered.md) | - | packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, docs/platform/land/spec.md | 1 | draft |
| 3 | [Integrate and close](phase-03-integrate.md) | 1, 2 | packages/git/contracts/mutation-census.v1.json, changelog.d/261224-0813-large-land-and-sync-fit-the-journal.md | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land 261224-0813-large-land-and-sync-fit-the-journal/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two parallel phases split by crate, then one land: each half is useful alone, and one revert undoes both.

## Owner questions

The approval question is asked after the reality check.

## Reality check

Reader: pending.
Worst case: pending.
Not checked: pending.

## Risks and rollback

| risk | level | what proves it |
|---|---|---|
| Recovery accepts a checkout it should refuse | medium | criterion 3: the user's-edit case for both record forms |
| The stored list is lost while a merge is open | low | it is pinned; criterion 5 runs `git gc --prune=now` before continuing. A missing blob refuses as recovery required |
| A caller reads success and expects the local main to have moved | medium | phase 2 step 4 checks each caller of a branch land |
| An older release cannot read `sync-state-stored` | low | it is written only for a sync that fails today |

- Plans `261224-0717-git-journal-drains-finished-transfers` and `261224-0746-git-status-one-journal-scan` also change
  `wal.rs`, and `261224-0738-land-refuses-second-plan-branch` changes the land crate. They touch other functions.
  Whichever lands second rebases; the census is regenerated, never merged by hand.
- Rollback: `git revert` of the land. First run `fgos git recover` and finish or abort any open large sync, because the
  reverted code cannot read the new land and sync records.
