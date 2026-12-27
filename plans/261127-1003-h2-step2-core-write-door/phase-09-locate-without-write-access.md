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
2. **Open without writing.** When the space directory cannot be written (`EROFS`, `EACCES`), `open` uses the stored profile, packs
   and database as they are. It writes nothing, starts no worker and never starts over. No index yet answers `starting` with an
   action that names the command and where to run it. An index of another declaration digest answers `broken` with the reason.
   When the directory can be written, everything stays as it is today, so a call outside a cage still refreshes the index.
3. **Say how old the answer is.** Add `indexUpdatedAt` to the answer, from the index itself. The index is refreshed only when someone
   asks from outside a cage (semantic-search section 6); the commit check of phase 14 is such a caller, so no timer is added.
4. **Count every call.** Record a failed and a partial call too. The record goes to main's store. Where that cannot be written, append it
   to `records.jsonl` in the attempt's outbox, whose path the launch passes in the environment.
5. **Collect them.** After a run is settled, hand each line of that file to `RecordDoor`: only `fgos.doc.*` kinds, at most 50 lines, with
   the run as a ref. A bad line is warned and skipped, and nothing changes the run's result. Ids are deduplicated, so a second
   sweep is harmless. Find out whether a head's attempt settles through the same step; if not, call the same function where its
   attempt is finalized.
6. **Prove it with a real worker.** The lead runs one read-only worker in the plan worktree whose only job is `fgos doc locate`, and one
   that writes. Keep both raw answers in the phase report: `state: ready`, candidates present, `git status` of main unchanged, and one
   record per call naming the run. If a worker cannot open the index, stop and raise `coordination-help`: criterion 15 is `core`.
7. **Spec.** Semantic-search sections 6, 11 and 12: a linked worktree reads main's index; the row "Per-worktree index" is no longer true.

## Verify

```bash
cargo test -p fgos-semantic-search
cargo test -p fgos-documentation
cargo test -p fgos-execution-engine --test all settle
cargo test -p fgos --test all doc_locate
fgos coding test run --base h2-step2-core-write-door/plan
```

New cases: a space directory with mode 0500 answers with candidates and its files keep their bytes; a call from a linked worktree
leaves main's index in place, also when it can write; no index in a read-only directory; a failed call leaves one record; a settled run
with a malformed line records the good ones. Take the exact package and test names from the crates' `Cargo.toml`.

## Rollback

Revert the commit. The index format does not change; a worktree call answers `broken` again.
