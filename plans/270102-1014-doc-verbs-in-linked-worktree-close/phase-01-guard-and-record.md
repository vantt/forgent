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

1. **Live run, by the lead from its own cage, before any build, test or Node command** in the plan-branch worktree, freshly made from main's tip. On the
   active release, through the launcher:
   - `test ! -e .fgos`, before and after the calls. If it fails before, make a fresh worktree; the calls below prove nothing in this one.
   - `fgos doc locate --json --intend none --draft "<real draft>"`, `fgos doc check --all`, and `fgos doc ticket --input <ticket> --answer <that answer> --json`
     with decision `ask`, which needs no request. Run the first two in the main checkout too and compare.
   - The control `fgos search-space status --space doc-locate`. If it is not refused, the worktree has a store or `p-cqhnaysxbk` has landed: say which.
   - One read-only worker and one writing worker (the writing one may be the worker of step 2, as its first act) each run the same `fgos doc locate` in a
     linked worktree. Note whether theirs had `.fgos/`.
   - `git status --short` of the main checkout before and after, and one record per call. The store gets a caged agent's records only when its attempt ends: read
     the workers' with `fgos metrics query --kind fgos.doc.locate --since -1h` after their runs, and the lead's own in
     `$FGOS_ATTEMPT_OUTBOX/records.jsonl`.
   Save argv, exit codes and raw answers in `reports/`. If one of the three verbs is refused by the store, stop: the fix does not hold, and this plan
   must be rewritten.
2. In the owning test, replace the hand-written route with `let route = &crate::routing::command_routes()["doc"];` and pass `route`, not `&route`, in both
   `doors(...)` calls. Keep every assertion. Correct the comment if it no longer fits.
3. Delete the `storeless` key of the `doc` route, see the test fail with `.fgos/ not found`, restore the file, see it pass. Save both outputs in `reports/`.
   `git diff --exit-code -- packages/host-runtime/contracts/command-routes.json` must be clean before the commit.

## Verification

```bash
cargo test -p fgos doc_locate_check_and_ticket_run
cargo clippy -p fgos --all-targets -- -D warnings
fgos coding test run --base <branch point>
```

For criterion 5 (row `p-frl6p3k3yq`), the lead also runs this and keeps its output in `reports/`:

```bash
git show main:plans/261230-1740-locate-marks-registered-units/reports/live-proof-270101-retro-rerun.md | grep -F 'Verdict: criterion 4 met.'
```

Pass: all green, the red output of step 3 is in `reports/`, and the live run of step 1 meets criteria 3 and 4.

## Rollback

Revert the phase commit. No production code, format or configuration changes.
