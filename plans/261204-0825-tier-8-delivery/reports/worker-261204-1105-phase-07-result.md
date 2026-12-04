# Phase 7 result: keeper target, queue bound, status idle, land branch fields (widen collapse not delivered)

Files edited: `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/{keeper,queue}.rs`, `packages/supervision/rust/tests/{keeper,queue}.rs`.
`portfolio.rs` and `tests/portfolio.rs` are untouched (step 3 not delivered, see below). Nothing was staged or committed.

## Step 1 — the keeper decides the wake target (done)

- `keeper.rs`: `delivery(need, &dyn Recipients) -> Delivery::{Send(ref) | Skip(reason)}`. A role reference is mailed
  as named; an actor reference mails the session if the directory knows it, else its successor, else
  `Skip("successor-unknown")`; a run reference is `Skip("run-has-no-session")`; a capability name is
  `Skip("capability-has-no-session")` (it was mailed as `--to edit` and failed). A run reference is recognised by
  exact id shape only: `unit-run-<digits>-<hex>`, optionally followed by `/…` (assignment id), optionally behind
  `run_` (run id, `run_unit-run-…/producer/<n>_<nn>`). The earlier run-to-lead lookup is removed: identity has no run
  index, so it always answered nothing, and the wake path passes `needs`, not `waitingOn`. The earlier "contains `/`"
  rule is removed too, because an Identity full id (`<machine>/<local>` ) contains `/` and is a session.
- Skip reasons are recorded: `KeeperPlayers::wake` appends a second keeper-wake decision whose reason is
  `actor-live:skipped:<reason>` (`keeper::SKIPPED_MARK`), so skips can be counted from the event store.
  `KeeperHistory` read folds the suffix back (`keeper::base_reason`), so the pure decision still sees the same last
  reason and does not re-wake every tick. `keeper.rs` `decide` and `wake.rs` are unchanged (`wake.rs` is outside this
  round's write scope, which is why the skip is recorded from the wiring and not before the first record).
- `keeper.rs`: `door_failure(exit, stdout, stderr)`: stderr when present, otherwise the refusal code (and message)
  from the stdout JSON. This is what the `--json` door answers, so the `keeper-door-exit-N:` detail is no longer blank.
- `wiring/supervision.rs`: `KeeperPlayers::wake` only executes `keeper::delivery`; a skip logs one stderr line and
  returns Ok, so no `needs-judgement` is raised. `impl keeper::Recipients for KeeperPlayers` answers the three facts
  (directory lookup and the existing `successor`). `command` uses `door_failure`.
- Proof: `tests/keeper.rs` `a_wake_skips_a_run_or_capability_by_name_and_still_mails_a_full_session_id` (run
  references of all three shapes skipped by name, capability skipped by name, full session id `machine-1/sess-7`
  still mailed, gone session to its successor) and `a_refused_door_call_keeps_its_stdout_code_when_stderr_is_blank`.
- Not proven by a test: the recorded `…:skipped:…` decision and its fold in `KeeperHistory` (wiring code, needs a
  live event store and a run-shaped actor need); checked by reading only.

## Step 2 — `supervisor queue` is bounded (done, no cursor)

- `queue.rs`: `bounded(events, size_of, budget)` and `REPLY_BUDGET_BYTES = 40_000` (the head answer limit is 60 000).
  The first event is always kept, so a reply is never empty while events wait.
- The verb returns the oldest events that fit plus `more` (count left) and a text line saying so. The caller closes
  what it read with `supervisor handled` and reads again, so it reaches the end with no new argument. I chose this over
  a `--cursor` flag because the flag list for a confined head lives in `apps/fgos/src/routing.rs` and
  `packages/run-supervisor/contracts/head-request.v1.json`, outside this phase's write scope. No grant changes.
- Proof: `tests/queue.rs` `a_reply_holds_the_oldest_events_that_fit_the_budget_and_counts_the_rest` (10 events over
  five replies, plus the one-oversize-event case). The existing `the_queue_lists_the_raised_event…` and the confined
  queue test still pass with the new `more` field.

## Step 3 — repeated widens cost one main commit (NOT delivered)

Neither option fits this phase's write scope. A widen commit is published to main by `run_land`, so collapsing means
amending published history. Carrying the widened paths with the phase's own land means the land door
(`packages/supervision/rust/src/land.rs`, outside scope) must apply pending widened footprint text, and until then
admission, overlap checks and the lead's footprint-checked land would not see the widened paths. I wrote no partial
mechanism. Needs a write to `packages/supervision/rust/src/land.rs` (and a decision between collapse-by-batching and
carry); listed in `needsWrites`.

## Step 4 — main-notes query and what widens say

Query for the main-notes hour (criterion 10): `git log main --since=<hour start> --format=%s | grep -c 'widen phase'`
against `git log main --since=<hour start> --format=%s | wc -l`; compare the widen share with the other note kinds.

Counts on main since 2026-11-20: 215 widen commits of 4748 (4.5%). They are concentrated: 20 on the tier-1 plan, 19 on
tier 3, 13 on tier 0, 12 each on tier 4 and tier 5, 8 on `261127-0018-dead-supervisor-head-stop`. Plans widen many
times, so planners under-trace footprints, mostly on large multi-component tier plans. The first widen of a plan is
the signal; the 10th to 20th mean the footprint was drafted from the plan's prose and not from a trace of the files
the phases touch.

## Step 5 — production `status_changed_since` (done)

`QueryDefinitions::status_changed_since` runs the Observe query door in process:
`--kind fgos.plan.status,fgos.discussion.status --since <instant> --by subject.id --agg count`, true when any row
comes back. Proof: `supervision_verbs.rs` `a_plan_status_commit_makes_the_next_idle_tick_full_in_the_real_host`
(idle interval 3600; tick 2 is `idle`, a plan status commit then makes tick 3 not idle). `since` is truncated to whole
seconds, so a status record in the same second as the last tick counts as changed (one extra full tick, never a miss).

## Step 6 — `run_land` carries `branchDeleted` / `branchKept` (done)

`run_land` adds `branchDeleted` (`"<branch> at <tip>"`) and `branchKept` (`"<branch> kept: <reason>"`) when the land
outcome carries them. Proof: `supervision_verbs.rs` `land_gates_a_branch_pushes_it_and_fast_forwards_local_main` now
asserts `branchDeleted` starts with `topic at ` and `branchKept` is absent, then a `--squash` land of a second scene
asserts `branchKept` starts with `topic kept: ` and `branchDeleted` is absent.

## Verification

- `cargo test -p fgos-supervision`: all pass (including the new keeper and queue tests).
- `cargo test -p fgos --test supervision_verbs`: 36 passed, **1 failed**:
  `a_row_routed_to_notify_runs_the_mailbox_verb_and_is_counted_as_a_notify_or_an_error` asserts `wakes == 1` and gets 0
  (`errors: 2`) on the first tick. It is deterministic. I could not run a clean-base comparison (creating a second
  worktree was denied), so I cannot say it is pre-existing. The failing path is the first tick's supervisor wake and
  notify, not the keeper wake, the queue verb, `status_changed_since` (not called on a tick that is idle-due) or
  `run_land`; I did not change them.
- Review-fix round: `cargo test -p fgos-supervision --test keeper --test queue` pass (21 and 18); `cargo fmt --all`
  clean. In the same round `a_row_routed_to_notify…` failed again with `wakes 0, errors 2`; still not compared with
  main (a second worktree/build of main was not attempted in this round: the sandbox refuses scratch files and
  worktree creation), so whether it fails on main is unknown.
- New wiring test `a_queue_with_more_than_one_reply_of_events_answers_a_bounded_reply_and_counts_the_rest`
  (20 raised events of 4 000 bytes; asserts a bounded reply, `more >= 1`, shown + more == 20). **It did not run in
  this round**: it is gated and this session is OS-confined (`skip: … running under the fgOS gate`), so the "ok" is a
  skip, not a pass. It must be run outside the confinement.
- Earlier-round note, superseded: the first round reported that no gated test skipped; in the review-fix round the
  session was confined and the gated tests skipped.
- `cargo fmt --all --check`: clean.
- `cargo clippy -p fgos-supervision --all-targets -- -D warnings` did not run to the end: it stops on errors in the
  dependency crates `fgos-git` (`redundant_closure`) and `fgos-mailbox-core` (`too_many_arguments`), which this change
  does not touch. Clippy on my own files is therefore unverified.
- Not done from AGENTS.md: GitNexus `impact`/`detect_changes` were not run (no MCP tool in this session).
