# Phase 09: Cleanup rules and daily digest

Discussion D4, §3 rows 5-7 and 13 (leftover fixture timer); task §7.6. Criteria 6, 7.

## Inputs

- `apps/fgos/src/wiring/supervision.rs` (`sweep_worktrees`, `sweep_targets`: the floor gate), the disk-sweep keeper
  rule of phase 07.
- `fgos worktree remove` with `--branch` (phase 02), `fgos worktree targets --reap`.
- `packages/distribution/rust/src/timer.rs` (`stranded_units`, retired markers from phase 05).
- `core/config-standard/cleanup.yaml` (`ttlDays`, `leafTtlDays`, `diskFreeFloorGb`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Detect (watcher definitions or tick rows, read-only), one event per stable id:
   `worktree-delivered:<path>:<tip>`, `branch-merged:<name>:<tip>`, `worktree-abandoned:<path>:<tip>` (idle past
   `cleanup.ttlDays`, no live session in it, no running plan or open discussion naming its branch, no held claim),
   `branch-unmerged:<name>:<tip>` (same idle test), `branch-remote:<name>:<tip>` (merged remote branches),
   `timer-leftover:<unit>` (a fgOS-managed unit of a retired kind, or of another project whose main checkout has no
   commit within `cleanup.ttlDays`).
2. Keep, with no disk gate: `worktree-delivered` -> `fgos worktree remove <path> --delivered-to <trunk>
   --discard-ignored` (idle floor `max(3600 s, leafTtlDays)` as today); `branch-merged` -> `fgos worktree remove
   --branch <name> --delivered-to <trunk>`; closed-lane targets -> `fgos worktree targets --reap` every run. The shared
   build-directory trim stays floor- and budget-gated.
3. Report only: the other kinds are never acted on. Keeper rule `cleanup-digest`, run by the daily scheduler job:
   one mailbox message per machine to the secretary listing every report-only finding not yet sent, then marks them
   handled; an id is never sent twice.
4. Rewrite the `cleanup.ttlDays` doc line (D6 c): it is the idle age after which a never-delivered worktree or
   unmerged branch is reported, and the head build-directory reap age; the Node "cleanup stage" text goes.
5. Tests: a delivered worktree is removed with free disk far above the floor; a merged branch is deleted; an
   abandoned worktree and an unmerged branch are reported once, never deleted; two digest runs send each id once; a
   remote branch is never deleted.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs` and
`fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit; freed items were delivered work, recoverable from trunk.

## Landing notes (2026-12-21)

- Delivered: detection (`watcher::Definitions::cleanup_findings`, host side in `apps/fgos/src/wiring/supervision/cleanup.rs`, scan throttled to
  15 min), keeper rules in `keep.rs` (`worktree-delivered`, `branch-merged` acted with no disk gate, own route so never a supervisor wake;
  a door refusal keeps the event open), `keep::digest` and the new verb `fgos keeper digest` (the `cleanup-digest` scheduler job already named
  it), `worktree targets --reap` as an always-on disk-sweep step, `sweep_worktrees` deleted. `Notifier` gained `send`; `list_branches` accepts
  `refs/remotes/`. The plan row's footprint names `keeper.rs`; the rules live in `keep.rs` since phase 06, so that file and `queue.rs`,
  `inspect.rs`, `command-routes.json` were touched too.
- Digest recipient is `watcher.notifyTo` (the existing notify knob); null means nothing is sent and the findings stay open.
- `timer-leftover` covers only `stranded_units` (project or binary gone, retired markers included); "another project with no commit within
  ttlDays" is not delivered.
- Step 4 (the `cleanup.ttlDays` doc rewrite) is not landed: `.fgos/config.yaml` copies the doc line and the commit hook checks it against the
  installed standard, so the wording waits for a release (same cause as phase 06). Follow-up row opened.
- Presence row p-yp2g5xvejt is outside this footprint; untouched.
