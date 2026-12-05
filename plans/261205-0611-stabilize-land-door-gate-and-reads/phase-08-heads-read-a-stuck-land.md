# Phase 8: A confined head can read why a land, release or gate is stuck

Capability: `code:implement`. Row: `p-ytkdj7qfho`. Depends on phase 2 (both write
`packages/run-supervisor/rust/src/head_request.rs`). Owner answer to q-4u4ew5k73z (2026-12-05 09:51): A, the read row for the lead and supervisor personas. The
secretary persona is a separate owner question (the recorded answer says so); if it is answered yes, the planner adds
the secretary to this row before the phase starts, otherwise the row names only lead and supervisor.

## Facts

A confined head cannot read the land journal (`.git/fgos/git/operations`), a release-check log, or the host PIDs of a
hung test (help event 89e909eeadafcc5a, release c-1442438, gate c-64839). What exists: `fgos git status` reads the
journal, pending and retained operations, worktree findings and native locks and changes nothing, but no head persona has
a row for it; each land or release ticket is a JSON record under `.fgos/runtime/head-tickets/<head>/<ticket>.json` with
its state, runner pid, log path and stderr tail; `land --status` is refused `flag-not-forwarded` from a head
(`apps/fgos/src/routing.rs:754`).

## Steps

1. Grow an existing read door rather than add a verb (RUL104): for a named ticket, one read returns its record, the
   matching land journal entry, the last part of its log within the reply limit, and the live PIDs it started (from the
   process facts), and writes nothing. Pick the door that already owns tickets or the journal and say why.
2. Make it reachable through the request socket as a `read: true` row for the lead and supervisor personas
   (`packages/session-host/contracts/head-permissions.v1.json`), with the routing it needs.
3. Tests: the read through the socket returns all three parts for a ticket and changes nothing; a head without the row is
   refused `read-not-granted`.

## Verify

The tests of every crate changed pass; the report shows one live read of a recent ticket from a confined head.
