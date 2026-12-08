# Phase 6: Integrate, gate, close the rows

Parked: phases 1-5 are on main (`cb2f0672fb`, land sup/w1-merge-main); the full gate on that tip, release check `c-1960-1796725314399` (2026-12-08 17:21-17:58), went red from the environment only: cargo failed with ENOSPC (6.4 GB free at its end) and npm test timed out with one load-timing failure in `test/runner/claim-lock-window.test.mjs`, a file this plan does not touch. Rows stay `proposed` until the gate is green; lifts: supervisor (disk space on fg-server2)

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
