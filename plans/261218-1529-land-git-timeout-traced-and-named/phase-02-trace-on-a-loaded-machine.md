# Phase 2: Trace a land's Git commands on a loaded machine

Capability: `code:debug`.

## Inputs

- `plan.md` of this plan: Facts (the candidate commands) and criterion 3.
- Backlog row `plans/backlog/p-6zzm6c3fxc-*.md` (Notes: the strace method).
- `packages/git/rust/src/land.rs` `catch_up_once` (around 1762) and `land_gate`; `packages/git/rust/src/refs.rs`
  `checkouts` (around 722); `packages/git/rust/src/driver.rs:16-29` (the deadlines: 30 s plumbing, 120 s status).
- `packages/git/rust/tests/land_push_catch_up.rs` (the catch-up fixture: `catch_up_fast_forwards_a_clean_behind_main_checkout`).

## Footprint

- `plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md` (the only repository
  file). Scratch fixtures and raw traces stay under `${TMPDIR:-/tmp}/fgos-work/land-trace/`, never in the repository.

## Steps

1. Record `uptime` and `nproc` before each trace. Trace only when the 1-minute load average is at least 15 (this
   machine sits at 20 to 30 most of the day); if it is lower, wait for it, never generate load yourself.
2. Build the fixture under `${TMPDIR:-/tmp}/fgos-work/land-trace/`: a bare `origin.git` cloned from this repository's
   `main`, a full clone `main/` of it (about 15,000 tracked files), 28 linked worktrees added with
   `git worktree add --no-checkout` (same count as this machine), one unrelated dirty tracked file and a few hundred
   untracked files in `main/`, then two commits pushed to `origin.git` from another clone so `main/` is behind.
3. Trace the catch-up at the Git crate level first, where the fixture needs no fgOS setup: run the catch-up test
   pointed at a fixture of this size, or a small probe built inside the scratch directory against the `fgos-git`
   crate, under `strace -f -tt -T -s 300 -e trace=execve,wait4 -o <scratch>/catch-up.strace`. If the dev host can
   land in the fixture (`npm run fgos:dev -- land --paths <file> --message trace` run with `INIT_CWD` set to
   `main/`), trace that too; it also covers fetch and the slot.
   `fgos backlog checkpoint` lands its rendered files through this same paths land (`land_paths_held`), so the
   paths-land trace stands for it; say so in the report and name any checkpoint-only Git read you see.
4. Trace a branch land the same way (one commit on a branch of the fixture), to cover the refusals that were labelled
   `prepare` after 160 s to 2207 s.
5. From the traces, list every Git argv with its wall time (execve to wait4), group them by what they read
   (object store, refs, tracked files, untracked tree, per worktree), and count how many repeat per linked worktree.
   Re-time the slowest argv by hand at the same load, three times.
6. Vary one dimension at a time: 0 vs 28 linked worktrees, 30 vs 3,000 untracked entries; record how the spawn count
   and the total move.
7. Write the report: method, loads, the table of argv and times, which argv grows with which dimension, which argv
   passed (or came closest to) its deadline, and the reads phase 3 should change. Name any other land step whose Git
   command is slow (for example `fetch`) as a candidate follow-up row, not as work for this plan.
8. Remove the scratch fixture (`rm -rf` only on the `land-trace` directory you created; it holds no registered
   worktree of this repository).

## Verify

The report exists, every number in it carries its load average, and each claim names the trace line or the timing
command behind it. No repository file other than the report changed (`git status` on the phase worktree).

## Rollback

Delete the report. Nothing else was written.
