# Phase 3: status shows delay per route

Capability: `code:implement`.

## Inputs
- `signals`, `rank`, `status_text` in `packages/mailbox/rust/store/src/verbs.rs`; `Header` in `packages/mailbox/rust/core/src/envelope.rs` (`effective_wake`, `origin`)
- the status test in `packages/mailbox/rust/store/tests/verbs.rs`

## Files
`packages/mailbox/rust/store/src/verbs.rs`, `packages/mailbox/rust/store/tests/verbs.rs`

## Steps
1. Extend the existing status test: one woken, one not-woken and one remote mail offered, and one mail left for an older generation.
2. Add `offerLatencyByRoute` with `woken`, `notWoken` and `remote` (`origin` set), each in the shape of `offerLatencyMs`, through one shared
   helper. A mail is in exactly one route.
3. Add `stranded`: pending mails whose recipient has no binding at the mail's generation.
4. Add one text line for each. Change no existing field.

## Verify
`cargo test -p fgos-mailbox` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`. Pass: green, and status still writes nothing.

## Rollback
Revert the phase's commit.
