# Phase 3: Reaper and dead tickets settled

Capability: `code:implement`. Wave 3, after phase 2 (same file `head_request.rs`). Decisions: G4 and G8 of
`ds-sk6z2kthec`. Rows: `p-4bz6upn27k` ("a later run or `fgos git recover` removes any left from a crashed run"),
`p-444wtbb46w` (the ticket names the real cause).

## Carried from the phase 2 review

- A check that panics now has its checkout removed by the drop guard in `release.rs`, but the detached runner thread
  in `head_request.rs` does not catch the panic, so its ticket stays `running`. This phase's runner-gone settling
  (criterion 5) must cover that ticket.
- If removing the checkout fails while a panic unwinds, the guard drops the error silently. The reaper of this phase
  is the backstop for that leftover `release-check-*` checkout.

## Inputs

- `plan.md` Outcomes 3-4 and criterion 5.
- `packages/run-supervisor/rust/src/head_request.rs`: tickets under `.fgos/runtime/head-tickets/<role>/<id>.json`,
  the ticket's `runner` record (written at about 2463 and 2791, from
  `fgos_process::facts::self_identity().to_record()`), and `remove_check_checkout` (2186-2199, the
  `fgos worktree remove <path> --delivered-to <tip> --discard-ignored --json` door).
- The dead-runner judge: `packages/process/rust/src/facts.rs` `judge` (215) and `judge_here` (251). The Node read-time
  view it replaces on disk: `src/session-host/head-request.mjs` `viewOf` (552-555), read only.
- `apps/fgos/src/wiring/git_incidents.rs` `answer`, the `GitOperation::Recover` arm (254-278): the reaper is called
  after `recover_git_operations` and its result is added to the answer.
- Destructive-cleanup rule (AGENTS.md): never a hand-rolled `rm`; only the worktree door.

## Files it may write

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`apps/fgos/src/wiring/git_incidents.rs`, `apps/fgos/tests/git_recover_confirm_dead.rs`.

## Steps

1. Write one reaper function in `head_request.rs`. It lists `<project>-worktrees/release-check-*` and, for each, finds
   its ticket by id. It removes the checkout through `remove_check_checkout` when the ticket is settled (and, for a
   kept checkout, older than 24 hours) or when the ticket's runner is judged dead. A checkout with no readable ticket
   is named in the result and left alone. A checkout whose runner is alive is never touched.
2. For a `running` release ticket whose runner is judged dead, write it as `failed` with code `runner-gone` and an
   `endedAt`, through the same ticket write the gate uses.
3. Call the reaper at the start of `release_run` and `release_check`, after the gate seat is taken (phase 1), before
   the new checkout is made.
4. Call the same reaper from `fgos git recover` and report what it removed and settled.
5. Tests: given a leftover checkout of a settled ticket, one of a dead runner's `running` ticket, and one of a live
   runner, a gate start removes the first two and settles the dead ticket, and leaves the live one. The recover
   wiring test shows the same through `fgos git recover`. The tip is taken from the ticket result, or from the
   checkout `HEAD` when the result has none.

## Verify

`cargo test -p fgos-run-supervisor --test head_request` and `cargo test -p fgos --test git_recover_confirm_dead` pass.
Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit; leftovers stay until removed by hand through the worktree door, and dead tickets read
`runner-gone` only at read time again.
