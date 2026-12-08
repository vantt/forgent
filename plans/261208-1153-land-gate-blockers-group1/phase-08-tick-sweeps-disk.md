# Phase 8: The watcher tick sweeps the disk

Capability: `code:implement`. Row: `p-inh62ci72t` (the sweep and the delivered worktrees). Acceptance criteria 6 and 14.
Depends on phases 1 (the floor refusal) and 2 (head targets in the trim).

Why on the tick and not on a land: phase 1 refuses a land below the floor, and the per-land free of candidates
(`free_retained_candidates`) runs inside a land, so a full machine would never free itself. The tick already tends
heads (`tend_heads`) and runs without a person.

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `tend_heads` (line about 1879) and the tick's step list; `raise_tending_failure`
  (one event per failed step, id from rule and subject).
- The doors to call, never to copy: `free_retained_land_chains` and `free_dead_gate_candidates` (git driver,
  `packages/git/rust/src/land.rs:1131`), `reap_release_checkouts` (`head_request.rs:3272`), `trim_land_target`
  (`apps/fgos/src/wiring/worktree.rs:335`, which holds the land merge slot without waiting), and the delivered-removal
  door behind `fgos worktree remove --delivered-to <ref> --discard-ignored` (`packages/execution/checkout/src/remove.rs`,
  `packages/git/rust/src/worktree.rs:1361`).
- `docs/platform/git/spec.md` (2026-11-29 free of candidates) and `plans/standing-orders.md` (cleanup is the
  supervisor's by `--delivered-to`).
- `core/config-standard/cleanup.yaml`: `ttlDays`, `leafTtlDays`, `diskFreeFloorGb`.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`plans/261208-1153-land-gate-blockers-group1/reports/disk-sweep-measure.md`,
`changelog.d/261208-1153-land-gate-blockers-disk-sweep.md`.

## Steps

1. Prior art: `git log -S'tend_heads'`, `-S'free_dead_gate_candidates'`; list in the land message which doors the
   sweep calls.
2. Measure the "before" read-only on this machine: sizes of `.fgos/runtime/git-candidates` (9.0 GB in 4 entries on
   fg-server at planning time), `<worktrees>` delivered worktrees, `/tmp/mbx-confined-*`, release-check checkouts,
   and `fgos worktree targets --json`; write them in `reports/disk-sweep-measure.md`.
3. Add one step `tend_disk` beside `tend_heads` in the full tick (not the idle-mode early exit when nothing is
   pending). Order: free finished and dead candidates (the git doors, for the tick's writer and writers proven dead);
   reap leftover check checkouts; trim every shared and head target; then remove delivered worktrees. Every step is
   best-effort: a failure raises one `disk-sweep` tending event (named code, no paths of other users) and never stops
   the tick or the next step.
4. Delivered-worktree rule, in one function with its own test: a linked worktree is removed only when (a) its tip, or
   its tree, is delivered to the trunk (the same judgement `worktree remove --delivered-to` makes), (b) it is clean,
   (c) no process uses it (`in_use_by_process`), (d) it is not registered to a plan lead that is live, and (e) its last
   activity is older than the idle period (the stricter of 1 hour and `cleanup.leafTtlDays`). A fresh worktree at the
   trunk tip fails (e) and is kept. The removal goes through the existing door with `--delivered-to <trunk>` and
   `--discard-ignored`; a worktree the door keeps is listed, never forced.
5. Sweep only when the tick is below `cleanup.diskFreeFloorGb`, except candidates of dead writers and check checkouts,
   which are freed on every tick (they are never in use).
6. Record the "after" and the freed total in the report on the live machine (host step `fgos git recover` once for the
   pre-fix leftovers, then the sweep's own result).
7. Changelog fragment.

## Verify

Owning proof: `apps/fgos/tests/supervision_verbs.rs`, a tick over a fixture project below the floor (floor set above
real free space) that has a dead candidate, a delivered clean idle worktree, a delivered fresh worktree, a delivered
worktree a fake process uses, and an over-budget head target: it frees the first, removes the second, keeps the
third and fourth, trims the fifth, and a second tick changes nothing. A failing step raises one event and the other
steps still run. Why no existing test proves it: `supervision_verbs.rs` covers wake and tending of heads only.
`cargo test -p fgos --test supervision_verbs` (the sweep cases), then `cargo test -p fgos-supervision`.

## Rollback

Revert the commit; deactivate by activating the previous release. Nothing the sweep removes is undelivered work.
