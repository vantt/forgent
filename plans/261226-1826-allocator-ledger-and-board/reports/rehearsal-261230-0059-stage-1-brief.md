# Brief: rehearsal stage 1 of the allocator, on two scratch copies

For one ordinary agent session on machine fg-server2, opened by the owner in `/home/vantt/projects/forgent`, outside a head's cage.
You run this stage and write down what you see. You fix no code, commit nothing, land nothing, activate nothing on this machine.

Read first, whole:
`/home/vantt/projects/forgent-worktrees/261226-1826-allocator-ledger-and-board-plan/plans/261226-1826-allocator-ledger-and-board/release-rehearsal.md`,
sections "Guard for every scratch run" and "Stage 1". Follow them with the changes below. The recipe has never been run; where a
command does not work, correct the smallest thing, and write down what and why. Never drop a guard to get further.

## Changes to the recipe

1. **Commit under test:** `a4cc901b243fea1f65023a86a8248f5a8f295290` (tip of branch `allocator-ledger-and-board/plan`, host verify passed on
   2026-12-30, 8617 tests, ticket `c-100704-1798559616213`). Make a detached worktree of it with
   `fgos worktree create <path beside the other worktrees> --detach --base allocator-ledger-and-board/plan`, check `git rev-parse HEAD`, and build
   there. Never build in the existing worktrees.
2. **Own build directory:** `export CARGO_TARGET_DIR="$S/target"` for both `cargo build` and `build-rust-distribution.mjs`. The
   shared one mixes crates of other worktrees; that gave two false results on 2026-12-29.
3. **The old release is not the active one.** The active release moved to `dfc32d018e`, which the commit under test does not
   contain. Use the release of `0ae9924f8b`, which it contains. In place of the `activation.json` line:
   `cp -a "/home/vantt/.local/state/fgos/releases/sha256:5ad2690fe5c26777e1a55f7d3a7e1404a188c0fab16b8501f871cca9811a6283" "$S/prev"`, and check that
   `sourceRevision` in its `manifest.json` starts with `0ae9924f8b`. The two releases differ in the message bus only; Store,
   work items, supervision and installation are the same.
4. **If `/var/tmp/allocator-rehearsal` exists already, stop and ask.** Leave it in place at the end: the lead reads it.

## Before the first keeper run

Prove the guard: inside `box new`, `command -v agy claude codex omp pi herdr tmux` must answer only paths under `$S/shims`, `ls /home/vantt`
must show no agent credentials, `git remote -v` must name only `$S/origin.git`, and the network must be unreachable. If one fails, stop.

## One addition, in `new`, after the runs of the recipe

The owner asked whether a held kind of work still starts when a person asks for it. No real agent is needed: the shim logs the attempt.
With the higher limits still set: `fgos supervisor hold --all --level no-new --reason rehearsal`, one keeper run (expected: nothing new starts and
the board names the hold), then start one lead by hand with `fgos session start lead --name <a ready plan>` (expected: the
attempt goes through and a line appears in `started.log`), then `fgos supervisor release-hold --all`. If a session cannot be started in the box
for a reason other than the hold, write that down as not proven.

## Stop at once when

- any real agent process starts, or anything outside `$S` and your new worktree is written;
- a hook refuses a command: do not work around it, report it;
- a stop condition of the recipe holds.

## What to hand back

Write one report, `/home/vantt/projects/forgent/plans/261226-1826-allocator-ledger-and-board/reports/` plus the name that
`fgos convention name --type rehearsal --slug stage-1-result` gives. Leave it uncommitted. Put raw outputs (json, logs) in `$S/out/`. The report holds:

- pass, stop or incomplete, first line;
- every pass condition of the recipe with the number or line that proves it: `missing` and `deferred`, the allocator step's time of
  each run, the count of allocation events under `refs/fgos/events` before and after, what each second run appended;
- a table of every difference between what `old` and `new` would start, with the board's `heldBy`, and which rule explains it;
- the way back: result of going to the old release and forward again, store status before and after;
- the addition above;
- every correction made to the recipe, and what was not checked.

Then tell the owner the first line of the report. No secret or credential goes in the report or the outputs.
