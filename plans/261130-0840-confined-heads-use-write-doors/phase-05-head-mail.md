# Phase 5 — Every head reachable by mail

Criterion 4 (p-xsanjnbe4x, p-fuys25q5fm minus the binds). Decisions D3, D4. Capability: `code:implement`.

## Inputs

- Discussion F4, F6, D3, D4
- `apps/fgos/src/wiring/mailbox_identity.rs:143-215` (`ensure_registered_via`, `bind_through`, `mailbox_of` reads the
  mailbox record, which a lead cannot write)
- `packages/execution/engine/src/transport_round/session_attempt.rs:99` (`requirement_of`: only `mailbox: true`
  grants a writable record; read only, not changed)
- `apps/fgos/src/wiring/mailbox_hook.rs`, `packages/mailbox/rust/store/src/hook/**` (drain, `resolve.rs`)
- `packages/run-supervisor/rust/src/head_request.rs` (`session bind session` native verb)
- `src/session-host/head-start.mjs`
- Evidence of the lead of plan 261128-2236 in p-xsanjnbe4x

## Footprint

`apps/fgos/src/wiring/mailbox_identity.rs`, `apps/fgos/src/wiring/mailbox_hook.rs`,
`packages/mailbox/rust/store/src/hook/**`, `apps/fgos/tests/mailbox_routes.rs`, `src/session-host/head-start.mjs`,
`test/session-host/head-start.test.mjs`, `packages/run-supervisor/rust/src/head_request.rs`,
`packages/run-supervisor/rust/tests/head_request.rs`.

## Steps

1. Reproduce F6 first: start a lead head in a test (or a scratch project) and show Identity carries cli `worker` and
   no mailbox name. Write the cause found to `reports/f6-reproduction.md` in this plan dir before changing code.
2. Make the bind carry the mailbox name without the writable record: the hook sends the name it derives for the head
   in `session bind session`, and the run supervisor's native bind registers it in Identity with the cli profile.
3. Inbox drain through the socket when `FGOS_HEAD_REQUEST_SOCKET` is set (the forwarded `mailbox inbox` row),
   instead of through the cage bind.
4. One round-trip test in `apps/fgos/tests/mailbox_routes.rs`: a lead parks a host step on the supervisor
   (`supervisor raise`), the supervisor mails the result, the lead's hook drains it and the lead reads it.

## Verify

`cargo test -p fgos --test mailbox_routes`, `cargo test -p fgos-run-supervisor --test head_request`,
`cargo test -p fgos-mailbox`, `node --test test/session-host/head-start.test.mjs` pass.

## Rollback

Revert the phase commit; heads fall back to today's bind (lead not reachable by mail, as before).
