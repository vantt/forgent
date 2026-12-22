# Session finish closes the pane and worktree

## Inputs

- `packages/run-supervisor/rust/src/head_relay.rs`: `supervisor_done`, `RelayPorts::stop_self`.
- `apps/fgos/src/wiring/head_relay.rs`: `stop_self` (both), `discussion_of_head`, the ticket reads.
- `apps/fgos/src/wiring/head_session/stop.rs`: what `session stop` does.
- `apps/fgos/src/wiring/supervision.rs`: `SESSION_SUBCOMMANDS` and its dispatch.
- For the wiring set of a head verb, commit `b77ff83a11` (`session save`), then the drift checks.

## Files it may write

The files of phase 2 in the plan's phase table.

## The verb

`fgos session finish` takes no argument; the target is always the role in the caller's envelope. Outside a head it is
refused. Only the planner and shaper personas hold the row.

It refuses `finish-outstanding` and lists every item that applies:

- shaper: its discussion is neither `settled` nor `paused`;
- planner: no plan names its discussion or row in `source`, or that plan is still `draft`;
- a question it asked is open, or answered but not acked (open questions are
  allowed for a `paused` discussion, and for a `settled` one whose hand-off block lists them);
- one of its tickets is still running;
- its linked worktree has uncommitted changes, or commits that are not in the trunk.

A planner that ends without a plan has no `finish`: it raises `coordination-help` and the supervisor stops it.
A fact that cannot be read counts as outstanding, by name. Otherwise it answers
`{finished: true, line: "FINISHED <role>: <artifact> is <state>, nothing outstanding", stopping: true}` and the CLI prints
the line. The host acts on this answer; it never reads the screen.

## Steps

1. Add the relay rule and one port that returns the outstanding list. Unit-test the rule in
   `packages/run-supervisor/rust/tests/head_relay.rs`, including that a refusal starts no stop.
2. Give the shared `stop_self` a reason and an optional worktree. `supervisor done` keeps its reason
   `supervisor-done`; finish passes `finished`, which `session stop` stores as `retiredReason`.
3. Implement the port in `apps/fgos/src/wiring/head_relay.rs`.
4. In the detached runner, after `session stop` succeeded, run
   `fgos worktree remove <path> --delivered-to <trunk> --discard-ignored --delete-branch` when a linked worktree was
   passed (the envelope's `cwd`, when it differs from its `projectRoot`). Run both commands from `projectRoot`, never
   from the worktree being removed. A refused removal is logged and left to the keeper's `worktree-delivered` rule.
5. Wire the verb: permission rows, request contracts, `routing.rs`, `SESSION_SUBCOMMANDS`, the
   refusal vectors, the command manifest and the live grant probe (listed
   as a verb that acts on its caller).
6. Update the session-host spec (section 8.9) with its decision history.

## Verify

`cargo test -p fgos-run-supervisor -p fgos-session-host`, `cargo test -p fgos --test all head_`, then
`fgos coding test run --base <branch point>`. Pass: all green except drift of generated files, and `can-i` answers as in criterion 3.

## Rollback

Revert the phase commit.
