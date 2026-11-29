# Busy waits on the ticket (phase 5)

The first attempt's commit was cut off mid-edit, so every part was re-read. Verified and finished here.

## Ceiling and ticket

- `BUSY_CEILING_MS` (15 min) lives in `packages/holder-lock/rust/src/lib.rs`.
- `wait_busy` in `packages/run-supervisor/rust/src/head_request.rs` writes the ticket (`state: running`, `code: lock-busy`,
  holder in `message`), answers `{ticket, state: running, code: lock-busy}`, and retries detached (backoff 500 ms doubling
  to 4 s) until success or the ceiling. It settles `done` with the result or `failed` with the last code and holder.
  The fast path is untouched; `request result` takes no busy flag and is answered at any time, including while a retry runs.
  A panic inside the retry loop, or a failing final ticket write, never leaves the ticket `running`: the loop runs under
  `catch_unwind` and settles `failed` with `verb-failed` (see Review fixes 3).
- The session write publish busy budget (`BUSY_BUDGET`, `BUSY_ATTEMPT_WAIT_MS`, backoff constants, `retry_busy`)
  is gone; the publisher makes one attempt. The old `catch_up_main_within` (a retrying catch-up) went with it; the
  name is reused by the blocking review fix below for the one-attempt catch-up that takes its merge-slot bound as an
  argument. The `write-busy` code is gone from the contract, the contract-code test and the code comment.

## Per verb: where lock-busy is emitted, and whether it is retried

| verb | where lock-busy comes from | before any effect? | retried by the head ticket |
|---|---|---|---|
| `session write` | `CatchUpRefusal::Busy` from the catch-up, mapped to `lock-busy` in `write_and_publish` before the clean check, the base check and the file install | yes (proved by the busy-write test: file still `old` while busy) | yes; the retry keeps the first blob base, so a file changed meanwhile ends `write-base-stale` and is never overwritten. A publish refusal after the install is never retried |
| `questions answer` | none: its route never answers `lock-busy` (the refusal code is the last `[code]` of the question use case's message, `internal` for a store failure) | n/a | no: removed from the retried set; contract `busyTickets.verbs` is `["session write"]` |
| `land` | `acquire_or_busy` in `packages/git/rust/src/land.rs`: merge slot at prepare (before the candidate exists), and at publish/recovery/cleanup paths after earlier steps | merge-slot at prepare yes; the later sites follow effects | no: land keeps its route-owned ticket (`startTicket`) and its own busy handling; the ticket runs the host verb once |
| `supervisor widen` | same route-owned ticket (`widenVerb` -> `startTicket` in `src/session-host/head-request.mjs`) | not proved here | no |

## Land lock classes (carry a)

Every `.acquire(...).map_err(failure)` site in `packages/git/rust/src/land.rs` now goes through `acquire_or_busy`: held or
timed-out gives `Busy` (`retryable: true`) with the holder in the diagnostic; any other acquire error stays a refusal.
`rg "\.acquire\(" packages/git/rust/src/land.rs` shows only the helper's own call. The merge-slot and recovery tries of
`push_land_candidate` recovery, `release_land_worktree` callers and `acknowledge_land` take an explicit wait: the cleanup
after a delivered land and CLI recovery (`recover_land`, `acknowledge_land`) are zero-wait and leave a busy slot for a
later `fgos git recover`; abandoning an attempt (`recover_land_within`, `acknowledge_land_within`) waits up to
`BUSY_CEILING_MS` (15 min). The main-checkout tries keep their 5 s wait and now report `main-checkout-busy`.

## Abandon waits on a held slot (carry d)

`Lander::abandon` (`packages/supervision/rust/src/land.rs:1250`) passes `fgos_holder_lock::BUSY_CEILING_MS` to
`recover_land_within` and `acknowledge_land_within`. The held-slot wait is owned at the git level, in
`packages/git/rust/tests/land.rs`:
`settling_an_abandoned_land_waits_for_a_held_merge_slot_and_answers_busy_at_once_with_no_wait` leaves a prepared land
to abandon, holds the merge slot on another thread, and asserts both calls answer `merge-slot-busy` at once with wait 0
(the delivered-cleanup path), and with a 10 s wait block until the slot is released, then leave no candidate, no pins
and one worktree. `Lander::abandon` passing `BUSY_CEILING_MS` is one line of wiring to that proven git behaviour and
has no separate proof of its own.

Contention is not staged through `land`: the land under test holds the trunk merge slot while its own gate runs, and
`abandon` drops the session (freeing the slot) and re-acquires it inside `recover_land_within`, so no outside holder can
be placed deterministically between the two. An earlier test that tried this panicked in its helper thread and hung.

## projectRoot fallback (carry b)

`from_envelope` takes `session.projectRoot` only when it is an absolute string and otherwise uses the envelope cwd, as
`src/session-host/head-request.mjs` does. Test: the envelope test in `tests/head_request.rs` now accepts a null,
relative, numeric and empty root (each builds a server). The contract and spec describe the fallback.

## Tests retired or changed

- `apps/fgos/tests/session_write_publish.rs`: `a_catch_up_refused_busy_while_a_writer_is_pending_lands_once_the_writer_settles`,
  `a_catch_up_whose_writer_never_settles_is_busy_naming_the_last_code_inside_the_budget` and
  `a_catch_up_refusal_that_is_not_busy_is_returned_at_once_not_retried` tested `retry_busy`, which is deleted (its
  behaviour moved to the ticket). Owners now: `a_busy_write_answers_a_ticket_and_retries_after_release_without_overwriting_a_changed_base`
  (retry until the lock frees, settle `done`, frozen base) in `tests/head_request.rs`; "a non-busy refusal is not retried"
  is owned by the existing refusal tests there (`head_write_whose_catch_up_is_refused_is_refused_by_name_before_the_clean_check`)
  plus `busy_detail`, which admits only `lock-busy`. The ceiling and the backoff clock are the `BusyWait` parameter of the
  head request `Config`; `a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule`
  owns expiry and the schedule (pauses 500, 1000, 2000, 4000, then 2500 cut to the ceiling).
- `a_held_worktree_admin_is_waited_out_or_answered_busy` (a step of the scene test) now asserts one attempt answers Busy
  naming `worktree-admin-held` with the checkout untouched, then that the next attempt catches up; it still proves the
  real Git boundary.
- The `resource-busy` -> `write-busy` row of the catch-up refusal table in `head_request.rs` was removed: the `write-busy`
  behaviour is gone; the busy write test owns the replacement.
- Retired: `a_busy_questions_answer_answers_a_ticket_and_settles_done_once_the_lock_is_free`: `questions answer` is no
  longer retried (its route never answers `lock-busy`), so the behaviour was removed.
- Replaced: `abandoned_land_cleanup_waits_for_a_held_merge_slot_...` by the real-`land` abandon test named above.
- Added: the busy write expiry and backoff test named above.
- Retired: `a_failing_gate_land_abandons_to_one_worktree_and_no_pins` (supervision `tests/land.rs`). Its behaviour
  is owned by `a_failing_gate_that_leaves_ignored_bytes_names_the_gate_first_and_leaves_no_candidate` (a failing gate
  leaves no candidate and one worktree) and `a_failing_gate_names_its_failing_test_keeps_the_full_log_and_settles_its_own_operation`
  (the real land with a failing gate settles its own operation), both in the same file.
- Added: `a_retry_that_panics_settles_its_ticket_failed` (`tests/head_request.rs`), see Review fixes (3).

## Review fixes

1. **Spec decision history corrected.** The 2026-11-29 entry in `docs/platform/run-supervisor/spec.md` said both
   `session write` and `questions answer` are retried, and that land's cleanup paths (abandon, acknowledge, recovery)
   wait to the ceiling. Both were wrong against the code: `busyTickets.verbs` is `["session write"]`, and
   `acknowledge_land` / `fgos git recover` pass 0. The entry now says only `session write` is retried, only the
   abandon path (`recover_land_within`, `acknowledge_land_within`, whose ceiling `Lander::abandon` supplies) waits,
   and delivered cleanup and recover stay zero-wait.
2. **`request result`'s exemption stated.** `decide` in `packages/run-supervisor/rust/src/head_request.rs` (~line 1518)
   serves `request result` before the busy flag is taken, so "at most one request runs at a time" never applies to it.
   `head-request.v1.json` `order[busy]`, the `busy` refusal code and `busyTickets.safety`, and the spec's section 5.1
   paragraph and "Busy head verbs wait on a ticket" paragraph, now name the exemption in place of the narrower
   "stays answerable while a retry runs".
3. **A panicking retry no longer leaves a `running` ticket.** The retry thread's loop runs inside
   `std::panic::catch_unwind(AssertUnwindSafe(..))`; a panic settles the ticket `failed` with `verb-failed` and the
   panic message in `message` (also one `supervisor.log` line), and a failing final `write_ticket` is retried once and
   logged. Proof: `a_retry_that_panics_settles_its_ticket_failed` in `tests/head_request.rs`. The seam is the existing
   `Config` ports: `catch_up` answers `lock-busy` on the first attempt (which opens the ticket) and panics on every
   attempt the retry makes, so the panic happens on the detached thread; the test then reads the settled ticket and
   asserts `failed` / `verb-failed` / the panic text and that the file was not written.
4. **Duplicate supervision land test removed.** See "Tests retired or changed". Recorded here as the brief asks:
   `settling_an_abandoned_land_waits_for_a_held_merge_slot_and_answers_busy_at_once_with_no_wait`
   (`packages/git/rust/tests/land.rs`) owns the held-slot wait; `Lander::abandon` passing `BUSY_CEILING_MS` is one line
   of wiring with no separate proof; and the delivered-path `acknowledge_land` staying zero-wait is a recorded
   deviation from brief step 2 — a deferred cleanup never fails a land, and a 15-minute wait after publish would delay
   the land's own result for a cleanup that `fgos git recover` can do later.

### Verify after the review fixes

| command | result |
|---|---|
| `cargo test -p fgos-run-supervisor --test head_request` | 71 passed (`-p fgos --bin fgos` and `-p fgos-run-supervisor --example internal_harness` built first; without them two unrelated tests fail on a missing binary) |
| `cargo test -p fgos-supervision --test land` | 91 passed (one test retired) |

## Verify (each run piped through tail)

| command | result |
|---|---|
| `cargo test -p fgos-holder-lock` | 71 passed, 1 failed: `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not`. I could not run it with `env -u FGOS_STATE_ROOT` (the sandbox refused `env`), so this is run with the ambient environment. The failing test reads the process table and does not touch `BUSY_CEILING_MS` (the phase's only change to this crate); not confirmed as environmental |
| `cargo test -p fgos-run-supervisor --test head_request` | 70 passed |
| `cargo test -p fgos-supervision --test land` | 92 passed |
| `cargo test -p fgos-git --test land` | 23 passed |
| `cargo test -p fgos --test session_write_publish` | 4 passed |

## Concerns

- The holder-lock failure above needs a rerun with `env -u FGOS_STATE_ROOT`.
- `supervisor widen`'s catch-up now waits to the ceiling for the merge slot, but its pre-effect proof is still read
  from code only: the widen route's own ticket runs the verb once, and no test places a holder between the widen's
  catch-up and its write.

## Blocking review fixes

A review found two blocking gaps against acceptance criterion 2 (a head's lock wait may reach `BUSY_CEILING_MS`),
both fixed here.

1. **A land's merge-slot wait is now the ceiling, not 30 s.** `LandPorts` (`packages/supervision/rust/src/land.rs`)
   gained `slot_wait_ms`: "bound on waiting for the target's merge slot where it is the first lock the land takes and
   nothing else is held". It is used at exactly those first-lock sites — `catch_up`'s slot, `prepare_land` in
   `Lander::prepare`, and `land_paths`'s slot. `wait_ms` keeps its old job, bounding the main-checkout wait inside
   `publish_land`, so a land that already holds the slot never holds it longer than before, and an earlier land whose
   gates run for minutes no longer makes a second land answer `merge-slot-busy` after 30 s. `fgos land` in
   `apps/fgos/src/wiring/supervision.rs` sets `slot_wait_ms = fgos_holder_lock::BUSY_CEILING_MS` and keeps
   `wait_ms = 30_000`. Every other constructor states it: `apps/fgos/src/wiring/session_write_publish.rs` (catch-up and
   publish) and the `ports()` helper of `packages/supervision/rust/tests/land.rs`, whose fixture passes its one bound
   for both fields so a test asking for no wait still takes the slot without waiting.
   `docs/platform/run-supervisor/spec.md`'s 2026-11-29 decision entry now records that a land, from a head or a person,
   waits up to the ceiling for the merge slot at its start.

2. **`catch_up_main_within` is back, as a one-attempt catch-up with an explicit bound.** The review found that
   `run_widen` and `HostAdmission::admit` call `publisher.catch_up` and, with the publisher at wait 0, failed
   `merge-slot-busy` at once with no wait at all. `pub fn catch_up_main_within(root, writer, slot_wait_ms)` in
   `apps/fgos/src/wiring/session_write_publish.rs` builds the land's ports with the caller's merge-slot bound and
   `wait_ms = 30_000` for the main checkout. `publisher()`'s `catch_up` — the head `session write` fast path, whose
   detached ticket owns the long wait — goes through it with a 5 s slot wait, so brief contention still answers
   synchronously and a longer hold opens a ticket as before. `run_widen` and `HostAdmission::admit` call
   `catch_up_main_within(.., fgos_holder_lock::BUSY_CEILING_MS)` directly: the merge slot is the first lock a catch-up
   takes, so the long wait holds nothing else. The `WritePublisher` type in `packages/run-supervisor` is unchanged; the
   function is reached from the wiring, not through the port.

Owning proof for (2): `a_catch_up_whose_merge_slot_is_held_briefly_waits_and_succeeds_once_it_is_released` in
`apps/fgos/tests/session_write_publish.rs`, which reaches `catch_up_main_within` because that test target compiles
`../src/wiring/session_write_publish.rs` from source (the same way the rest of the file does). It holds
`refs/heads/trunk`'s merge slot on another thread for 1 s, calls `catch_up_main_within` with a 10 s wait, and asserts
`Ok`, that the call returned no earlier than the release, and that the main checkout caught up to the remote. Run with
wait 0 the same test fails `Busy { code: "merge-slot-busy", waited_ms=0 }` (checked by hand before restoring the
bound), so it fails on the behaviour it names rather than on the fixture. It runs in its own process like the
read-only-state-root test: the scene sets process-wide state.

Fix (1) is wiring of a bound to proven git behaviour (`acquire_merge_slot` / `prepare_land` waiting `wait_ms`,
`merge-slot-busy` on timeout) and has no separate proof of its own. The `fgos land` route keeps its route-owned
ticket, which runs the verb once, so `fgos land` is no longer *retried* at all — it now waits at the slot instead,
which is why the Concerns line about land not being covered by the ticket is gone.

### Verify after the blocking review fixes

| command | result |
|---|---|
| `cargo test -p fgos-supervision --test land` | 91 passed |
| `cargo test -p fgos-git --test land` | 24 passed |
| `cargo test -p fgos --test session_write_publish` | 5 passed (one new test) |
| `cargo test -p fgos-run-supervisor --test head_request` | 71 passed |
| `cargo build -p fgos` | finished, no errors |

## Recheck fixes

A recheck of commit `21adefd6ef` found two races its longer waits made worse. Both are bound values in
`apps/fgos/src/wiring/supervision.rs`; no new test.

1. **A widen's inner land no longer waits to the ceiling.** `run_land` (~line 2787) takes a `slot_wait_ms: u64`
   parameter and passes it as `LandPorts.slot_wait_ms`. The `fgos land` route (~line 3600) passes
   `fgos_holder_lock::BUSY_CEILING_MS`. `run_widen` (~line 2874) writes `plans/<dir>/plan.md` into the main checkout
   and then lands it; with the ceiling there, the land could sit on a held merge slot while that edit stayed
   uncommitted, so a land queued meanwhile that touched the same `plan.md` failed `main-checkout-dirty-overlap` after
   its push and needed recovery. The inner land now passes `30_000`, the wait every land had before this phase, with
   a one-line comment saying why. `run_widen`'s own catch-up before the write keeps `BUSY_CEILING_MS`: nothing is
   written yet at that point, so the slot is the only lock it holds.
2. **A supervisor wake's admission catch-up stays inside the forwarder bound.** `HostAdmission::admit` (~line 866)
   called `catch_up_main_within` with `BUSY_CEILING_MS`, but a confined supervisor reaches `supervisor wake` through
   the head-request forwarder, which kills the child after 60 s (`VERB_TIMEOUT` in
   `packages/run-supervisor/rust/src/head_request.rs`). A catch-up waiting up to 15 minutes could therefore be killed
   mid-publish and leave `plan.md` uncommitted. It now passes `30_000`, with a one-line comment naming the 60 s
   forwarder bound.

Both are bound values on wiring whose waiting behaviour is already proven:
`a_catch_up_whose_merge_slot_is_held_briefly_waits_and_succeeds_once_it_is_released` owns the catch-up wait and its
release, and the git land merge-slot tests own the land slot wait itself.

### Verify after the recheck fixes

| command | result |
|---|---|
| `cargo build -p fgos` | finished, no errors |
| `cargo test -p fgos --test session_write_publish` | 5 passed |
