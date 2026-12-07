# Phase 2: Dead-runner and lost-write tickets settle, dead-socket heads are replaced

Capability: `code:implement`. Row: `p-3rqqbow2zp`. Phase 1 covers the Node `--wait` part.

## Facts (main at 01ab020e9b)

- The liveness judge and the settle step already exist: `fgos_process::facts::judge_here`, `ticket_runner_verdict`
  (`packages/run-supervisor/rust/src/head_request.rs:2643`), `settle_dead_runner` (:2929) and `settle_dead_tickets`
  (:3143). They run only inside a `request result` that reaches a live socket (:1735-1737). The runner of a release or
  check ticket is the head's own supervisor, which also serves the socket (:3844, :4244). When that process dies, the
  owning head loses the only path that would settle the ticket.
- A failed final write is logged and dropped: `release_run` at :3962-3964 (the release lock is already released at
  :3926), `release_check` at :4337-4339, `wait_busy` at :4108-4113, and the spawn-failure path at :4121. After a lost
  write the ticket says `running` while its runner, the supervisor, is alive, so no reader settles it. Ticket
  `c-3966-1796621538824` (ENOSPC, 2026-12-07 13:06) was polled for 1.5 hours.
- Dead sockets are already detected: `request_socket_unbound` (`packages/run-supervisor/rust/src/controller/scope.rs:402-450`)
  feeds the watcher's `dead_head_sockets` (`apps/fgos/src/wiring/supervision.rs:2241`, :2290-2310). The watcher only
  queues a `head-socket-dead` row whose next command is `fgos session rotate`
  (`packages/supervision/rust/src/watcher.rs:452-466`), often addressed to the same dead head. `end-dead-attempt` with
  `EndCause::RequestSocketUnbound` (`scope.rs:472`, :493, :603, routed at `apps/fgos/src/wiring/execution_routes.rs:248`,
  :729) ends such an attempt, but nothing calls it automatically. Evidence:
  `plans/reports/supervisor-261206-0722-wake-socket-lost.md`.

## Files

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`apps/fgos/src/wiring/supervision.rs`, `packages/supervision/rust/src/watcher.rs`,
`packages/supervision/rust/tests/watcher.rs`, `changelog.d/261207-1726-dead-runner-tickets-settle.md`.

## Steps

1. Final writes: retry the final `write_ticket` with a short bounded backoff. Then keep the final ticket in the
   supervisor's memory (a map in `Config`, keyed by ticket id) whether or not the write succeeded. `settle_dead_tickets`
   treats a ticket whose runner is this supervisor, and whose id has no live ticket thread, as settled. It writes the
   remembered final ticket, or `failed` with reason `write-lost` when none is remembered. Every swallowed final-write
   site above goes through one helper.
2. Settle without the owning socket: make `settle_dead_tickets` callable for a given head-ticket directory outside a
   request. The watcher tick, next to `dead_head_sockets`, calls it for each head whose runner the judge proves dead.
3. Dead-socket heads: when the watcher finds a head whose request socket is unbound, it calls the existing
   end-dead-attempt path with cause `request-socket-unbound`. That path re-proves the unbound socket, so a bound socket
   is left alone. The watcher then queues the rotation for the supervisor, not for the dead head. The current
   `head-socket-dead` row stays as the record of what was done.
4. Changelog fragment.

Tests, one per behaviour, in the owning files. `head_request.rs` gets a lost final write that settles `write-lost` and
a dead-runner ticket settled with no socket. Its existing settle cases are at :5934, :6100 and :6136. `watcher.rs` gets
an unbound socket whose attempt is ended and rotation queued, plus a bound socket that is left alone.

## Verify

`cargo test -p fgos-run-supervisor --test head_request`, `cargo test -p fgos-supervision --test watcher` and
`cargo test -p fgos supervision` pass. The new cases fail on the old code.

## Rollback

Revert the phase commit. The watcher change acts on live heads only after a release carries it.
