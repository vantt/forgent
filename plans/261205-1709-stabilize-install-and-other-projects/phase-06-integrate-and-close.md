# Phase 6: Integrate, gate, close the rows

Parked: phases 1-5 and their changelog are on main. The full gate has gone red five times from machine load, disk or shared temp space only, never from this plan's files. The last two: `c-1209-1796733944702` (tip `cb2f0672fb`; disk fell to 6 GB, 11 npm tests ENOSPC, one `run_supervisor` probe test at load 43) and `c-5766-1796742514080` (tip `31817aaa65`, worktree `…-p06` on branch `stabilize-install-and-other-projects/p06-gate`; started in a quiet window, load rose to 79 during the run; npm hit the gate's overall timeout, with one 5 s hot-lock timeout in `store-hardening.test.mjs`; cargo failed only `identity` `signing.rs` `pins_list_by_machine_…` on a vanished temp script, which passes alone, 14/14). Rows stay `proposed` until a gate is green; lifts: plan 261208-1033-full-gate-green-under-load done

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
