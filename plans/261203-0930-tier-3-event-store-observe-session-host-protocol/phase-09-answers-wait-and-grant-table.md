# Phase 9: Owner answers wait; the grant table is a pure table

Parked: shares `head-start.mjs`, `head-request.mjs`, `test/session-host/` and `head-request.v1.json` with tier-2 phase 7; lifts: 261203-0800-tier-2-git-terminal-rotation-one-door

Capability: `code:implement`. Wave 2, after phase 5 (`wiring/questions.rs`). The lead lifts it, with a land that sets
the row to `ready`, once tier-2 phase 7 has landed. Rows: `p-nhbmjkc4nu`, `p-lbjm77jek7` (the `head-grants.mjs`
part only).

## Inputs

- `plan.md` Outcome 9, criterion 10; the two rows (Done when).
- `apps/fgos/src/wiring/questions.rs:1034` maps `event-store-lock-timeout` to exit 7;
  `packages/run-supervisor/contracts/head-request.v1.json:250-251` `busyTickets.verbs: ["session write"]` ("questions
  answer is not retried"); `packages/run-supervisor/rust/src/head_request.rs` (the ticket path); test
  `apps/fgos/tests/questions_head.rs`.
- `src/session-host/head-grants.mjs` (64 lines): `import { nativeDoor }` at 10 and calls at 24 and 57 are the only
  native work; held at kernel (`components.yaml` near 533). Callers `head-start.mjs:17`, `head-request.mjs:18`
  (as changed by tier-2 phase 7). Tests `test/session-host/head-grants.test.mjs`, `head-start.test.mjs:16`,
  `head-permission-mode.test.mjs:17`.

## Files it may write

`apps/fgos/src/wiring/questions.rs`, `apps/fgos/tests/questions_head.rs`,
`packages/run-supervisor/contracts/head-request.v1.json`, `packages/run-supervisor/rust/src/head_request.rs`,
`src/session-host/head-grants.mjs`, `src/session-host/head-start.mjs`, `src/session-host/head-request.mjs`,
`test/session-host/head-grants.test.mjs`, `test/session-host/head-start.test.mjs`,
`test/session-host/head-permission-mode.test.mjs`, and its report.

## Steps

1. Add `questions answer` to `busyTickets.verbs` and make a held event-store lock during the answer wait on a ticket
   the way `session write` does; one owning test holds the lock and shows the answer recorded once it is free.
2. Make `grantOf` and `headPersonas` take a table port (`{ grantOf, personas }`); the callers pass
   `nativeDoor().sessionHost`. `head-grants.mjs` imports no native door. No new Node file.
3. Move the tests onto the port with an in-test table; they assert what they assert today.

## Verify

`cargo test -p fgos -p fgos-run-supervisor`; `node --test test/session-host/`. Pass condition: criterion 10.

## Rollback

Revert the phase's merge commit.
