# Wave 1 reviews and dispositions (lead, 2026-12-13 20:52)

All four phases that had failed earlier (1 to 4) were rerun on 2026-12-13 at about 20:06 on claude, with prompts that kept the
existing partial edits and named only one test target. All four passed and committed. Each branch was then reviewed
by an independent reviewer against its phase file. The four earlier findings on phase 1 and the blocking finding on
phase 3 are confirmed fixed.

## Phase 1 (`land-and-run-fail-early-visible/p01`, commit 2fb8179c5f)

Earlier findings 1 to 4 are fixed (reviewer read the code; the `gate_candidate`, `main_checkout_overlap` and `dirty`
filters of `cargo test -p fgos-git --test land` passed, 10 tests).

- A, the rollback in `apply_files` is never exercised (the existing case fails in the pre-check): **accepted**, fix unit
  `c-34724-1797169392709`.
- B, the rollback can delete an untracked file that was already in the candidate when the same path is declared: **deferred**,
  because no current caller declares a path the gate itself wrote.
- C, `land_gate` scans status twice inside the merge slot, and D, the two scans can read different checkouts: **accepted**
  together (one pass, one checkout), same fix unit.

## Phase 2 (`.../p02`, commit 16f8327ce4)

No blocking finding. The `ticket_progress` lib tests (5) and `a_confined_request_result` passed. Clippy was not run by
the reviewer; the land gates run it.

- 1, the Rust client prefixes `fgos: ` to the server's status line: **accepted**, moved into phase 7, which owns
  `apps/fgos/src/wiring/supervision.rs` next wave. The line must equal the Node one.
- 2, the fallback elapsed time counts from the client call, not the ticket's `startedAt`: **accepted**, moved to phase 7.
- 3, a read-merge-replace race between two writers under one ticket: **deferred**; the plan states a single writer.
- 4, `FGOS_HEAD_TICKET_PROGRESS` may reach nested worker processes: **accepted** as a check for phase 7 (confirm the variable is
  removed before workers spawn).
- 5, a `null` value deletes a key, undocumented: **rejected**; harmless, so it stays.
- 6, tests set a process-wide env variable: **rejected**; Rust's env lock makes it safe, and no other test in the crate sets env.

## Phase 3 (`.../p03`, commits 367dc676cf, 8b45d51c41)

Earlier blocking finding fixed. `node scripts/run-tests.mjs test/session-host/head-request.test.mjs`: 105 of 105 pass.

- 1, a failed run loses `unitRunId` when the host prints no JSON (the progress file is deleted on settle): **accepted**, moved
  to phase 6, which edits `src/session-host/head-request.mjs` next.
- 2, a dead runner in another head's folder still counts as "ahead": **deferred**; it affects only the display.
- 3, an exit-11 run with no outcome line settles as a bare `exit-11`: **accepted**, moved to phase 6.
- 4, the list form reads `*.progress`: **rejected**; the phase's parenthetical means progress files are never mistaken
  for tickets, and the cost is bounded by the 50-ticket cap.

Earlier dispositions (wave 1 handoff): #2 (the Node copy of the infra-reason rule) is deferred to closing; #3 (the
unconfined wait has no runner-gone check) is a watch item.

## Phase 4 (`.../p04`, commit cd219f32f8)

`cargo test -p fgos-execution-engine --test unit_run`: 73 of 73 pass. No existing test was deleted or weakened.

- 1, the end-to-end transient-retry test that step 5 names is missing (criterion 6 core): **accepted, blocking**, fix unit
  `c-34732-1797169407407`.
- 2, `assert_sync_resumable` now runs on the first commit try: **accepted** (guard it with `in_run_retry`), same unit.
- 3, `infrastructureReason` is added to every infrastructure result: **rejected**; harmless, and the phase's own test reads it.
- 4, the final message quotes the oldest hook-refused attempt: **accepted**, same unit.
- 5, the retry sleeps up to 5 s holding the run-wide lock: **deferred**; it is bounded, and only parallel rounds see it.

## Phase 5

The first land (`c-1803-1797166740218`) ran 30 minutes and then refused with `land-test-unrunnable`: `--test` takes only
JS/TS files. Friction `rnd:6e0cd5c6e789391c7a161316653acec0`. Relanded without `--test` as `c-7841-1797168655483`.
The early refusal of an unrunnable `--test` is not in this plan's criteria; it goes to a separate backlog row.
