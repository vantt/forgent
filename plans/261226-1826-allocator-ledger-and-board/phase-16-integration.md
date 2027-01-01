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

The owner asked on 2026-12-29 to try again to forget ended ids, as chosen on 2026-12-28 (decision 3), and for proof that closing work always
ends its claim (section "Closing work ends its claim"). Three rules for forgetting were refuted; the one
below replaces them, corrected once after unit-run-1798503699980-8ecd7000 (records were named by the store's number, which a copied disk gives twice).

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

## The rule: forgetting is an event that names what it forgets
The refuted rules (unit-run-1798482612808-756012a0, unit-run-1798482976881-3f2dc857, unit-run-1798501705680-d16dd137) let every clone work out
for itself, from times, what is old. Clones hold different events at one moment, so they answered differently. The store is not at fault:
it hands every fold the events of each writer without a gap and after everything they name in `seen`. The rule now uses that.
- The state is the set of live records: one row per event that says something of an entry, wait or hold. No record replaces or absorbs
  another; "ended wins" and "latest" are worked out when the state is read, by the join in `ledger.rs` that exists.
- Each event names itself in its payload: `line` and `n`. A line is one clone, in one boot, on one database file (a digest of clone id, boot id,
  and the file's device and inode); `n` counts 1, 2, 3 within the line, taken from the state inside `append_after`. The store's own number is
  not used: after a disk is copied two events stand at one number, and a rewritten event keeps its payload, so its `line` and `n` too.
- A new event, `supervision.ledger-forgotten`, names records by line and `n`. Folding it removes exactly those. Only the seat writes
  it, for an entry, wait or hold that has ended more than the window ago by the seat's own clock (or `supervisor.ledgerKeepHours`, if that
  is longer), naming every record of it the seat holds, one thing whole or not at all. Not while the seat lacks its opening record: a late
  one would open it again. Not for an entry whose item an open wait names on either side. A bounded number of things per run.
- For a thing still open the seat may name records older than the window whose removal leaves its join unchanged, so a long run does not grow
  without end; a direction for an entry with no other record, older than the window and of an older seat epoch, goes too.
- One row per line, `counted/<line>` = `{ upto, live, missing }`: the highest number folded, the numbers that have a row, and the
  numbers below `upto` that never came. A named number counts as folded even if it never came.
- Merging: a record stays when each side either has it live or has not counted it; so what one side forgot goes, and what it never saw stays.
- `head` (highest seat epoch and step) and `place` stay as they are and are never forgotten.

Why it holds: a record is in the state exactly when it was counted and no counted event names it. That depends on the set of events only,
not on their order. For the merge: if one side counted an event naming a record, causal delivery means that side counted the record too.
No time is read in the fold. A wrong clock at the seat can only forget ended things early or late. Nothing open is ever forgotten, so a pause
of any length stays.

Modelled, not only argued: `reports/forget-rule-model.py <from> <to>`, 200,000 random histories of three clones and a copied disk, often apart,
with events lost, late and given twice. Named by line: no violation of commutativity, associativity, idempotence, the exact set, "no open
record lost" and "nothing ended opens again". Named by the store's number the same histories fail thousands of times. The model knows no store
code and no size.

Known limit to write down: a running virtual machine copied with its memory keeps boot, file and clone id, so its two copies share a line.

What can still be seen: a record written without having seen the end, arriving after the forgetting, stands as an open record, the same on every
clone. For an entry `view` counts it only under a present claim and `settle` on its machine ends it. A hold written that way stands, by
decision 4, also under a name that was used before.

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
2. Give the allocation fold a merge rule of its own over the record rows and the `counted` rows, as above; `finish` drops the rows not in
   `live`. The queue's and keeper's rule stays as it is.
3. `State` holds the records and answers `view`, `list_of`, `listed` and `started` from their join; `Gone` and `compact` go away. `append` in
   `apps/fgos/src/wiring/allocator/ledger.rs` applies events straight to `State`, so `State` applies a forgetting itself and the row fold
   calls the same code.
4. The new event type in both contracts, and the seat's step that writes it, in `allocator/`. Measure the state's size with 100 entries a day
   over the window plus one and with one entry open for 60 days, and write it down; the snapshot limit is 32 MiB. With no working seat nothing
   is forgotten: the keeper raises an event when the state passes half the limit.
5. An entry id is never used twice, also after it was forgotten: the id in `allocator/entries.rs` (`machine/claim/epoch`) relies on
   `knows`, so it always carries the step. A hold's name given by a person is free again once the ended hold is forgotten; say so in the spec.
6. A clone that starts from a snapshot has the state but not the events: every reader of this ledger reads the state. The check found one
   reader of events, `append` above; confirm replay and shadow read none.
7. `allocation-ledger.v1.json` says what is kept and what goes. `docs/platform/supervision/spec.md` section 1.5 and its store list,
   `docs/platform/store/spec.md` (the implementation line, the table of declared ledgers, section 13) and the changelog say the same.
8. Closing: one rule in `portfolio.rs` beside `shaper_claim_ended`: a claim of a plan or discussion the record holds `done` or `withdrawn`
   has ended, whatever its holder. `release_ended_claims` gives back this machine's, so each keeper run repairs both gaps and the 34 old
   ones, legacy refs of epoch 0 included. Only a claim taken before the closing status was written: one taken after it reopens the work, and
   stays. If the record cannot tell the order, reopening sets the status first and the spec says so. The claims `settle` and `pause` read (`allocator/entries.rs` in the host, `claims`) leave out those
   of closed work, so a claim of a machine that never returns opens nothing.

## Proof
Extend `packages/supervision/rust/tests/ledger.rs` and the test module of `kept.rs`, through the rule the store is handed. Histories are cut the
way the store cuts them, by a gap-free, causally closed prefix of each writer, never at arbitrary events.
- In random histories of three writers with all event types, forgetting included, clocks apart and writers away: merging is commutative,
  associative and idempotent, folding order does not matter, and merged states equal the fold of the union. The same with a waived number
  whose original comes late, and with a copied disk: two events at one number, one line closed by the store and written again.
- The refuting cases of all three checks by name, and: a hold written while away stands; an ended hold never comes back; a pause longer
  than the window stays, also when its machine was off; one event stamped 30 days ahead changes nothing the seat decides.
- An open wait keeps the ended entry it names; a restarted run under an old claim gets a new entry.
- One host test in `allocator_two_machines.rs`: two clones, one origin, a snapshot taken in, the same board on both, no allocation event on
  `refs/fgos/events/*`.
- Closing, in the owning tests (`portfolio.rs`, `allocator_two_machines.rs`, `supervision_verbs.rs`): a plan closed from the other machine, one
  closed by a checkpoint, and a legacy claim each lose the claim on origin and in the record at the holder's next keeper run, and its
  entry ends; a claim of a running, draft or parked plan stays, and so does one taken to reopen a done plan; a second run changes nothing.

## Verify
As above: `fgos coding verify --base main --worktree <plan-branch worktree>`, `passed`.

# Round 4, 2027-01-01: a keeper run under a hold

Why: rehearsal stage 1, run 3 passed, but a keeper run under a `no-new` hold on everything took 460 and 469 s, against 21 to 31 s without.
Verdict and cause: `reports/rehearsal-270101-0943-stage-1-run-3-verdict.md`.

- `KeeperPlayers::start_hold` judges every record through `held_by_the_owner`. Its facts (the standing holds, the plans, the work items, the
  record's view, the claims origin holds) are read once per snapshot, like `budget_plans` beside it.
- `KeeperPlayers::claim` runs right before a start and keeps reading everything again, origin included: a hold placed after the records were judged
  stops the start. Admission and a start by hand stay as they are.
- Same answers as today for every scope, for an address already claimed in the record or only at origin, and for holds that cannot be read.
- Proof: extend the owning tests in `apps/fgos/tests/allocator_holds.rs`; one shows that the number of reads does not grow with the
  number of records. Then the lead measures a keeper run under a hold on a copy of real data: no step over 60 s.

# Round 5, 2027-01-01: two rows the owner added

The owner asked in the lead's chat on 2027-01-01 to settle `p-g7wnbewlde` and `p-tq2ceeukbf` in this plan. Criteria 36 and 37.

- **36.** `session start` claims on origin (`claim_head` in `apps/fgos/src/wiring/head_session/start.rs`) and then places the session. When
  the start ends in an error, it gives back the claims it took itself, on origin and in the record, and the ledger's entry ends. It keeps a
  claim that stood before, and every claim when a session of that role lives, may still be starting, or cannot be judged. One rule for
  the keeper's start and a start by hand. A lead's claim is admission's and stays: its plan is `running`.
- **37.** `portfolio::all_parked` already names such a plan. A running plan it holds for leaves the count behind `PLAN_CAP`: the keeper's planner
  slot and the allocator's `planners_and_leads`. Every other count keeps it: `supervisor.maxLeads`, admission, the fast-lane reserve. So
  a plan that goes on after its answer never lacks its lead slot.
- Both rules go into `docs/platform/supervision/spec.md` where the planner cap and the claim rules stand today.

Correction to 36, kept small (lead, 2027-01-01). Two review rounds found a new race each time in a note of claims still owed, which the
keeper settled later, so the note goes. The start gives back what it took, at once, and nothing else does. When the give-back itself fails, the
start reports both errors and the claim stays, as before this round. That cannot pile up: a give-back fails when origin or the record cannot
be reached, and then no start takes a new claim either. A rotation gives nothing back: it starts no new work, so it adds no claim per run.

# Round 6, 2027-01-01: two defects rehearsal stage 2 found

Verdict: `reports/rehearsal-270101-1600-stage-2-verdict.md`, findings 1 and 3.

- **The board says why there is no seat holder.** When origin does not answer, the board's seat line, in text and in `--json`, carries the
  word the wake door already uses, `held-origin-unreachable`. A seat nobody holds stays a different answer. The epoch it shows then is the ledger's. Today
  `survey` in `allocator/board.rs` treats a failed read as no holder, because `OriginSeat::peek` drops the error.
- **A listed item starts without an event.** The keeper runs admission when an event wakes it or a head waits. It also runs it when this
  machine's own list holds an item that has not started. One admission per run stays the limit, and an empty list costs none.
- Proof: the board with origin gone and back in `apps/fgos/tests/allocator_board.rs` or `allocator_two_machines.rs`; the gate in
  `packages/supervision/rust/tests/keeper.rs`, beside `a_run_that_woke_nobody_judges_a_waiting_head_again`; one host test where an item listed by another
  machine's seat reaches admission with an empty event queue. The contract `board.v1.json` and the supervision spec say the same.

# Round 7, 2027-01-01: two keeper steps too slow on the real machine

Verdict: `reports/rehearsal-270101-1928-stage-3-verdict.md`.

- **A status read builds no board.** Code that only needs the facts of an item reads the folded record, never the `show` verb, whose answer for a person says
  where the item is placed. `DoorRecord::item_status` and the fast lane's read of its row (`run_fast_lane`) are the two callers. The step that judges
  parked phases reads the record once per keeper run, however many phases wait. Same answers as today. `fgos backlog show` stays as it is.
- **Giving claims back is bounded per run.** `release_ended_claims` starts no further release once 30 s have passed in one run; at least one is given back, and the
  rest follow in the next runs. A claim that waits for the next run is no failure and raises nothing.
- Proof: a host test with several parked phases that wait on a listed row, showing that the keeper judges them without composing a placement; the owning test of
  `release_ended_claims` extended for the bound.
- Result: `fa64c6ecb2` and `2c1d073764`. The red team found that judging a claim or waiting for its lock could pass the 30 s and the release still started; the unit
  repaired it, and both readers pass. Full verify c-64719-1798810098557 was red on a
  disk-time bound of a store test (`p-jjtybtdbvd`; nothing under `packages/store` changed here) with one known flake (`p-6anwe7dr5x`); run
  again as c-69137-1798812193628 on the quieter machine it passed, 8,834 tests. Loops that grow with the data and were left alone, for the
  closing report: `row_discussion_statuses` (an origin read per row claim), `still_ended` (a record read per ended claim), `after_claim` (a ledger settle per
  release), `holds::covering` in the pause step (facts per halted entry).
