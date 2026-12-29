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

The owner chose on 2026-12-29 (in the lead's session, after `q-mxbzs3unua`): ids of ended work are forgotten after the window; ids of
ended holds and waits are kept. Reason: work has a second source, the claim in the work-item record, which every view is filtered by; a
hold exists only in this ledger, so a forgotten one could come back and stop work. The owner also asked for proof that closing work always
ends its claim: section "Closing work ends its claim".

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

## The rule: an entry goes by its age, open or ended
Two rules were refuted: a horizon that removed ended entries only (unit-run-1798482612808-756012a0) and `counted` rows by event number
(unit-run-1798482976881-3f2dc857). In both the end of an entry was forgotten while an older open record of it could still return.
- Horizon = newest event time in the state (`Event.at`, carried in `head`) less the window. It only grows, and the fold reads no clock.
- An entry whose newest record is older than the horizon goes, open or ended. An open record older than a forgotten end is older than the
  horizon too, so it cannot return. An ended entry an open wait names stays.
- Taking in an event or a snapshot: take the greater horizon, drop what is too old on both sides, then join, then drop again. A late old
  end therefore never closes a newer record of the same id.
- Waits and holds never go by age, open or ended: `Span::Ended` keeps the id. A hold written while away always counts.
- Work that runs or is paused longer than the window: the machine that holds the claim reports it again, same status, once its newest
  record is older than half the window. `settle` already runs on every keeper run and is the place.

What this rule does not promise: that every clone holds the same bytes at every moment. With clocks apart, or a machine away longer than
the window, an entry can stand in one clone with fewer records, or stand open after its end. It must change no decision: `view` counts a
running record only under the present claim, `settle` on its own machine ends it, and it goes by age at the latest one window later.

## Closing work ends its claim
Read on the plan branch and on origin, 2026-12-29; the same for every domain, since only plans and discussions carry claims.
- The way it goes today: `set plan:<dir> --status done|withdrawn` deletes the claim ref on origin, then writes the status and the release
  together (`set_artifact`, `ends_claim`); the ledger's entry ends right after (`after_claim`); the next checkpoint closes the rows. A
  refusal at origin writes no status, and a retry after a cut goes on.
- Origin holds 44 claims; 34 are of plans done or withdrawn, all closed up to 2026-12-21, when closing began to end the claim. None since.
- Gap 1: a plan closed from another machine than the claim's keeps its claim (`ends_claim` asks for the same host).
- Gap 2: a status a checkpoint takes in from an edited file is written through `NoClaims`, so the claim stays.
- Nothing picks these up: `release_ended_claims` knows shaper, planner and discovery claims, not one of a closed plan.
- `settle` opens an entry for every recorded claim without asking whether its plan is closed: the first run would open one for each of the 34.

## Steps
1. After main is merged in: declare the ledger `durable: "git-window"`, `keep: 7`, no `period`.
2. Give the allocation fold a merge rule of its own: rows of one key join through `State`, with the horizon as above. The queue's and
   keeper's rule stays as it is.
3. Forgetting as in "The rule". `Gone` and `compact` go away if nothing else needs them. The fold cannot list rows, so it needs an index
   row to sweep. The highest seat epoch and step are never forgotten. `append` in `apps/fgos/src/wiring/allocator/ledger.rs` applies events
   straight to `State`, so the rule lives in `State` and the row fold calls it.
4. `settle` reports long work again, as above, and keeps `paused` paused.
5. An entry id is never used twice, also after it was forgotten: the id in `allocator/entries.rs` (`machine/claim/epoch`) relies on
   `knows`, so it carries the step as well whenever the claim may be older than the window.
6. A clone that starts from a snapshot has the state but not the events: every reader of this ledger reads the state. The check found one
   reader of events, `append` above; confirm replay and shadow read none.
7. `allocation-ledger.v1.json` says what is kept and what goes. `docs/platform/supervision/spec.md` section 1.5 and its store list,
   `docs/platform/store/spec.md` (the implementation line, the table of declared ledgers, section 13) and the changelog say the same.
   Known limit to write down: a machine whose clock runs far ahead makes entries go early; held work is then reported again.
8. Closing: one rule in `portfolio.rs` beside `shaper_claim_ended`: a claim of a plan or discussion the record holds `done` or `withdrawn`
   has ended, whatever its holder. `release_ended_claims` gives back this machine's, so each keeper run repairs both gaps and the 34 old
   ones, legacy refs of epoch 0 included. The claims `settle` and `pause` read (`allocator/entries.rs` in the host, `claims`) leave out those
   of closed work, so a claim of a machine that never returns opens nothing.

## Proof
Extend `packages/supervision/rust/tests/ledger.rs` and the test module of `kept.rs`, through the rule the store is handed. Histories are cut the
way the store cuts them, by a gap-free, causally closed prefix of each writer, never at arbitrary events.
- With clocks in step and work reported again in time, merging is commutative, associative and idempotent in random histories of three
  writers with all eight event types. With clocks apart or a writer away: the views under the present claims are equal, and after one
  `settle` on each machine and one window no entry of ended work is left. Holds and waits join exactly in every case.
- Both refuting cases by name, and: a hold written while away stands; an ended hold never comes back; a pause longer than the window stays.
- An open wait keeps the ended entry it names; a restarted run under an old claim gets a new entry.
- One host test in `allocator_two_machines.rs`: two clones, one origin, a snapshot taken in, the same board on both, no allocation event on
  `refs/fgos/events/*`.
- Closing, in the owning tests (`portfolio.rs`, `allocator_two_machines.rs`, `supervision_verbs.rs`): a plan closed from the other machine, one
  closed by a checkpoint, and a legacy claim each lose the claim on origin and in the record at the holder's next keeper run, and its
  entry ends; a claim of a running, draft or parked plan stays; a second run changes nothing.

## Verify
As above: `fgos coding verify --base main --worktree <plan-branch worktree>`, `passed`.
