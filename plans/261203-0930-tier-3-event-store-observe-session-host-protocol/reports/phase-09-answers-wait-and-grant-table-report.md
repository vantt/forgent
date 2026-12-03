# Phase 9 report

## Done
- `questions answer` now waits on a ticket like `session write`: a held event-store lock makes the route refuse
  `event-store-lock-timeout` (nothing appended), and `wait_busy` takes a retry closure and re-runs the route until free.
  `head-request.v1.json` busyTickets lists both verbs.
- `head-grants.mjs` imports no native door: `grantOf(table, role, persona, opts)`, `headPersonas(table)`,
  `holdsHeadTable(table, persona)`. Callers (`head-start.mjs`, `head-request.mjs`) pass `ports.table ?? nativeDoor().sessionHost`.
- Tests moved onto an in-test table; head-start fakes pass `table`.
- Owning proof: `apps/fgos/tests/questions_head.rs` holds the event-append lock, sends `questions answer` through the real
  request server, sees the ticket reply, frees the lock, and reads the answer recorded once.

## Verify
- `cargo test -p fgos-run-supervisor`: all green. `cargo test -p fgos --test questions_head`: 12 passed.
- `cargo test -p fgos` lib: 8 failures in `wiring::doctor::confinement` and `session_rotation_hook`, files not touched here (sandbox environment).
- `node --test "test/session-host/*.test.mjs"`: 237 pass, 16 fail; the failures are `git-addon-not-shipped` and
  `request-socket-unavailable` in this environment (none in the grant tests).
- `cargo fmt --all --check`: clean.
