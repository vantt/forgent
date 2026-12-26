# Phase 4: The core: assign, limits, holds, policies

Capability: `code:implement`. Decisions: D1, D4, D10, D14, D15, D17 to D21. Criteria 4, 10, 12, 13, 23, 24, 25, 28, 29, 30, 32, 33.

## Inputs
- Phase 1's types; the discussion §6 "Lõi, cổng", "Ngưỡng theo tài nguyên", "Tạm dừng và bật lại".

## Files
`packages/supervision/rust/src/allocator/{mod,assign,limits,holds,policy}.rs`,
`packages/supervision/rust/tests/{all,allocator,allocator_limits,allocator_holds,allocator_policy}.rs`.

## Steps
1. `decide(snapshot, policies) -> decisions`: filter what is not allowed, ask the item policy for the order of what is left, ask
   the machine policy for a machine, then check the answer again. An answer that names something not offered, or a policy that
   panics or errs, falls back to the default for that run and gives one notice.
2. Filters, each with a named reason: held, claimed elsewhere, not triaged or not approved, `dependsOn` open, a limit, no
   room, pinned to a silent machine (one notice with the unpin command), pinned to a full machine (waits, no notice).
3. Pin, then hint while its machine is fresh with room for that kind, then the machine policy. A `next` item may move; a
   `running` or `paused` one never does.
4. Limits by resource. Person: entries in a `during` phase, at most `personRunning`; results waiting, at most `personWaiting`,
   which are items in front of a `during` phase and `after` phases whose question is open. Machine: today's keys and floors per
   machine, and at most `machineWaiting` in front of a machine phase. A phase starts only while its resource and the queue
   after it have room. The first item of the value order passes the queue limits, never the running ones.
5. Count the person over all projects of the snapshot; an unreadable project is named, not guessed. A free place goes to the
   waiting project with the fewest, then the longest wait: the core of one project answers "not my turn" with that reason.
6. List per machine and kind: its room plus one, so a machine that frees up has work at once.
7. Holds: scope (all, needs-person, domain, workflow, goal, item, machine), level (`no-new`, `pause`), optional end.
8. Default policies: the given value order, nearer the end first at equal value; the machine with the most room of that kind,
   then the machine id, so the same facts always give the same answer.

## Verify
`cargo test -p fgos-supervision allocator`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: property tests
over generated snapshots (a pin, hold, limit or approval is never broken, also under a hostile policy; input order never
changes the answer), and a replay of 2026-12-26 (10 approvals, 159 settled discussions) gives work to the first item only.

## Rollback
Revert. Nothing calls it yet.
