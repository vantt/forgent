# Phase 8: a confined head reads why a land, release or gate is stuck

## Door grown

`fgos git status` (operation `git.status`, `apps/fgos/src/wiring/git_incidents.rs`). It already owns the land journal
(pending and retained operations, native locks, worktree findings) and writes nothing. It now takes one optional
positional ticket id: `fgos git status <ticket>`. No new verb, no new flag (so the `command-routes.json` flag table is
unchanged; a positional passes the unknown-flag check).

With a ticket id the answer is the usual status plus `ticket`:

- `ticket.head`: the head the ticket was found under.
- `ticket.record`: the JSON at `.fgos/runtime/head-tickets/<head>/<ticket>.json` (state, runner, result, message).
- `ticket.log`: the tail of `<ticket>.log` beside it (`bytes`, `truncated`, `tail`; `absent` when none). Control
  characters other than newline and tab are stripped. The tail is cut from its old end until the whole serialised
  reply (escaped size, as the forwarder counts it) fits the forwarder's `ANSWER_MAX_BYTES` (60 000).
- `ticket.processes`: only for a `running` ticket (`runner: settled` with no pids otherwise). The runner while it is
  judged alive, plus the members of its session by the run supervisor's own rule (`runner_session_members`: same session
  id, started after the runner, identity-confirmed). `runner: alive | dead | unjudged | unrecorded`; an unjudged runner
  lists nothing. No parent-tree walk.
- `ticket.journal`: the text `none for this verb: ...`. See below.

An unclean id (`..`, `/`, leading dot) or an unknown ticket is a validation refusal. Reads only.

### Why the journal part names no entry

No head ticket records a land operation. Tickets are written only for `release run`, `release check`, `session write`
and `questions answer` (write sites in `head_request.rs`: release run, release check, busy tickets), and none carries an
operation id, worktree or branch; a forwarded land (`fgos land`) runs through `forward` and writes no ticket at all.
The journal side carries only `{operationId, kind, writer}` (pending) and `{operationId, worktree, worktreePresent,
writer, pins, updatedAtMs}` (retained). No field on either side matches, so searching words or ids would only invent
matches. The pending and retained parts of the same answer are the whole journal, unfiltered. If a land ticket is ever
wanted, the land door must record its operation id in a ticket (outside this phase's scope).

### One lookup door

`packages/run-supervisor/rust/src/head_request.rs` now exports `is_ticket_id`, `ticket_roots`, `find_ticket` and
`runner_session_members`, and `settle_dead_tickets` and `stop_runner_session` call them (no copy). `ticket_roots` is
the cwd / project root / shared project root list `request result` already searched. The host verb runs in the shared
project root, which is not the head's cwd for a lead in a linked worktree (release tickets are written under the cwd),
so `run_verb` now also sets `FGOS_HEAD_CWD` (the head's cwd, set by the supervisor, never by the caller, because the
host environment is cleared first) and the verb searches that root first. Behaviour change: an id beginning with `.`
is now refused by `request result` as well (it was only refused by this read).

## Permission row

`packages/session-host/contracts/head-permissions.v1.json`: `{ "prefix": "git status", "decision": "allow", "read": true }`
for `lead` and `supervisor` (unchanged, accepted). The secretary carries an explicit deny row with `read: true`.
`apps/fgos/src/routing.rs` and the permission rows needed no change this round.

## Tests

- `packages/session-host/rust/tests/permissions.rs`: unchanged.
- `packages/run-supervisor/rust/tests/head_request.rs`:
  - `a_ticket_read_through_git_status_reaches_the_host_for_lead_and_supervisor_and_is_refused_to_a_head_without_the_row`
    (shaper refusal kept).
  - `a_real_git_status_ticket_read_answers_record_journal_log_tail_and_processes_and_changes_nothing`: the real host
    through the socket, for lead and supervisor, a running release-check ticket under the head's linked worktree;
    asserts head, record, journal text, log tail with control bytes stripped, alive runner and pid, and the ticket
    directory byte-identical before and after. **It skips itself under the fgOS gate (`confined_by_os`), as the
    neighbouring real-host test does, so it did not execute in this run**; it needs a run outside the gate.
- `apps/fgos/src/wiring/git_incidents.rs`: id refusal; one read returns head, record, stripped log tail, live
  processes and the journal text, with the real status shape (`pendingOperations`, `retainedLand`), unfiltered, and a
  reply bounded under `ANSWER_MAX_BYTES` when the status is large; a `done` ticket lists no processes even with a live
  runner.

Run (`--target-dir .fgos/runtime/tmp/cargo-target`): `cargo fmt --all --check` clean; examples built, then
`fgos-run-supervisor --test head_request` 102 pass and `--lib` 58 pass; `fgos --bin fgos`: `git_incidents` 5 pass;
whole bin 642 pass, 8 fail in `wiring::doctor::confinement` and `wiring::session_rotation_hook` (files not touched here;
not investigated further).

live read: pending (lead)
