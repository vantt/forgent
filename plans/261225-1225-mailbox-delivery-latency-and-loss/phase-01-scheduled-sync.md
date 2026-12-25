# Phase 1: the scheduled sync runs

Capability: `code:implement`.

## Inputs
- `apps/fgos/src/wiring/mailbox_sync.rs` (`main`, `parse`, `run`), `apps/fgos/src/wiring/mailbox_config.rs` (`project_mailbox`, `CrossMachine`)
- `core/config-standard/scheduler.yaml` (row `mailbox-sync`), `DetachedRunner` in `apps/fgos/src/wiring/scheduler.rs` (starts jobs in the project root)
- `apps/fgos/tests/mailbox_sync_child.rs`

## Files
`apps/fgos/src/wiring/mailbox_sync.rs`, `apps/fgos/tests/mailbox_sync_child.rs`, `docs/platform/scheduler/spec.md`

## Steps
1. Write the failing test first: read the `mailbox-sync` argv from `core/config-standard/scheduler.yaml` (never retype it), run it with
   the built binary in the scene's main checkout, and see that the event is not pushed.
2. No arguments: the project is the working directory, the remote is the one `project_mailbox` returns. The two-flag form stays as it is.
3. Anything else: one stderr line naming the expected forms, status 0.
4. The no-argument form holds the scheduler job lock with one try (`job_lock`, as `run_measure` in `supervision.rs`); busy ends quietly. Test it.
5. The unit test in `mailbox_sync.rs` expects empty arguments to be refused: change that case only.
6. Change the bad-flag half of the existing quiet-exit test to expect that line. Outside a repository it stays silent.
7. In the scheduler spec's section 5, say the job runs in the project root and takes its remote from config.

## Verify
`cargo test -p fgos --test all mailbox_sync_child`, `cargo test -p fgos --bin fgos mailbox_sync` and `fgos coding test run --base mailbox-delivery-latency-and-loss/plan`. Pass: green, and the
new test was seen red before step 2.

## Rollback
Revert the phase's commit.
