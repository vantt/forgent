# Phase 1: A lead's land carries its live footprint and survives its plan going done

Capability: `code:implement`. Rows: `p-6rrwwlke77`, `p-nr4c6h5oz2`, and the Node part of `p-3rqqbow2zp`
(`request result --wait` stops when the runner is judged dead).

## Facts (main at 01ab020e9b)

- The `--footprint` of a lead's land is set only in `landVerb` (`src/session-host/head-request.mjs:312-358`): line 340
  for a branch land and line 353 for a paths land. It is written into the ticket by `startTicket` (:295-310), and
  `runTicket` (:537-563) later runs `ticket.argv` exactly as written. The footprint is therefore frozen at request time.
  A widen recorded between the request and the run is missing, which is the 2026-12-05 refusal of ticket
  `c-94442-1796506415392`.
- The footprint value comes from the host: `planOfCaller` (:191-199) asks `fgos supervisor footprint <dir> --json`
  (`apps/fgos/src/wiring/supervision.rs:3968-3992`). The host answers with the trunk-tip `plan.md` plus pending widens
  (`portfolio::effective_footprint`). That answer is correct; only its timing is wrong.
- `planOfHead` (`src/session-host/head-plan.mjs:132-164`) drops every `done` or `withdrawn` plan (`ENDED`, :19,
  filtered at :147) and refuses `plan-not-found` (:159). Once the trunk tip reads `done`, the lead's land, widen, run
  with writes and rotation are all refused before any ticket is written.
- The backlog drift rule (`apps/fgos/src/wiring/portfolio.rs:1281-1303`) refuses rows that read `done` while their
  citing plan reads `running`. A branch land is judged on the merge result (`packages/supervision/rust/src/land.rs`
  `candidate_door_files`, :3046-3087), so a plan flipped to `done` on the same branch passes, and the door itself closes
  the cited rows of a plan turning done (`close_cited_items_in`, :3284). The 2026-12-05 failure came from a lead
  closing rows by hand while the plan still ran. `core/skills/fgos-lead/SKILL.md:79` says "After the last phase set
  the plan `done`" as a separate step.
- `readTickets` with `--wait` (`head-request.mjs:605-631`, loop :622-629) polls without judging the runner again.
  `judge` from `src/native/process-identity.mjs` is the liveness door to reuse.

## Files

`src/session-host/head-request.mjs`, `src/session-host/head-plan.mjs`, `test/session-host/head-request.test.mjs`,
`test/session-host/head-plan.test.mjs`, `apps/fgos/tests/portfolio_check.rs`, `core/skills/fgos-lead/SKILL.md` (and its
rendered copies `.agents/skills/fgos-lead/SKILL.md` and `plugins/fgOS/skills/fgos-lead/SKILL.md`, regenerated with the
skills render script in `package.json`, never edited by hand),
`changelog.d/261207-1726-lead-land-footprint-and-ended-plan.md`.

## Steps

1. The land ticket records the plan dir. Just before `runTicket` executes a land argv, it asks
   `fgos supervisor footprint <dir> --json` again and replaces the `--footprint` value with the answer. If that read
   fails, the ticket settles `failed` with the host's refusal code, and nothing runs on a stale list. The request-time
   read stays, so an empty footprint is still refused at once.
2. `planOfHead` takes an option `acceptOwnEnded`. With it, a plan reading `done` (never `withdrawn`) whose `lead:`
   equals the caller's role is returned with `ended: true`. Only the land verb (`landVerb`, branch and paths) passes the
   option. Widen, run with writes and session start keep today's refusal.
3. In the `--wait` loop of `readTickets`, judge `ticket.runner` on each poll. When the verdict is `dead`, write the
   ticket `failed` with reason `runner-gone` (the same value the Rust settle uses) and return it.
4. Extend `test_check_portfolio_drift_detection` in `apps/fgos/tests/portfolio_check.rs`: rows `done` with their
   citing plan `done` in the same tree give no drift error. Today's running case is kept.
5. In `core/skills/fgos-lead/SKILL.md` step 6, the last phase's land carries the plan's `status: done`. The door
   closes the cited rows, and a lead never sets a row `done` by hand. Regenerate the rendered copies.
6. Changelog fragment.

Tests: extend the owning cases rather than duplicating them. `head-request.test.mjs:626-632` ("a lead branch land is
held to the footprint the host answers") gains the widen-after-request case. `head-plan.test.mjs:45` (the ended filter)
gains the own-ended-for-land case and the other-lead, withdrawn and widen refusals. The `--wait` dead-runner case goes
beside `head-request.test.mjs:375-460`.

## Verify

`node --test test/session-host/head-request.test.mjs test/session-host/head-plan.test.mjs` and
`cargo test -p fgos --test portfolio_check` pass. The widen-after-request case and the own-ended-plan case fail on the
old code.

## Rollback

Revert the phase commit.
