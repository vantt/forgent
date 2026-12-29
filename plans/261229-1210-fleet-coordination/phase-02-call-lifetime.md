# Phase 2: a caller bounds a call's lifetime

## Inputs
Plan 0955 on main: `packages/message-bus/rust/service/src/outbox.rs` and `decide.rs`,
`packages/message-bus/contracts/channels.v1.json`, message-bus spec section 5.

## Files
The footprint of row 2.

## Steps
1. An optional lifetime on the sender door (`Route`), never over the channel's `deadlineMs`; absent keeps today's.
2. A late run: the receiver gives an arriving call `deadline - created` of life, so a frame resent near the sender's
   deadline gets a full lifetime again. Stamp `created` with the send instant on every call frame, first send and
   resend. Test: a late resend and a call queued behind four running ones expire with the sender, not a lifetime later.
3. A machine that is off: a `query` or `command` call to a peer that is not connected now (lost, or never connected
   since the bus started) ends `unreachable` at once. Today only a peer whose link was lost is timed out; another waits
   the whole deadline. Test it. Already true and only kept: past the deadline an unconfirmed call is not sent again.
4. Contract and spec text.

## Verify
`cargo test -p fgos-message-bus --test decide`; `cargo test -p fgos-message-bus --test outbox`;
`fgos coding test run --base <branch point>`.

## Rollback
Revert the commit: the field is additive.
