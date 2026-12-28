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

**Do not build from this round yet.** Its section "The rule" and steps 3 to 5 were refuted (unit-run-1798482976881-3f2dc857): an end absorbs
an open record, a later forgetting removes the end, and the open record then stands or not by the order of the merges; `State::started`
would show it as running. The owner decides in `q-mxbzs3unua` whether ended ids are kept. If they are: content goes after the window, the
id stays as `Slot::Gone`, which already orders open < gone < ended, and neither `counted` rows nor new entry ids are needed. Steps 1, 2, 6
and 7 and the lost-row defect in `kept.rs` stand either way.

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

- The store counts each writer's numbers without a gap and in causal order (a number is deferred until its predecessor and its `seen` are
  held; `docs/platform/store/spec.md` section 9), and a floor covers a writer only as far as that holds. So one number per writer says
  exactly what a clone has counted, waived numbers aside, which carry nothing.
- `MergeRule::merge` sees a key both sides hold; a row only one side holds is kept; `finish` then sees the merged rows. `Rows` in a fold
  has no listing.

## Files
Those above, `packages/supervision/contracts/**`, `docs/platform/store/spec.md` and
`changelog.d/261226-1826-allocator-ledger-and-board.md`: all inside the plan's footprint.

## The rule: a forgotten record is told from a new one by its event number
The first text of this round forgot ids under a time horizon and ignored older events. The plan check refuted it
(unit-run-1798482612808-756012a0): a machine that was away brings a forgotten entry back, and a hold it wrote while away is lost.
Instead the fold keeps, per writer, a row `counted/<writer>` = `{ upto, live }`: the highest number folded, and the numbers up to it that
some row still carries (each record already has `origin` and `seq` in its stamp).
- A record that is replaced, absorbed by an end, or forgotten leaves `live`. Nothing else is stored about it.
- Merging two `counted` rows: `upto` is the greater; a number stays in `live` when each side either lists it or has not counted that far.
- `finish` removes every record whose number is not in the merged `live`, and an entry, wait or hold with none left.
So what one clone forgot goes everywhere, and what a clone never saw (a hold written while away) is kept: owner decisions 3 and 4 both hold.

## Steps
1. After main is merged in: declare the ledger `durable: "git-window"`, `keep: 7`, no `period`.
2. Give the allocation fold a merge rule of its own: rows of one key join through `State`, `counted` rows and `finish` as above. The queue's
   and keeper's rule stays as it is.
3. Forget an ended entry, wait or hold once the newest event time seen (`ts` of the envelope, `Event.at`; never a clock read in the fold,
   never `step`, which has no age) is more than the window past its end. The end of a wait or hold must therefore keep its stamp and time;
   `Gone` goes away. The fold needs an index row of ended records to sweep, since it cannot list. Never forgotten: open records, an ended
   entry an open wait names, the highest seat epoch and step. `append` in `apps/fgos/src/wiring/allocator/ledger.rs` applies events straight
   to `State`, so the rule lives in `State` and the row fold calls it.
4. No event is ignored for its age. What is left over: a record about an entry, written without having seen its end, that arrives after the
   entry was forgotten. It may stand as an open entry with only that record. Prove that no view, list or `started` shows it as work: the
   claim is not current, or the seat epoch is older. If one does, stop and report it.
5. An entry id is never used twice, also after it was forgotten. The seat's ids carry epoch and step. The id in `allocator/entries.rs`
   (`machine/claim/epoch`) is reused when a run starts again under a claim still held, and relies on `knows`: when the claim is older than
   the window, or its age is unknown, the id carries the step as well.
6. A clone that starts from a snapshot has the state but not the events: every reader of this ledger reads the state. The check found one
   reader of events, `append` above; confirm replay and shadow read none.
7. `allocation-ledger.v1.json` says what is kept and how a forgotten record is told from a new one. `docs/platform/supervision/spec.md`
   section 1.5 and its store list, `docs/platform/store/spec.md` (the implementation line, the table of declared ledgers, section 13) and
   the changelog say the same. Known limit to write down: a machine whose clock runs far ahead makes ended records go early; no open record is lost.

## Proof
Extend `packages/supervision/rust/tests/ledger.rs` and the test module of `kept.rs`, through the rule the store is handed. Histories are cut the
way the store cuts them, by a gap-free, causally closed prefix of each writer, never at arbitrary events.
- Merging is commutative, associative and idempotent over states with forgetting, in random histories of three writers with all eight
  event types; without forgetting, merged parts equal the fold of all events.
- The refuting cases by name: A holds X open, B ended X, C is past the window: X is gone in both groupings; a hold written while away and
  arriving after the window stands; a clone away with X running takes a snapshot that forgot X, and X does not come back.
- An open wait keeps the ended entry it names; a restarted run under an old claim gets a new entry.
- One host test in `allocator_two_machines.rs`: two clones, one origin, a snapshot taken in, the same board on both, no allocation event on
  `refs/fgos/events/*`.

## Verify
As above: `fgos coding verify --base main --worktree <plan-branch worktree>`, `passed`.
