---
id: p-fuys25q5fm
title: "Confined heads write mail only through the request socket, and the cage drops its writable mailbox binds (agent-confinement, priority P1; source: plan 261129-0800-confined-heads-locks phase 6 named debt, 2026-11-29)"
status: proposed
priority: P1
area: agent-confinement
created: 2026-11-29
---

# Why

Plan 261129-0800-confined-heads-locks closed acceptance criterion 4 (`[debt-ok]`) as named debt: its phase 6 gate needs plan 261124-1853-confinement-to-rust at `done`, and that plan is `draft`. Confined heads still write mail (mailbox send, inbox drain by the hook, record lock) through writable cage binds; a lead's `mailbox send` was refused `caller-unknown` on 2026-11-29.

# Done when

- Every mail write of a confined head goes through the request socket, using the forwarded `mailbox` rows of `session-host/head-permissions.v1`; the hook drains through the socket when `FGOS_HEAD_REQUEST_SOCKET` is set.
- The cage no longer binds `mailbox.lock` and `runtime/mailbox` writable.
- `docs/platform/agent-confinement/spec.md` updated; owning proofs: the writable-bind listing shows neither path, and a mailbox route test sends and drains through the socket.

# Notes

Gate: start only after plan 261124-1853-confinement-to-rust is `done` (it owns `src/runner/dispatch/confinement/**`, rule R6). Evidence: `plans/261129-0800-confined-heads-locks/reports/mailbox-socket-debt.md`.
