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
1. Measure first: when Claude rewrites its session file on `/clear` and on a session switch. Put the result in the phase's report.
2. Failing test: session B is bound by its hook and has mail waiting; Identity holds session A of the same process with a role; the session
   file names B. Send to A's role. Today it answers `recorded` and B loses its binding.
3. Resolve the alias once. Refuse with the reason `recipient-session-not-running` only when all hold: the CLI is Claude, the session file is
   readable and matches the process start, it names another session, and the record binds this process to that same session. Do it
   before any registration, the other-machine route and the held-for-role route.
4. In every other case keep today's behaviour. The caller's own registration does not change.
5. Test both later routes: a remote session holds the same role; an ended head once held it. Neither receives the mail.
6. Test after `/clear`, before the next hook: an uncaged head (file names the new session, record the old) and a caged head with no
   readable file. Both still receive role mail.

## Verify
`cargo test -p fgos --test all mailbox_routes` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`. Pass: green, the test of
step 2 was seen red first, and the existing confined-head test is unedited.

## Rollback
Revert the phase's commit.
