# Phase 16: Integration

Capability: `code:implement`, then `code:test`. Criteria: all, on the merged tree.

## Inputs
- The plan branch with phases 1 to 15 (1361651c6e); `plan.md`, Acceptance criteria and Before releasing.
- `reports/phase-16-261227-2300-criteria.md` and `reports/phase-16-261227-2300-closing-draft.md` on the plan branch. Their
  results are for base `ba0b3552c1`, so they are run again here.
- In main: `raise_ended_leads`, `wake_idle_lead` and the caller of `rule_release_rotations` in
  `apps/fgos/src/wiring/supervision.rs`. On the branch: `Halt` in `packages/supervision/rust/src/portfolio.rs`, `halted` and
  `Open` in `apps/fgos/src/wiring/allocator/pause.rs`.

## Files
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/allocator/pause.rs`, `apps/fgos/src/wiring/doctor/mod.rs`,
`apps/fgos/tests/allocator_holds.rs`, `apps/fgos/tests/supervision_verbs.rs`, `apps/fgos/tests/allocator_two_machines.rs`,
`packages/supervision/**`, `docs/platform/supervision/spec.md`, `plans/261226-1826-allocator-ledger-and-board/**`; a file main also changed, only to
settle its merge.

## Steps
1. Merge main into the plan branch and regenerate. For `plan.md`, `release-rehearsal.md` and this file take main's copy: it was
   written from the branch's. Set the row count in `doctor/mod.rs` to 128: each side added one row to 126 and wrote 127, so git
   reports no conflict.
2. Keep the tending rules off a head that stopped on purpose. One function answers who that is: every role in `pause::halted` that
   waits, whatever its persona, and every lead whose item has an open wait. Not a lead whose wait is on a failed item or in a
   circle: that wait never ends by itself. In `raise_ended_leads` skip those before the event and the mail, and clear their idle
   clock, as the running-ticket branch does: the mail goes once per idle period, so an old clock would keep the lead silent after
   its wait ends. Put the same roles in `stopped` for the release rotation, beside `parked_leads`. When the ledger cannot be
   read, send no idle mail and rotate no head in that run; the allocator raises its own failure.
3. Prove step 2 in `supervision_verbs.rs`, past `watcher.idleIntervalSec`: a lead told to pause gets no mail and no rotation, nor
   does a paused planner; a lead that was mailed, then opens a wait in one short turn, is silent while it stands and is mailed again
   after it ends; a lead whose wait is on a failed item is still mailed; an unreadable ledger sends nothing.
4. Add the five host proofs the criteria file lists as missing, `supervisor fast-lane` under a hold first. Extend a test that
   exists. If one shows the code is wrong, fix the code. A hook refused these tests once, for how they set environment
   variables: if it refuses again, stop and report it, never write around it.
5. Run the criteria table again on the merged tree. A `[core]` criterion with no green proof stops the plan, except 7 (proven by
   review) and 8 (live).
6. Run stage 0 of `release-rehearsal.md`, the pre-land verify on the host.

## Verify
`fgos coding verify --base main --worktree <plan-branch worktree>`: `passed` is true, and the criteria table is complete. A narrow
`cargo test` inside the lead's cage is no proof of the pause tests: they return early when confined.

## Rollback
Drop the merge commit on the branch; main is untouched.

# Round 2, 2026-12-29: the ledger is a window ledger

Why: the owner's answers in `../261228-2010-store-window-ledger/design.md` (decisions 1, 3, 4, 5) and that plan's section
"Dependency: the allocator". The store has the class on main (16c8697cf9); its rules are `docs/platform/store/spec.md` sections 5
and 11. The class is set when a ledger is born, so this must be right before the first land.

## Facts, read on the plan branch (646d746f8c)
- `packages/supervision/contracts/event-streams.v1.json` declares `project:allocation` as `durable: git`, `keep: forever`.
- `kept.rs`: `Rule::mergeable` answers yes for every fold, but `Rule::merge` matches only the queue's and keeper's keys. Allocation rows
  (`head`, `entry/<id>`, `wait/<id>`, `hold/<id>`, `place`) reach `_ => ()`: the other clone's row is dropped without a word. Harmless
  without floors, a loss of state with them.
- `State::merge` in `ledger.rs` is a join and `State::part` / `parts` cut it by row, so the right merge exists; only the hook does not use it.
- `State::compact` has no caller outside tests, and leaves `Gone` and `Ended` ids for good.
- `allocator/entries.rs` asks `State::knows` so that an ended id is never used again. A forgotten id answers "unknown".
- The store calls `MergeRule::finish` after a merge. It gives a fold no clock.

## Steps
1. After main is merged in: declare the ledger `durable: "git-window"`, `keep: 7`, no `period`.
2. Give the allocation fold a merge rule of its own that joins rows through `State`, apart from the queue's and keeper's. Merging must be
   commutative, associative and idempotent, and equal the fold of all events.
3. Forget ended entries, waits and holds older than the window. The horizon comes from the events' own data, never from a clock read in
   the fold, and is itself kept and joined by maximum. An event below it for an unknown id is ignored. Never forgotten: open entries and
   waits, holds not released, an ended entry an open wait names, the highest seat epoch and step. If the existing `step` cannot carry an
   age, say so in the result instead of adding a clock.
4. `entries.rs` must never give a new entry an id that was ended and then forgotten.
5. A clone that starts from a snapshot has the state but not the events: every reader of this ledger reads the state. Name any that reads
   events and fix it (`event_of`, replay and shadow included).
6. `allocation-ledger.v1.json`: the description says what is kept and the horizon rule. `docs/platform/supervision/spec.md` sections 1.5
   and the store list, `docs/platform/store/spec.md` (the implementation line and the table of declared ledgers) and the changelog say
   the same.

## Proof
Extend the tests that own these behaviours: `packages/supervision/rust/tests/ledger.rs` (shuffled and repeated events; merged halves,
also after pruning) and the split test in `kept.rs`, which today covers only the keeper and queue folds: every split of a history with all
eight event types, through the store's hook. New cases: a late event under the horizon for a forgotten id changes nothing, in any order;
an open wait keeps the ended entry it names. One host test in `allocator_two_machines.rs`: two clones, one origin, a snapshot merged, the
same board on both, and no allocation event on `refs/fgos/events/*`.

## Verify
As above: `fgos coding verify --base main --worktree <plan-branch worktree>`, `passed`.
