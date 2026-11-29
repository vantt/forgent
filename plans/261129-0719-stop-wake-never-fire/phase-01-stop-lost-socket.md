# Phase 1: Stop ends a head whose request socket is gone or whose stop wait timed out

Decision: D3 of `plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md`. Acceptance criterion 1.

## Inputs

- `src/session-host/head-stop.mjs`: `stopHeadSession`, `defaultSupervisorAlive`, `defaultEndAttempt`; today a live
  supervisor always takes the request-and-wait branch, and a wait that times out throws `stop-not-ended`.
- `packages/run-supervisor/rust/src/controller/scope.rs`: `end_dead_attempt_with` and `EndDeadPorts`. Today it refuses
  `supervisor-alive` unless the supervisor is proven dead by pid and start identity.
- `apps/fgos/src/wiring/execution_routes.rs`: the `end-dead-attempt` op route (`{ runDir }`).
- `packages/run-supervisor/rust/src/supervise/terminal.rs` (`run`: the head request socket is bound beside the
  attempt socket at `envelope.session.requestSocketPath`) and `packages/run-supervisor/rust/src/head_request.rs`.
- `packages/process/rust/src/facts.rs` `bound_unix_socket_paths` (the kernel's bound-socket table, the same one the
  orphan sweep in `controller/runtime_dir.rs` reads).
- `docs/platform/run-supervisor/spec.md` section 8 (adopt never ends a live domain) and plan
  `plans/261127-0018-dead-supervisor-head-stop/` (why the op is bounded the way it is).

## Footprint

`src/session-host/head-stop.mjs`, `test/session-host/head-stop.test.mjs`,
`packages/run-supervisor/rust/src/controller/scope.rs`, `apps/fgos/src/wiring/execution_routes.rs`.

## Steps

1. The op keeps one name and one door: `end-dead-attempt` gains an optional `cause` in its request, one of
   `supervisor-dead` (the default, today's behaviour), `request-socket-unbound` and `stop-wait-expired`. The op never
   trusts the caller's cause; it re-proves it from OS and file state before it signals anything:
   - `supervisor-dead`: as today.
   - `request-socket-unbound`: the attempt's envelope in the run dir names `session.requestSocketPath`, that path is
     not in `bound_unix_socket_paths()` (never probed by connecting: a connect would take the gate), the table was
     readable, and the attempt is older than its start window (so a socket in the instant of binding is not judged
     unbound). An unreadable table refuses `socket-table-unavailable`.
   - `stop-wait-expired`: `cancel-requested.json` exists in the run dir and is older than the stop door's wait.
   Every later guard is unchanged: the domain must be this attempt's own systemd scope, the gate is signalled by pid
   and start identity only, and adopt follows. Stopping the scope ends the live supervisor with it, because the
   supervisor runs inside that scope. Add the cause to the refusal and answer lines. New `EndDeadPorts` methods carry
   the two new facts (bound table, file ages) so the decision order stays provable without systemd.
2. `stopHeadSession`: with a live supervisor, read the request socket's state from the same table (through the op's
   answer or a read port of the process door; never by connecting). Bound -> request and wait as today. Unbound ->
   `end-dead-attempt` with `cause: request-socket-unbound`. A wait that times out -> `end-dead-attempt` with
   `cause: stop-wait-expired` instead of throwing `stop-not-ended`. The refusal and stamp handling of today's dead
   branch applies unchanged to both, so `requested` and the placement restore keep their meaning.
3. `stop-not-ended` stays only for what the op refuses (scope mismatch, no binding, gate still alive after SIGKILL);
   its message names the op's refusal code.

## Verify

`node --test test/session-host/head-stop.test.mjs` and `cargo test -p fgos-run-supervisor scope`. Pass:

- a live supervisor whose request socket is unbound ends through `end-dead-attempt` with `request-socket-unbound` and
  the stop answers `{ stopped: true }`;
- a live supervisor with a bound socket whose wait times out ends through `stop-wait-expired`, `{ stopped: true }`;
- the op refuses `request-socket-unbound` when the socket is in the table, when the attempt is inside its start window,
  and when the table is unreadable; it refuses `stop-wait-expired` without a stop request older than the wait;
- today's dead-supervisor cases keep passing unchanged.

## Rollback

Revert the phase commit; stop then answers `stop-not-ended` for these heads again, as before.
