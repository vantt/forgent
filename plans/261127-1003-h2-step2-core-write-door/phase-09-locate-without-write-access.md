---
phase: 9
title: "Locate reads main's index without write access, and every call is counted"
status: draft
dependencies: [5]
---

# Phase 9: locate without write access, every call counted

Decisions D12 and D13; WD-D1. The refusals of phase 14 are only fair once this works.

## Inputs

- `reports/planner-261227-1650-door-trials.md`, section 1: what was proven, and the danger of `start_over`.
- `packages/semantic-search/rust/src/prepare.rs` and `session.rs`; `packages/documentation/rust/src/space.rs`;
  `apps/fgos/src/wiring/doc_locate.rs`.
- `record_claim_frictions` in `packages/execution/engine/src/steps/settle_attempt.rs`: how a settled run hands a worker's
  records to a host door. `RecordDoor` in `packages/observe/rust/src/record/store/door.rs`.
- `docs/platform/semantic-search/spec.md` sections 6, 11 and 12.

## Footprint

The row of phase 9 in `plan.md`.

## Steps

1. **One index per project.** From a linked worktree, `fgos doc locate` resolves the main checkout (`fgos_git::main_checkout_root`)
   and opens its index with main's `docs/` as the corpus. Never hand the worktree's `docs/` to that index: `prepare` would delete
   it and build it again. The mention scan keeps reading the worktree. A candidate whose file is gone from the worktree is dropped.
   **From a linked worktree the index is always opened without writing**, also when the directory could be written: a branch that
   raises the pkm tag must not upgrade the database the active release reads. pkm `v0.9.0` has no read-only session, and opening one opens the
   graph database for writing. So such a session gets a private copy of `graph.db` (36 MB) in the caller's temporary directory, removed when
   it closes. The copy takes the `-wal` file too and is made while holding `graph.db.lock`, so a session writing in main cannot tear it; a busy lock
   answers `partial`. The session reads `search.db` in the reader role that starts no worker (`reports/planner-261227-1650-door-trials.md`, section 1, row 2).
2. **Open without writing.** When the space directory cannot be written (`EROFS`, `EACCES`), `open` uses the stored profile, packs
   and database as they are. It writes nothing, starts no worker and never starts over. No index yet answers `starting` with an
   action that names the command and where to run it. An index of another declaration digest answers `broken` with the reason.
   A call from the main checkout that can write stays as it is today.
3. **Who refreshes, and how old the answer is.** A call from a linked worktree outside a cage starts main's index worker through the
   installed command of the main checkout (`.fgos/installation/bin/fgos search-space status --space doc-locate --wait 1`, detached), so only
   the active release ever writes that index. It is still "only when someone asks" (semantic-search section 6): no timer, no warming after a
   land. The commit check is such a caller. Start nothing when a worker already holds the index. A space never opened on this machine is not built by that command:
   there the installed `fgos doc locate` runs in the main checkout with the same draft, once, and its record is marked as a refresh and not counted.
   So the first call outside a cage builds the index, and nobody has to do it by hand. The answer gains `indexUpdatedAt` and `staleDocuments`, the number of corpus files in main
   changed since; `ready` alone does not say this (on 2026-12-27 it said `ready` over an index last written on 2026-12-19).
4. **Count every call.** Record a failed and a partial call too. The record goes to main's store. Where that cannot be written, append it
   to `records.jsonl` in the attempt's outbox, whose path the launch passes in the environment.
5. **Collect them.** One function hands each line of that file to `RecordDoor`: only `fgos.doc.*` kinds, with the run or session as a ref.
   It reads at most 1 MiB; what lies beyond is counted into one last record (`dropped`), so the number of calls stays right. A bad line is
   warned and skipped, and nothing changes the run's result. The caller in the cage mints the record id (today `locate_record` leaves it
   empty), so a second sweep is harmless. A worker's run calls it in `settle-attempt`; a head's attempt has no such step
   (`attempt_steps` in `packages/run-supervisor/rust/src/controller/launch.rs`), so `finalize-home` calls it there, before the homes go.
6. **What is proven here and what is proven live.** Launch, settle and `fgos` in a cage all run the activated release, so a real worker cannot
   run this phase's code before a release. Here: the tests below. Live: phase 14 step 1, on the activated release, before anything refuses.
7. **Spec.** Semantic-search sections 6, 11 and 12: a linked worktree reads main's index; the row "Per-worktree index" is no longer true.

## Verify

```bash
cargo test -p fgos-semantic-search
cargo test -p fgos-documentation
cargo test -p fgos-execution-engine --test settlement
cargo test -p fgos --test all doc_locate
fgos coding test run --base h2-step2-core-write-door/plan
```

New cases: a space directory with mode 0500 answers with candidates and its files keep their bytes; a call from a linked worktree
leaves `search.db`, `graph.db`, the profile and the digest of main's index byte for byte, also when it can write, and leaves no private copy behind; `staleDocuments` counts a changed file; a head's attempt is collected; no index in a read-only directory; a failed call leaves one record; a settled run
with a malformed line records the good ones. Take the exact package and test names from the crates' `Cargo.toml`.

## Rollback

Revert the commit. The index format does not change; a worktree call answers `broken` again.
