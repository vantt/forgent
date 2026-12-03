# Phase 5: A dead runner's ticket settles when read

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-3 phase 9 (`261203-0930`) has landed; it shares `packages/run-supervisor/rust/src/head_request.rs`.

Capability: `code:implement`. Wave 2. The lead lifts it, with a land that sets the row to `ready`, once tier-3
phase 9 has landed. Rows: `p-2pbdhviq6w`, `p-o6iyixwaeo`, `p-l46j4fsbcd`.

## Inputs

- `plan.md` Outcome 5, criterion 5; both rows (Done when).
- Half done: `03b1aafaa7` added `reap_release_checkouts` (`head_request.rs:2617-2729`, settle at 2720-2724), which
  writes `failed`/`runner-gone` for release tickets only, and only from `git recover` and the release gate
  (`apps/fgos/src/wiring/git_incidents.rs:237`).
- `request result` is forwarded (`head_request.rs:1556`, `route_request` 3701) to Node `readTickets`/`viewOf`
  (`src/session-host/head-request.mjs:555-603`), which computes the view and never stores it.
- Reuse: `ticket_runner_verdict` (2397), `write_ticket` (2994).
- Orphan check children (p-o6iyixwaeo): on 2026-12-03 release ticket `c-3007258-1796280270238` read
  `failed`/`runner-gone` while its `node scripts/run-tests.mjs` (same session id as the dead runner) kept running in
  worktree `release-check-c-3007258-1796280270238` and held the machine-wide full-suite queue, so the retried release
  waited. `reap_release_checkouts` (near 2642) removes release checkouts; the process door (`fgos-process`) stops a
  process group or session.
- Flaky test: `a_ticket_verb_answers_at_once_while_its_detached_runner_outlives_the_route_child`
  (`tests/head_request.rs:841`); asserts a reply under 1 s (851-855) and `runner-done` within 10 s after
  `setsid sh -c 'sleep 2'` (858-866). Recorded fails: `plans/261120-0625-work-data-model/reports/progress-261121-1445-phase-04-landed.md:26`,
  `plans/261201-1240-land-judges-only-what-it-writes/reports/lead-261202-0343-land-judges-closing.md:44`,
  `plans/261126-1851-ace-when-keys-v2/reports/integration.md:36-38`.

## Files it may write

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`src/session-host/head-request.mjs`, and its report.

## Steps

1. In the `request result` branch, read the ticket, judge a `running` ticket of any verb with
   `ticket_runner_verdict`, and store `failed`/`runner-gone` with `endedAt` when its runner is dead; then answer.
   A live runner is never settled. Drop from `viewOf` the runner-gone computation the store now holds.
   When the settled ticket is a release ticket, stop its check children through the process door (by the session
   or group the runner led, verified by start time, never by name) and remove its release-check worktree the way
   `reap_release_checkouts` does; the reap and the read share this one settle.
2. One test: a non-release `running` ticket with a dead pid reads back and is stored `failed`/`runner-gone`; a live
   pid stays `running`. A second test kills a release ticket's runner while a check child runs and shows the settle
   leaves no live check process, no test-queue hold and no release-check worktree.
3. Prove the flaky test's cause (run it under the workspace's default parallelism and under load until it fails;
   record timings). Fix the cause, in the test's bound or in `run_verb`'s child handling, with no retry. It then
   passes 20 runs in a row.

## Verify

`cargo test -p fgos-run-supervisor --test head_request` 20 times; `cargo test -p fgos-run-supervisor -p fgos`;
`node --test test/session-host/`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
