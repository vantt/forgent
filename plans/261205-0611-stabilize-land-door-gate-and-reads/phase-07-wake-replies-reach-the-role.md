# Phase 7: A reply to a supervisor wake reaches the supervisor role, not the ended session

Capability: `code:implement`. Row: `p-gujymqbnry`.

## Facts

A supervisor wake session asks by mail and ends; the reply is addressed to that session's short name, which no longer
resolves, so the mailbox refuses it `unknown-name` (`packages/mailbox/rust/core/src/names.rs:28`, counted in
`counters.rs:82`). Seen about 8 times on 2026-12-04 and 2026-12-05. Each supervisor wake is a new session of the one
role `head:supervisor-forgent`.

## Steps

1. Find where a reply's address comes from (the sender name the mail carries, and how the replier picks it) and where the
   name is resolved; record it with file and line.
2. Fix at that point, in the mailbox's own name rules: mail from a head session carries its role as the address to
   reply to, or a name of an ended head session resolves to its role's mailbox, so the next live supervisor session reads
   it. One rule, no second mailbox and no alias table kept by hand.
3. A test in the mailbox crate's tests (`packages/mailbox/rust/core/tests/names.rs` or `delivery.rs`): a reply sent
   after the asking session ended is delivered to the role's mailbox and read by a later session of that role; a name
   that was never a head session is still refused `unknown-name`.

## Verify

The mailbox crates' tests pass (`cargo test -p` each crate under `packages/mailbox/rust/` that changed).
