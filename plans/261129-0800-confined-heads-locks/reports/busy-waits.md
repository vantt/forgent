# Busy waits on the ticket (phase 5)

The first attempt's commit was cut off mid-edit, so every part was re-read. Verified and finished here.

## Ceiling and ticket

- `BUSY_CEILING_MS` (15 min) lives in `packages/holder-lock/rust/src/lib.rs`.
- `wait_busy` in `packages/run-supervisor/rust/src/head_request.rs` writes the ticket (`state: running`, `code: lock-busy`,
  holder in `message`), answers `{ticket, state: running, code: lock-busy}`, and retries detached (backoff 500 ms doubling
  to 4 s) until success or the ceiling. It settles `done` with the result or `failed` with the last code and holder.
  The fast path is untouched; `request result` is answered while a retry runs.
- The session write publish busy budget (`BUSY_BUDGET`, `BUSY_ATTEMPT_WAIT_MS`, backoff constants, `retry_busy`,
  `catch_up_main_within`) is gone; the publisher makes one attempt. The `write-busy` code is gone from the contract,
  the contract-code test and the code comment.

## Per verb: where lock-busy is emitted, and whether it is retried

| verb | where lock-busy comes from | before any effect? | retried by the head ticket |
|---|---|---|---|
| `session write` | `CatchUpRefusal::Busy` from the catch-up, mapped to `lock-busy` in `write_and_publish` before the clean check, the base check and the file install | yes (proved by the busy-write test: file still `old` while busy) | yes; the retry keeps the first blob base, so a file changed meanwhile ends `write-base-stale` and is never overwritten. A publish refusal after the install is never retried |
| `questions answer` | the route child's own `lock-busy` line (`RouteRefused`), taken before the append | by construction (the append is the effect) | yes, but see the concern: no production code in this tree emits that code for it today, so the retry path is wired and proved with a stand-in route child only |
| `land` | `acquire_or_busy` in `packages/git/rust/src/land.rs`: merge slot at prepare (before the candidate exists), and at publish/recovery/cleanup paths after earlier steps | merge-slot at prepare yes; the later sites follow effects | no: land keeps its route-owned ticket (`startTicket`) and its own busy handling; the ticket runs the host verb once |
| `supervisor widen` | same route-owned ticket (`widenVerb` -> `startTicket` in `src/session-host/head-request.mjs`) | not proved here | no |

## Land lock classes (carry a)

Every `.acquire(...).map_err(failure)` site in `packages/git/rust/src/land.rs` now goes through `acquire_or_busy`: held or
timed-out gives `Busy` (`retryable: true`) with the holder in the diagnostic; any other acquire error stays a refusal.
`rg "\.acquire\(" packages/git/rust/src/land.rs` shows only the helper's own call. The merge-slot and recovery tries of
`push_land_candidate` recovery, `release_land_worktree` callers and `acknowledge_land` wait up to `BUSY_CEILING_MS`;
the main-checkout tries keep their 5 s wait and now report `main-checkout-busy`.

## Abandon waits on a held slot (carry d)

`Lander::abandon` in `packages/supervision/rust/src/land.rs` only calls `recover_land` and `acknowledge_land`, so the wait is
in the Git door and `abandon` needed no source change. Owning proof (`packages/supervision/rust/tests/land.rs`):
`abandoned_land_cleanup_waits_for_a_held_merge_slot_then_settles_and_releases_its_candidate` holds the slot, sees the
cleanup wait (no refusal), releases it, and sees the cleanup settle and the candidate worktree and pins go. It runs the
same two Git calls as `abandon` because `abandon` is private.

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
  plus `busy_detail`, which admits only `lock-busy`. Backoff doubling and the cap are no longer asserted by a test (the
  schedule lives in `wait_busy`); that is the one assertion that has no owner and is named as a gap.
- `a_held_worktree_admin_is_waited_out_or_answered_busy` (a step of the scene test) now asserts one attempt answers Busy
  naming `worktree-admin-held` with the checkout untouched, then that the next attempt catches up; it still proves the
  real Git boundary.
- The `resource-busy` -> `write-busy` row of the catch-up refusal table in `head_request.rs` was removed: the `write-busy`
  behaviour is gone; the busy write test owns the replacement.
- Added: `a_busy_questions_answer_answers_a_ticket_and_settles_done_once_the_lock_is_free`.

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
- `questions answer` has no production emitter of `lock-busy` yet (the event-store append reports its own errors); the
  ticket path is ready for it but unproved against real contention.
- `fgos land` and `supervisor widen` are not covered by the head-ticket retry; their pre-effect proof was read from code only.
