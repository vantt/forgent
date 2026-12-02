# Phase 3: Leftovers reaped — producer report

Commit subject: `fix(run-supervisor): reap every dead release ticket, under linked worktrees, guarded per checkout, and sweep dead test-run temp dirs`

## What changed

- `packages/run-supervisor/rust/src/head_request.rs`
  - `reap_release_checkouts(project_root, linked_roots, remove)` now settles every running ticket whose runner is dead, including the case of two tickets matching one checkout. The checkout is removed when every matching ticket is dead or settled; if one matching ticket is not removable the checkout is named ambiguous and left alone.
  - New `ReapReport.skipped_tickets` (`ticket`, `reason`): a running ticket with no runner field ("the ticket has no runner field"), an unknown verdict ("the runner's liveness is unknown"), or whose checkout guard another reaper holds ("another reaper holds the checkout guard"). A live runner is not listed.
  - New `CheckoutReapGuard`: one non-blocking holder lock per checkout under `.fgos/runtime/release/reap/`. Tickets are re-read under the guard, so a recover racing a gate-start reaper yields one reap and no error.
  - New `linked_worktree_roots(project_root)`: the project's linked worktrees (through the git Inspect listing). The gate-start reaper (`reap_leftovers`) and `fgos git recover` both use it, so both reap the same set.
- `apps/fgos/src/wiring/git_incidents.rs`: recover passes the linked roots and reports `skippedTickets` in its message and data.
- `scripts/run-tests.mjs`: `makeRunTemp` writes the owner (process-door identity) into `.fgos-run-owner.json`; `sweepDeadRunTemps` removes `fgos-test-run-*` dirs whose owner the door judges dead, and leaves alive, unknown and unmarked dirs alone. A run sweeps before it makes its own dir. An `exit` listener removes the run's dir on exit paths that skip the `finally`. The watchdog cleanup of killed launchers is unchanged.
- `scripts/test-select-coverage-map.mjs`: uses the same `makeRunTemp` and a once-per-temp-root `sweepDeadRunTemps`.

## Tests (one owning proof each)

- `tests/head_request.rs`: the old ambiguous-checkout test is replaced by one asserting that the dead ticket of an ambiguous checkout is settled and the unjudged one is named skipped. Added: two dead tickets (one in a linked worktree) settle and the checkout is removed; a held guard skips without error and the next pass reaps once.
- `tests/git_recover_confirm_dead.rs`: the ambiguous case now has a dead ticket (settled) and an unjudged one (skipped), plus a dead ticket under a linked worktree.
- `test/scripts/run-tests.test.mjs`: a killed run's dir is gone after the next run starts, a live run's and an unmarked dir stay; an unjudgeable owner is kept with its reason.

## Verify results

- `cargo test -p fgos --test git_recover_confirm_dead`: 4 passed.
- `cargo test -p fgos-run-supervisor --test head_request`: 88 passed, 2 failed, both outside this change: `a_busy_write_that_never_frees_settles_failed_with_the_last_holder_after_the_backed_off_schedule` (session write `lock-busy` message) and `only_the_head_request_handover_uses_the_active_payload_and_still_verifies_the_envelope` (`NotFound` at tests/head_request.rs:450). I did not confirm them against the base commit. The three reaper tests pass.
- `node --test test/scripts/run-tests.test.mjs` fails in this sandbox: the process door is not shipped for a bare checkout, and `/var/tmp` is read-only. Through the staged runner (`node scripts/run-tests.mjs test/scripts/run-tests.test.mjs`): 65 passed, 4 failed. The 4 failures are the SIGTERM/SIGINT/SIGHUP gate tests and the fixture-root test, all `EROFS` at `mkdtemp /var/tmp/fgos-test-fixtures-*` in the test body (sandbox-only). The new tests pass.

## Concerns

- A pre-existing `fgos-test-run-*` dir with no marker is never swept (no owner to judge); only dirs made after this change are.
- Pass condition of criterion 4 is met for the reaper, recover and the killed-run sweep; the signal-kill gate tests could not run here.
