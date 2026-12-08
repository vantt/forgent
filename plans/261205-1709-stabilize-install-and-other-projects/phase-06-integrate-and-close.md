# Phase 6: Integrate, gate, close the rows

Parked: phases 1-5 are on main (`cb2f0672fb`). The full gate on that tip has gone red three times from machine load and disk only, never from this plan: `c-1960-1796725314399` (cargo ENOSPC), `c-1241-1796727982457` (cargo green; npm timed out, `worktree-admin-multiprocess` 240 s timeout, load 25+), `c-3860-1796730928897` (load up to 157, disk down to 1.2 GB; npm timed out with five timing tests and cargo with `the_hard_ceiling_is_enforced_with_no_supervisor_left`, none in this footprint). Rows stay `proposed` until a gate is green; lifts: plan 261208-1033-full-gate-green-under-load done, or the supervisor naming a quiet window on fg-server2

Capability: `code:test`. Depends on phases 1-5.

## Files

`reports/**`, `changelog.d/**`, the row files named in the plan's frontmatter under `plans/backlog/`.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
   Red: fix through the owning phase, never by weakening a test.
2. One `changelog.d/` fragment (init refuses a broad root, `doctor --fix --dry-run` and backups, the two doctor rows).
3. Rows: phase rows `done` with their commit; p-lndtbwbjjl open with (a) and (e) left; p-4vd4wcbl5d open with the note
   that Linux and macOS are done (`f8eade7843`, `c84f654b71`) and Windows waits on the cross-platform discussion.
4. Closing report: per row status and evidence; for the owner: the pin's `releaseVersion` for clones, p-gd4clo7tkn's
   sessions on fg-server and design-lap, moving the Node doctor rows to Rust (problem, evidence, benefit), and the
   supervisor's one `fgos doctor --fix --only <orphan-timer row>` on fg-server.

## Verify

The release check is green; every row in `source` shows its new status on main.

## Rollback

Revert the integration merge; row edits revert with their commit.
