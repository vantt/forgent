---
contract: plan-v1
title: "A caller can no longer write content over a Git conflict, so a lost executable bit is always refused"
status: running
blockedBy: []
footprint:
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/sync.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/lib.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - packages/git/rust/tests/support/land.rs
  - packages/git/contracts/wal-record.v1.schema.json
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - packages/execution/node-addon/src/git/sync.rs
  - apps/fgos/tests/session_write_publish.rs
  - apps/fgos/tests/windows_git_custody.rs
  - test/git/land-fixture.mjs
  - test/git/land.test.mjs
  - scripts/git/e3-bench.mjs
  - docs/platform/git/spec.md
  - plans/261226-1233-drop-declared-files-from-land-and-sync/**
lead: head:lead-forgent-261226-1233-drop-d-5e606
host: fg-server2-jdp2bv
base: 506b5b14484a76b6df75c2fe4f97c98c8c6a9281
source:
  - plans/discussions/ds-grvuf3c2mk-discover-p-qvudub6mti/DISCUSSION.md
  - p-qvudub6mti
created: 2026-12-26
---

# A caller can no longer write content over a Git conflict, so a lost executable bit is always refused

Mode: standard (3 flags: data model, public contract, existing covered behaviour). Not smaller: it changes the request
two Git operations accept, and the journal must still read what older releases wrote.

## Outcome

The Git layer (`packages/git`) let a caller hand it "declared files": a path and its content, written over a conflict.
The content carried no executable bit. When two sides added the same file, one executable and one not, the conflict
counted as solved and the bit was lost without a word (reproduced, see the discussion).

After this plan Land and Sync accept no such files. Land refuses every conflict and names the file; Sync leaves a
conflict open for the caller, as today. Operations an older release recorded with declared files still read and recover.

## Acceptance criteria

1. [core] The Land and Sync requests of `packages/git` accept no declared files:
   `rg "LandFile|apply_declared_files|write_declared_file" packages` finds nothing.
2. [core] At the Land port of `packages/git`, two sides that add the same file with the same content, one 755 and one
   644, are refused `land-conflict-aborted`; the refusal names the file and main does not change. Proof: a case in the
   existing conflict test of `packages/git/rust/tests/land.rs`,
   `a_prepare_that_fails_after_the_candidate_exists_removes_it_and_names_the_refusal`.
3. [core] Land and Sync journal records that name declared files, in both recorded forms (content, and blob id), still
   read and recover. Proof: `intent_recorded_with_declared_files_by_an_earlier_release_reads_and_compacts` in
   `packages/git/rust/src/wal.rs` (Land and Sync, each form), and one recovery test per operation, over both forms, in
   `packages/git/rust/tests/land_crash_matrix.rs` and `packages/git/rust/tests/scoped_commit_sync.rs`.
4. [core] A Land or Sync recorded by an older release without declared files still answers a retry with the same id, and
   a changed request is still refused `operation-id-reused`. Proof: one test each in `packages/git/rust/src/land.rs` and
   `packages/git/rust/src/sync.rs` that calls the digest function the port itself calls and compares it with a fixed
   value taken from the code before the change.
5. [core] `cargo test -p fgos-git -p fgos-land` passes, and `docs/platform/git/spec.md` no longer describes declared
   files as something a caller can do.

## Non-goals

- Carrying the executable bit in the old mechanism (rejected by D1).
- Deleting the Node addon crate (`p-eugmkzzdpa`). Only its reading of `files` goes.
- Removing `prepare_sync` itself. It keeps a merge open for a check and only loses its `files` argument.
- Changing how a land compares the paths of the branch and of main.
- A new journal format. New Land records keep the empty `files` list, so an older release still reads them.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Name for the old recorded form that holds the content, next to its only reader | `git` | survivor: git; retired: `LandFile` as a request type; at: packages/git/rust/src/wal.rs |
| The conflict refusal of Land names the conflicted paths | `git` | uses the existing `with_diagnostic`; at: packages/git/rust/src/land.rs |
| Journal schema describes both old forms of `files` | `git/wal-record.v1.schema` | corrects the description of records that already exist; no new form |

## Design

**One retry rule kept without a second type.** Land's request digest covers the whole request, including an empty
`files` list. `LandIntentRequest` in `wal.rs` has the same fields in the same shape and keeps `files` for old records.
So `LandIntentRequest::of(req)` always writes an empty list, and one function, `land_request_digest`, hashes it: the value
does not change. The port hashes the request before it fills in the target, as today. Sync's digest already leaves out
an empty list, so `sync_request_digest` hashes the `SyncIntent` itself. Criterion 4 tests these two functions.

**Reading old records.** `IntentFile` keeps its two forms. The content form gets its own small struct in `wal.rs`,
with the same field names, because `LandFile` disappears. Path validation of recorded files moves there too. Recovery
never used the content, only the identity, so `continue`, `abort` and recovery of such an operation work as today. One
thing changes: sending the same request again cannot match it, because a caller can no longer send the files. That retry
is refused `operation-id-reused`, for Land and for Sync.

**The refusal names the file.** Today the refusal from `packages/git` carries only Git's stderr, and Git prints the
conflict on stdout. The code already reads the conflicted paths, so it adds them to the refusal's detail. The branch
land (`packages/land`) names them from its own earlier check, unchanged.

### Alternatives rejected

- Keep the field and refuse when it is not empty: a caller-facing field that can only fail, and a second path to delete.
- Drop `files` from the Land record too: an older release could not read new records, which is a format change.

### Prior art

Declared files came with the first Land (`78429d1dda`, 2026-10-20) for the Node merge code, which is deleted. Since
2026-12-16 the branch land passes none, and the Git spec (section 9) names this removal as a follow-up after one release.
Releases have shipped since. Callers left: the Node addon, a bench, fixtures and tests.

impact-analysis: full (GitNexus present); the evidence used here is a text search of the names, listed in phase 1.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Remove declared files](phase-01-remove-declared-files.md) | - | packages/git/rust/src/land.rs, packages/git/rust/src/sync.rs, packages/git/rust/src/wal.rs, packages/git/rust/src/lib.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/land_crash_matrix.rs, packages/git/rust/tests/scoped_commit_sync.rs, packages/git/rust/tests/support/land.rs, packages/git/contracts/wal-record.v1.schema.json, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, packages/execution/node-addon/src/git/sync.rs, apps/fgos/tests/session_write_publish.rs, apps/fgos/tests/windows_git_custody.rs, test/git/land-fixture.mjs, test/git/land.test.mjs, scripts/git/e3-bench.mjs, docs/platform/git/spec.md | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the plan branch | fgos land 261226-1233-drop-declared-files-from-land-and-sync/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The discussion says an unfinished operation that recorded declared files recovers as today. It does, by continue, abort and recovery. But repeating its original request, which today continues a Sync or replays a Land's receipt, is refused. No caller in this repository sends such a request. | q-h2gof73wgv: Approve |

### Split
One phase and one land: a field and its callers compile only together, and one revert undoes it all.

## Owner questions

- `q-h2gof73wgv` (approval of this plan, its run frame and the item under Beyond the rule): the owner chose `Approve`, 2026-12-26.
- `q-6jreeyxlru` (up to two replacement cases, dispatches=16, mutatingDispatches=3, rigorFloor=high each, after the
  scheduler spent the first ones on early reviews): the owner chose `Approve`, 2026-12-26.

## Reality check

Reader: two fresh agents that did not write the plan and wrote no file: one checked it against the code, one tried to
break it.
Worst case: an unfinished operation with declared files, written before the upgrade, can no longer be retried with its
original request, only continued, aborted or recovered. No data is lost. No formula or threshold is added.
Not checked: whether any journal, here or in another project, holds an unfinished operation with declared files (reading
`.git` was blocked; the engine records none, so none is expected). No build or test was run. Windows and macOS.

| finding | disposition |
|---|---|
| The digest proof could pass while the port hashed something else, breaking retries across the upgrade | accepted: port and test call the same function (criterion 4, steps 1 and 3) |
| Repeating the request of an old operation with declared files changes from accepted to refused, while the plan said "as today" | accepted: Design corrected, put to the owner under Beyond the rule |
| A draft plan edits the same part of `start_sync_inner`; the risk table denied it | accepted: named, with the rule for the second to land |
| `operation-id-reused` on an open Sync loses its only test | accepted: step 5 asserts it |
| The Sync recovery seed never opens a merge, so continue and abort of an old record stay unproven | accepted: step 5 uses a real merge, finished once and aborted once |
| Step 1 could not compile on the old code | accepted: step 1 rewritten |
| Step 2 could remove two store filters that must stay, and the `MERGE_HEAD` guard | accepted: step 2 names what stays |
| The conflict detail could hide the refusal on an odd file name, or be empty | accepted: step 2 |
| Old-record tests could drift together with the reader | accepted: step 5 asserts the raw JSON of both forms |
| Renaming the dirty-path test breaks a reference in the spec history | accepted: the name stays |
| The reason given for dropping the 64 KiB check was wrong for Land | accepted: corrected in step 6 |
| Spec line about the Land event sweep was missing from step 8 | accepted: added |
| A leftover `files` fails only for Land; Sync's addon ignores it | accepted: step 7 corrected; no JavaScript caller sends it to Sync |
| Nothing validates the schema file by test | deferred: recorded here; the edit is checked by reading, and a validator would be a new tool |

## Risks and rollback

| risk | level | what proves it |
|---|---|---|
| A record of an older release no longer reads, which blocks Git work in that repository | medium | criterion 3, both forms, both operations |
| A retry after an upgrade is refused because the digest changed | medium | criterion 4, against fixed values taken before the change |
| The Windows test file is not compiled on Linux, so a missed field shows only in CI | low | phase 1 verifies by search |
| Draft plan `261226-1015-land-protects-submodule-and-nested-git-content` edits the same stretch of `start_sync_inner` | medium | no order is needed for correctness; whichever lands second merges main by hand there, keeps both changes and verifies again |
| Running plans `261224-0746-git-status-one-journal-scan` (`wal.rs`) and `261226-0903-fast-p-7d3bxwnsxr` (`scoped_commit_sync.rs`) change the same files | low | other functions; same rule |

- No changelog fragment: `fgos land` already refused every conflict, so a user sees no change.
- Rollback: `git revert` of the land. New records are in today's format, so nothing needs repair first.
