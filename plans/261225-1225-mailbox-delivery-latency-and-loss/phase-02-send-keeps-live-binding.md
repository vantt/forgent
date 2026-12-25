# Phase 2: a send never evicts a live session

Capability: `code:implement`.

## Inputs
- `register_confined_heads` in `apps/fgos/src/wiring/mailbox_verbs.rs`; `register_confined_head`, `confined_head_of` in `apps/fgos/src/wiring/mailbox_identity.rs`
- `MailboxState::register` in `packages/mailbox/rust/core/src/registry.rs` (read only: one binding per process is settled)
- `a_confined_head_the_hook_could_not_register_...` in `apps/fgos/tests/mailbox_routes.rs`

## Files
`apps/fgos/src/wiring/mailbox_verbs.rs`, `apps/fgos/src/wiring/mailbox_identity.rs`, `apps/fgos/tests/mailbox_routes.rs`

## Steps
1. Write the failing test beside the confined-role test: session B is bound by its hook; Identity holds session A, same process, with a role;
   a mail is waiting for B. Send to A's role. Today B's binding is gone and B's mail is stranded.
2. For the recipient only, inside the same record hold that registers: when the record has no binding for the key but has one for the
   same process under another key, register nothing.
3. Leave the caller's own registration as it is.
4. Check the answer: refused `unknown-name`, exit 1, nothing recorded, B's generation unchanged, B's hook still gets its mail.

## Verify
`cargo test -p fgos --test all mailbox_routes` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`. Pass: green, the new test was
seen red before step 2, and the existing confined-head test is unedited.

## Rollback
Revert the phase's commit.
