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
- The session write publish busy budget (`BUSY_BUDGET`, `BUSY_ATTEMPT_WAIT_MS`, backoff constants, `retry_busy`,
  `catch_up_main_within`) is gone; the publisher makes one attempt. The `write-busy` code is gone from the contract,
  the contract-code test and the code comment.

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
- `fgos land` and `supervisor widen` are not covered by the head-ticket retry; their pre-effect proof was read from code only.
