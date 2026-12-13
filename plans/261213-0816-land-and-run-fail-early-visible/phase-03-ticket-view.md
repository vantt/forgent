# Phase 3: Ticket view: 110 s wait, status line, progress, run failure message

Status: ready. Capability: code:implement. Criteria: 1 (unconfined half), 2 (reader half), 3.

## Inputs
- `plan.md` "Decisions taken in planning": the progress file shape and name, `ahead`, the one `status` string.
- `src/session-host/head-request.mjs`: constants (~:122-133), `startTicket` (~:295), `runTicket` (~:551-584),
  `viewOf` (~:605), `readTickets` (~:621-646), `refusalOf`, `lastJsonLine`.
- `bin/fgos.mjs` `case 'request'` (~:3310-3328), the unconfined caller.
- `test/session-host/head-request.test.mjs` (tests from ~:366 on cover tickets).
- `packages/execution/rust/src/outcome/mod.rs` `OUTCOME_EXIT_CODES` (11 execution-failure or not-started, 13 blocked,
  14 findings), read only.

## Footprint
- `src/session-host/head-request.mjs`, `bin/fgos.mjs`, `test/session-host/head-request.test.mjs`

## Steps
1. `runTicket`: set `env.FGOS_HEAD_TICKET_PROGRESS` to `<ticket dir>/<id>.progress` beside `FGOS_HEAD_TICKET`.
2. `runTicket`, failed run ticket: when the host exits non-zero and its last JSON line carries `outcome`, set `code` to
   `<outcome>` plus `:<reason>` when the line names one (`infrastructureReason`, `reason`, or the commit reason; read
   the run JSON the host already prints, add no host call) and `message` to the line's own message or error text,
   bounded by `FAILURE_MESSAGE_MAX_CHARS`. A refusal line keeps today's handling.
3. `viewOf`: read `<id>.progress` when the ticket is `running`; add `progress` (the object), and for `phase: slot-wait`
   `progress.ahead` = the number of other `*.progress` files under the same `head-tickets/*/` whose phase is
   `slot-wait` and whose `since` is earlier; a run ticket still running takes `unitRunId` (and `assignment`) from the
   progress file. Add `status`: one line `ticket <id> <state> <elapsed>[: <verb> <phase>[ "<gate>"][ (attempt N)][, N ahead]]`.
   An unreadable progress file is ignored.
4. `readTickets`: the cap becomes `RESULT_WAIT_MAX_S = 110` for the unconfined function, and the socket route passes
   its own cap `ROUTE_RESULT_WAIT_MAX_S = 50` (comment: under the 60 s route child bound). Accept an `onStatus` port,
   called with `view.status` every 10 s while waiting. The list form never reads `*.progress` (they have no `.json`
   extension).
5. `bin/fgos.mjs`: pass `onStatus: (line) => process.stderr.write(`fgos: ${line}\n`)` to `requestResult`.
6. Tests in `test/session-host/head-request.test.mjs` (extend the owning ticket tests; a new title says why none proves
   it today):
   - `request result waits up to 110 seconds unconfined, 50 through the route, and reports a status line each 10 seconds`
     (injected `sleep` and clock).
   - `a running ticket shows its progress, the slot queue ahead of it and the unit run id from its progress file`.
   - extend `a failed host run leaves its argv and the host refusal code and message in the ticket` with a run that
     exits 11 printing an outcome line: `code` is `execution-failure:commit-failed:hook-refused`, `message` non-empty.

## Verify
`node scripts/run-tests.mjs test/session-host/head-request.test.mjs` passes.

## Rollback
`git revert` the phase commit: the view returns to state only, the cap to 50.
