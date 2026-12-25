# Phase 3: status shows delay and loss per route

Capability: `code:implement`.

## Inputs
- `signals`, `rank`, `status_text` in `packages/mailbox/rust/store/src/verbs.rs`; `Header` in `packages/mailbox/rust/core/src/envelope.rs`
- the `crossMachine` status part of `apps/fgos/src/wiring/mailbox_remote.rs` (`sentAt`, settlement events)

## Files
`packages/mailbox/rust/store/src/verbs.rs`, `packages/mailbox/rust/store/tests/verbs.rs`, `apps/fgos/src/wiring/mailbox_remote.rs`, `apps/fgos/src/wiring/mailbox_verbs.rs` (`status_of`), `apps/fgos/tests/mailbox_routes.rs`

## Steps
1. Extend the existing status test with one mail per route, one expired mail, one mail for an older generation and one role mail for an older generation.
2. Add `byRoute`: `inbound` (`origin` set), else `woken` (`effective_wake`), `wakeDropped` (`wake` only), `notWoken`. Each has the shape of
   `offerLatencyMs` plus `waiting` and `expired`, through one shared helper. A mail is in exactly one route.
3. Add `unreachable` (waiting, no binding at its generation, no role) and `awaitingRoleHolder` (the same, with a role).
4. In `crossMachine`, add the delay from the signed send time to the settlement event; say in the text that it includes clock skew.
5. One text line each. Change no existing field.

## Verify
`cargo test -p fgos-mailbox`, `cargo test -p fgos --test all mailbox_routes` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`.
Pass: green, and status still writes nothing.

## Rollback
Revert the phase's commit.
