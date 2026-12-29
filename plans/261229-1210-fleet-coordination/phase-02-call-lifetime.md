# Phase 2: a caller bounds a call's lifetime

## Inputs
Plan 0955 on main: `packages/message-bus/rust/service/src/outbox.rs` and `decide.rs`,
`packages/message-bus/contracts/channels.v1.json`, message-bus spec section 5.

## Files
The footprint of row 2.

## Steps
1. An optional lifetime on the sender door (`Route`), never over the channel's `deadlineMs`; absent keeps today's.
2. Prove in `decide` tests: an unconfirmed call past its lifetime ends `unreachable` and is not sent again; a cancelled
   unconfirmed call is not delivered later.
3. Find, and prove in a test, what a caller gets for a pinned machine that was never linked, and how soon. D9 asks for
   an answer at once; if the bus waits until the deadline, answer `unreachable` at once here.
4. Contract and spec text.

## Verify
`cargo test -p fgos-message-bus --test decide`; `cargo test -p fgos-message-bus --test outbox`;
`fgos coding test run --base <branch point>`.

## Rollback
Revert the commit: the field is additive.
