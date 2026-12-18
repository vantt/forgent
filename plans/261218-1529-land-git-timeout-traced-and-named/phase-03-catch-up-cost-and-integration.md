# Phase 3: The catch-up's cost follows the move, and integration

Capability: `code:implement`.

## Inputs

- `plan.md` of this plan: Facts, criteria 4, 6 and 7, Risks.
- `reports/trace-land-git-timeout.md` (phase 2): the argv that runs out of time and the reads that grow with the
  checkout. It decides what this phase changes.
- `docs/platform/git/spec.md` (the `catchUpMainCheckout` row, around line 123, and the lock table around 300).
- `packages/git/rust/src/land.rs`: `catch_up_once`, `land_gate`, `main_checkout_scan`,
  `scan_main_checkout_dirty`, `refresh_index`, `land_target_checkout`.
- `packages/git/rust/src/refs.rs`: `checkouts`, `classify_ref_attempt`, `ignored_checkout_collisions` (the earlier
  fix that already follows the move: the pattern to reuse).
- `packages/git/rust/src/inspect.rs`: `status` and `page` (each page re-runs the whole status).
- `packages/git/rust/tests/land_push_catch_up.rs` (the owning catch-up tests);
  `packages/git/rust/tests/non_repository_spawns_no_git.rs` (how a test counts Git spawns with a wrapper on `PATH`).

## Footprint

- `packages/git/rust/src/land.rs`
- `packages/git/rust/src/refs.rs`
- `packages/git/rust/src/inspect.rs`
- `packages/git/rust/src/driver.rs`
- `packages/git/rust/src/scoped_commit.rs`
- `packages/git/rust/tests/support/land.rs`
- `apps/fgos/src/wiring/backlog_checkpoint.rs`
- `apps/fgos/src/wiring/session_write_publish.rs`
- `apps/fgos/tests/git_recover_confirm_dead.rs`
- `apps/fgos/tests/windows_git_custody.rs`
- `packages/execution/engine/src/unit_run/git_port.rs`
- `packages/execution/node-addon/src/git/scoped_commit.rs`
- `packages/git/rust/tests/incidents.rs`
- `packages/git/rust/tests/land.rs`
- `packages/git/rust/tests/recovery_matrix.rs`
- `packages/git/rust/tests/scoped_commit_sync.rs`
- `packages/git/rust/tests/land_push_catch_up.rs`
- `docs/platform/git/spec.md`
- `docs/platform/land/spec.md`
- `changelog.d/261218-1529-land-git-timeout-traced-and-named.md`

## Steps

1. Merge phases 1 and 4 into the plan branch first (they are dependencies); this phase runs on the plan branch, and
   it keeps phase 4's own-chain settle and its tests as they are.
2. Run impact analysis on every function the trace names before editing it; warn in the phase result on HIGH or
   CRITICAL.
3. Change only the reads the trace names. Candidates read before the trace, to confirm or drop:
   - `checkouts` runs up to three times per catch-up, with per-worktree resolution and a `symbolic-ref` spawn each.
     Ask only what the catch-up needs (which checkout has the target branch, and is it the main checkout) from one
     `worktree list --porcelain` read; keep a `before`/after comparison only if `classify_ref_attempt` needs it.
   - The dirty check runs `status --untracked-files=all` over the whole main checkout. Limit it to pathspecs of the
     paths the move writes plus the declared footprint (the same move-sized rule as `ignored_checkout_collisions`),
     and compute the `dirty` flag for `Checkout::Pending` from tracked files only.
   - A status larger than one page re-runs Git per page: read it once and page in memory.
   Keep every refusal and its condition as it is (`main-checkout-dirty-overlap`, `foreign-target-checkout`,
   `main-head-changed`, `store-collision`, `not-fast-forward`).
4. Extend `packages/git/rust/tests/land_push_catch_up.rs`: a catch-up with several linked worktrees and many untracked
   entries makes the same number of Git spawns as one with none (count with a wrapper on `PATH`, as
   `non_repository_spawns_no_git.rs` does), and a dirty path outside the move still leaves the catch-up allowed while
   one inside it still refuses. Name each test by the behaviour.
5. Update `docs/platform/git/spec.md` (the catch-up row: what it reads, sized by the move) and
   `docs/platform/land/spec.md` (the refusal record names the land step and the Git command). Add the changelog
   fragment `changelog.d/261218-1529-land-git-timeout-traced-and-named.md` (`- Changed:` bullet).
6. If the trace names no proportional read to remove (the slow command is `fetch`, or one plumbing read slowed only by
   load), stop after step 5's docs for phase 1's change, and report it to the lead as a core deviation of criterion
   4; do not raise a deadline.
7. Integration: on the plan branch with phases 1, 3 and 4, run the affected tests, then hand the closing gate to the lead.

## Verify

- `cargo test -p fgos-git --test land_push_catch_up`
- `cargo test -p fgos-git`
- `fgos coding test run --base <branch point>` (the affected tests).
- The lead's closing gate: `fgos release check --worktree <plan-branch worktree>` shows no new red against the branch
  point.

Pass: all green; the existing catch-up tests pass unchanged.

## Rollback

Revert this phase's commit on the plan branch; phase 1's change stands alone. After land, revert the plan's merge
commit.
