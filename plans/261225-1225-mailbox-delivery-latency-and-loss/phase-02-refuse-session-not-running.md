# Phase 2: refuse a recipient no longer running

Capability: `code:implement`.

## Inputs
- `register_confined_heads` and the `Send` arm of `answer` in `apps/fgos/src/wiring/mailbox_verbs.rs`
- `register_confined_head`, `confined_head_of`, `fresh_cli_session` in `apps/fgos/src/wiring/mailbox_identity.rs`
- `register` in `packages/mailbox/rust/core/src/registry.rs` (read only: one binding per process is settled)
- `a_confined_head_the_hook_could_not_register_...` in `apps/fgos/tests/mailbox_routes.rs`

## Files
`apps/fgos/src/wiring/mailbox_verbs.rs`, `apps/fgos/src/wiring/mailbox_identity.rs`, `apps/fgos/tests/mailbox_routes.rs`

## Steps
1. Failing test: session B is bound and has mail waiting; Identity holds session A of the same process with a role; the CLI's session
   file names B. Send to A's role. Today it answers `recorded` and B loses its binding.
2. Resolve the alias once. When the process is the recorded one and its session file names another session, refuse with the
   reason `recipient-session-not-running`, before any registration, the other-machine route and the held-for-role route.
3. When the session file cannot be read, or the CLI has none, keep today's behaviour. The caller's own registration does not change.
4. Test both later routes: a remote session holds the same role; an ended head once held it. Neither receives the mail.
5. Test a caged head after `/clear`: the record holds the old key, Identity and the session file name the new one, and a role send reaches it.

## Verify
`cargo test -p fgos --test all mailbox_routes` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`. Pass: green, the test of
step 1 was seen red first, and the existing confined-head test is unedited.

## Rollback
Revert the phase's commit.
