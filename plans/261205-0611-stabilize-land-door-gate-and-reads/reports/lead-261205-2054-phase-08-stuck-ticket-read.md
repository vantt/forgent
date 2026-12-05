# Phase 8: a confined head reads why a land, release or gate is stuck

## Door grown

`fgos git status` (operation `git.status`, `apps/fgos/src/wiring/git_incidents.rs`). It already owns the land journal
(pending and retained operations, native locks, worktree findings) and writes nothing. It now takes one optional
positional ticket id: `fgos git status <ticket>`. No new verb, no new flag (so the `command-routes.json` flag table is
unchanged; a positional passes the unknown-flag check).

With a ticket id the answer is the usual status plus:

- `ticket.record`: the JSON at `.fgos/runtime/head-tickets/<head>/<ticket>.json` (state, runner, argv, stderrTail, result).
- `ticket.log`: the last 16 KiB of `<ticket>.log` beside it (`bytes`, `truncated`, `tail`; `absent` when none), under the
  64 KiB reply limit.
- `ticket.processes`: when the runner is judged alive, the runner and every live process below it with their kernel
  command names (process facts); `runner: not-alive | unrecorded` with no pids otherwise.
- `ticketJournal`: the pending or retained journal entries that mention the ticket id or a word of its argv.

An unclean id (`..`, `/`, leading dot) or an unknown ticket is a validation refusal. Reads only: the unit test compares
the ticket and log bytes before and after.

## Permission row

`packages/session-host/contracts/head-permissions.v1.json`: `{ "prefix": "git status", "decision": "allow", "read": true }`
for `lead` and `supervisor`. The secretary inherits the supervisor, so it carries an explicit
`{ "prefix": "git status", "decision": "deny", "read": true }` (the secretary persona is an open owner question). `read: true`
on the deny row keeps the verb a read verb, so planner, shaper and head are refused `read-not-granted`, not asked. If the
owner answers yes for the secretary, delete that one row.

## Tests

- `packages/session-host/rust/tests/permissions.rs`: `only_the_lead_and_supervisor_read_a_stuck_ticket_through_git_status`;
  the readers list gained `git status`.
- `packages/run-supervisor/rust/tests/head_request.rs`: `a_ticket_read_through_git_status_reaches_the_host_for_lead_and_supervisor_and_is_refused_to_a_head_without_the_row`
  (through the socket: lead and supervisor forward `git status t1 --json`; shaper refused `read-not-granted`, host not run).
- `apps/fgos/src/wiring/git_incidents.rs`: ticket id parsing and refusal; record, log tail, live processes and journal
  match in one read, and nothing changes.

Run (`--target-dir .fgos/runtime/tmp/cargo-target`): `cargo fmt --all --check` clean; `fgos-session-host` all pass;
`fgos-run-supervisor --test head_request` 101 pass (examples built first); `fgos --bin` `git_incidents` 4 and `routing` 40 pass.
`apps/fgos/src/routing.rs` needed no change.

Note: the socket test uses a script host, so the real-host end-to-end is the live read below.

live read: pending (lead)
