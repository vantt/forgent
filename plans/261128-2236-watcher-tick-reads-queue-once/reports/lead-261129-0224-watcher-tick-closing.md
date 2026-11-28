# Closing report: the watcher tick reads the supervision queue once

Plan 261128-2236, lead `head:lead-forgent-261128-2236-watche-dc5b6`. All four phases are done and the plan is done.

## Outcome against acceptance

| Criterion | Result | Evidence |
|---|---|---|
| 1 [core] measure before | met | `reports/measure-before.md`: the raise loop takes at least 63% of a 1767-1913 s tick |
| 2 [core] one queue read per tick for the raise step | met | `packages/supervision/rust/tests/watcher.rs`, `tests/queue.rs`; landed `6fa0aec3e6` |
| 3 [core] three consecutive full ticks within 60 s | met | `reports/measure-after.md`: 19 ticks since activation, 37-69 s apart at a 60 s interval, no `skipped-busy` |
| 4 [debt-ok] fold through `read_checkpointed`, cost before and after | met | `reports/measure-after.md`: median fold 6.45 s before, 3.66 s after; landed `a35c5c3e83`, corrected `1f52e31b34` |

No debt is recorded.

## What changed after phase 3

- Phase 3's brief said the Node work-state read asks with `project: false`, so the queue got its own checkpoint file
  `.fgos/cache/supervision-queue-history.json`. That was wrong: the Node read defaults `project = true`
  (`src/event-store/native.mjs:99`), and the two live files were byte-identical. Phase 4 points the queue at
  `.fgos/cache/event-history.json`, as phase 3 step 1 prescribes for identical queries (`29d0bd863c`).
- The first full gate on the integrated tree was red: `apps/fgos/tests/supervision_verbs.rs:548` found the checkpoint
  file untracked, because that test scene's `.git/info/exclude` did not list `.fgos/cache/`. The supervisor widened
  phase 4 by that file (`3cc1dbdec8`); the fixture fix is `141a7a03b2`. The second gate was green (`c-128141`).

## Release state

fg-server2 runs release `sha256:f51ad501409e` (main `a35c5c3e83`), which still writes the separate checkpoint file.
The shared-file correction (`1f52e31b34`) is on main and not yet released; it changes no behaviour, only saves one
duplicate 5 MB write per new commit. After the next release, `.fgos/cache/supervision-queue-history.json` on
fg-server2 is an unused cache file.

## Cleanup handed to the supervisor

- `/home/vantt/projects/forgent-worktrees/release-check-chk-c-128141-1795891855371`: the release check could not remove
  its own check checkout ("fgos worktree remove: the host ended with exit 1").
- The phase worktrees p03 and p04 were removed by the land door; no unmerged branch or dirty worktree remains.

## Notes for the platform

- `fgos supervisor widen` answers `allow` for a lead but has no head-socket route
  (`apps/fgos/src/routing.rs`), so from a confined lead it fails `lock-acquire-unavailable` on the read-only merge
  slot. The supervisor ran it instead.
- A branch land refuses `main-checkout-dirty-overlap` when an untracked file in the plan directory sits in the main
  checkout, even when the branch does not touch it; land plan-directory files by paths first.
