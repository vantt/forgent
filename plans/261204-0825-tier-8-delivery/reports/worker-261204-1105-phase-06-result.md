# Phase 06 result: freed lane opens the next planner; lead skill current

## Changed

- `core/skills/fgos-supervisor/SKILL.md`
  - Event list now names `plan-done` and `lane-freed`; step 3 says those wakes fill the freed lane.
  - New section "Standing order: the next step's planner": read the newest section of `plans/standing-orders.md`, find the
    first step no plan `source:` names (and whose row is not `done`); below the cap (tighter of `maxLeads` and the
    two-plan order of 2026-12-01 12:50) run `fgos session start planner --name <discussion dir>`; at the cap start
    nothing; a step with no settled discussion is raised (`fgos supervisor raise --kind coordination-help`) and mailed
    to `head:secretary-*`; no unplanned step answers `standing-order-exhausted` (start nothing, say so in the wake report).
  - "Settled discussion" section reconciled: the standing order's next step is the one planner started by hand.
- `core/skills/fgos-lead/SKILL.md`: `land-conflict-aborted` no longer says rebase. Land merges and never rebases
  (supervision spec PS-3, `docs/platform/supervision/spec.md:272`); the fix is `fgos run --sync <trunk> --writes <footprint> --worktree <path>`
  (RUL97 sync-only unit, `src/cli/command-registry.mjs:2201`), then land again.
- Generated copies under `.agents/`, `plugins/`, `.claude/` untouched (land door regenerates).

## Checked
- `--sync`, `lane-freed` (watcher definition `core/watcher/definitions/lane-freed.query.json`) and PS-3 exist in the repo.
- `node --test test/skills/*.test.mjs`: 23 pass, 0 fail. (`node --test test/skills/` as a bare directory fails to load on this Node; pass the glob.)

## G7 (enabling the watcher must not wake the supervisor): read only, not fixed
Path: `packages/distribution/rust/src/timer.rs`. The systemd unit uses `OnBootSec=60` and `OnUnitActiveSec=<interval>` and
is installed with `systemctl --user enable --now` (test at line ~1839); the launchd plist sets `RunAtLoad` true (~499).
So enabling the timer starts a `fgos watcher tick` immediately, which can raise events and wake the supervisor. Checked afterwards:
`fgos supervisor --help` says wake starts the supervisor only when an event is unhandled and none is live, so an
empty-queue tick on enable does not wake it. G7 is therefore not a defect and needs no backlog row.

Note: the brief's pointer to GRANTS in `src/session-host/head-grants.mjs` is stale; the rows live in
`packages/session-host/contracts/head-permissions.v1.json`.

## Open
- The newest standing order (2026-12-04 12:20) has three stages, not numbered plan steps for the lane; the skill reads "numbered steps" generically.
