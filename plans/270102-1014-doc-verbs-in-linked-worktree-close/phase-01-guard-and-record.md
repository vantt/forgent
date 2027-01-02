# Phase 1: guard the real route and record the live run

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: Facts, Acceptance criteria.
- `apps/fgos/src/invocation_doors.rs`, its `tests` module: the test
  `doc_locate_check_and_ticket_run_in_a_directory_without_a_store_while_doc_reserve_is_still_refused`, and the later test that reads
  `crate::routing::command_routes()[verb]`.
- `packages/host-runtime/contracts/command-routes.json`, the `doc` route (read; edited only for the red run, then restored).

## Files

- `apps/fgos/src/invocation_doors.rs`
- `plans/270102-1014-doc-verbs-in-linked-worktree-close/reports/**`

## Steps

1. Before changing the test, delete the `storeless` key of the `doc` route and run the owning test. Expected: it stays green, which shows the gap.
   Restore the file. If it is red, the gap does not exist: change no code, record that, and go to step 4.
2. Replace the hand-written route in the test with `&crate::routing::command_routes()["doc"]`. Keep every assertion. Correct the comment if it no
   longer fits.
3. Delete `storeless` again, see the test fail with `.fgos/ not found`, restore the file, see it pass. Save the three outputs in `reports/`.
   `git diff --exit-code -- packages/host-runtime/contracts/command-routes.json` must be clean before the commit.
4. Live run on the active release, through the launcher, in a linked worktree where `test ! -e .fgos` holds: `fgos doc locate --json --intend`
   with a real draft, `fgos doc ticket` with a ticket built from that answer (decision `ask` needs no request), `fgos doc check`, and the control
   `fgos search-space status --space doc-locate`. Record each argv, exit code and first lines in `reports/`. A control that is not refused
   means the worktree has a store, or `p-cqhnaysxbk` has landed: say which.

## Verification

```bash
cargo test -p fgos doc_locate_check_and_ticket_run
cargo clippy -p fgos --all-targets
fgos coding test run --base <branch point>
```

Pass: all green, the red output of step 3 is in `reports/`, and the live run shows no store refusal of the three verbs.

## Rollback

Revert the phase commit. No production code, format or configuration changes.
