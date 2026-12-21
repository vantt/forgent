# Phase 07: Tending steps as keeper rules

Discussion D1, D6 (b), §6 placement table, §3 row 12; task §7.4. Criterion 4 (tending), 10 (drift b).

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `tend_on_tick`, `tick_needs_tending`, `tend_heads`, `raise_ended_leads`,
  `tend_tickets`, `close_dead_runner_tickets`, `tend_disk`, `run_sweep_steps`, `sweep_*`, `tend_question_defaults`,
  `run_wake` (its tending calls).
- `packages/supervision/rust/src/keeper.rs` (`sleep_orders`, `run_sleeps`, `release_orders`, `run_release_rotations`,
  `refresh_logins`), `packages/supervision/rust/src/watcher.rs` (`idle_nudge_step`, `lead_turn_ended`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on each function above.
2. Each tending step becomes one keeper rule run by `fgos keeper run`, in this order, each independent: sleep idle
   heads, release rotations, login refresh, idle-mail nudge steps 1-2 (the step-3 raise and the `lead-turn-ended`
   raise move to the detect side), close dead-runner tickets, question defaults, disk sweep (candidates,
   check-checkouts, journal, targets, worktrees: floor-gated as today; phase 09 lifts the gate for what D4 names).
3. Delete `tend_on_tick`, `tick_needs_tending` and the tending calls in `run_wake` (L10). Ticket closing now runs on
   every keeper run, so the wake/tick asymmetry of D6 (b) and row 12 is gone.
4. Tests in `packages/supervision/rust/tests/keeper.rs` and `apps/fgos/tests/supervision_verbs.rs`: one keeper run
   applies each rule; a failing rule raises one keeper event and the later rules still run; a supervisor wake no
   longer tends.

## Verify

`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs` and
`fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit.

## Landing notes (2026-12-21)

- Delivered: `tend_on_keep` now runs the rules as separate steps in the phase order (sleep, release, login, idle-mail nudge,
  lead-turn-ended, tickets, question defaults, disk); `tend_heads` and the tending calls in `run_wake` are deleted
  (`tend_on_tick` and `tick_needs_tending` were already gone with phase 06). Each rule still raises its own failure event
  and the next rule runs; the existing sweep, ticket and keeper-run tests own that.
- Not moved: the idle-nudge step-3 raise and the `lead-turn-ended` raise stay in their keeper rules, not on the detect side.
  They read the same nudge history and slept set as the actions, and the watcher ports (outside this footprint) have no pane
  or mailbox read. Moving them needs a watcher port: open as a follow-up if the owner wants detection-only purity.
- Test: `a_keeper_run_defaults_a_due_question_once...` now also asserts a supervisor wake leaves a due question open.
  The ownerMachine test moved to phase 08 by the owner's order (see its Verify).
- The presence follow-up row p-yp2g5xvejt (verb `fgos presence heartbeat`, remove the `mailbox_sync.rs` call) is not in this
  footprint; left as is.
