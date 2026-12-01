# Phase 6 closed as named debt: mailbox behind the socket

Date: 2026-11-29. Acceptance criterion 4 (`[debt-ok]`, decision D4).

## Gate result

`plans/261124-1853-confinement-to-rust/plan.md` has `status: draft` (checked 2026-11-29 08:10 +07). The gate of
phase 6 requires `done`, so this phase touched no code.

## Remainder (the debt)

- Route every mail write a confined head does (mailbox send, inbox drain by the hook, record lock) through the
  request socket, using the existing forwarded `mailbox` rows of `session-host/head-permissions.v1`; the hook
  drains through the socket when `FGOS_HEAD_REQUEST_SOCKET` is set.
- Remove the cage's writable `mailbox.lock` and `runtime/mailbox` binds.
- Update `docs/platform/agent-confinement/spec.md`; owning proofs: the confinement writable-bind listing shows
  neither path, and a mailbox route test sends and drains through the socket.

## Why it waits

Rule R6 of the plan: `src/runner/dispatch/confinement/**` belongs to plan 261124-1853-confinement-to-rust, which may
move the bind code to Rust. Doing the removal now would make this plan a second owner of that code.

## Follow-up

The secretary is asked to open one backlog row for this remainder, gated on plan 261124-1853 reaching `done`.
