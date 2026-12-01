# Phase 6: Mailbox behind the socket

Serves D2 and acceptance criterion 4 (`[debt-ok]`, D4). Capability: `code:implement`.

## Gate (first step, always)

Read `plans/261124-1853-confinement-to-rust/plan.md` frontmatter. If its `status` is not `done`, touch nothing:
write `reports/mailbox-socket-debt.md` naming the remainder (remove the writable `mailbox.lock` and
`runtime/mailbox` binds once mail goes through the socket) and why (R6: that plan owns
`src/runner/dispatch/confinement/**`), ask the secretary to open the backlog row, and mark this phase `done` with
debt. Never become a second owner of that code.

## Inputs (when the gate passes)

- `src/runner/dispatch/confinement/workspace-paths.mjs`, `resources.mjs`, `drivers/bwrap.mjs` (the mailbox binds),
  or their Rust successors if plan 261124-1853 moved them.
- `packages/mailbox/rust/store/src/hook/` (`resolve.rs` reads `FGOS_HEAD_REQUEST_SOCKET`).
- The `mailbox send` rows in `packages/session-host/contracts/head-permissions.v1.json`.
- `docs/platform/agent-confinement/spec.md`.

## Files it may write

src/runner/dispatch/confinement/**, packages/mailbox/rust/store/src/hook/**,
packages/session-host/contracts/head-permissions.v1.json (only to move an existing mail row's policy, never to add a
verb), docs/platform/agent-confinement/spec.md, plans/261129-0800-confined-heads-locks/reports/.

## Steps

1. List every mail write a head does from inside the cage (send, inbox drain by the hook, record lock).
2. Route each through the request socket (the existing forwarded `mailbox` rows); the hook drains through the
   socket when `FGOS_HEAD_REQUEST_SOCKET` is set.
3. Remove the writable `mailbox.lock` and `runtime/mailbox` binds; update the confinement spec.
4. Owning proof: the confinement test that lists a head's writable binds shows neither path; a mailbox route test
   sends and drains through the socket.

## Verify

```bash
rg -n "mailbox.lock|runtime/mailbox" src/runner/dispatch/confinement
npm test
```

Pass: no writable mailbox bind; green. Or, when the gate did not pass: the debt report exists.

## Rollback

Revert the phase's commit; the binds come back with it.
