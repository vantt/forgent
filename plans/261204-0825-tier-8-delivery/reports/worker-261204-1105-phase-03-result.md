# Phase 3 result: the land door closes only what is done and deletes what it merged

Status: DONE_WITH_CONCERNS

## What changed

`packages/supervision/rust/src/land.rs`
- `close_cited_items_in`: a plan's source row is left untouched when the plan lists its id under a frontmatter
  `keepOpen:` list. Rows not listed close as before. The marker is on the plan, so no row is rewritten and no new
  closing-report format is needed.
- New `Lander::delete_merged_branch`, called after `clean_landed_worktree` in `land_branch`, and a thin public
  `delete_merged_branch(ports, config, branch, target, outcome)`. It deletes the landed branch through the existing
  Git door `GitDriver::delete_ref` (nothing added to `packages/git`) only when the branch tip is the merge base with
  the target, which means every commit is on the target. Otherwise, or if the door refuses, it reports.
- `LandOutcome` gains `branch_deleted` (`"<branch> at <tip>"`, the tip needed to recreate it) and `branch_kept`
  (`"<branch> kept: <reason>"`). Neither fails a delivered land.

`packages/supervision/rust/tests/land.rs`
- `a_plan_close_leaves_a_source_row_the_plan_lists_under_keep_open_untouched` (owns step 1).
- `a_branch_land_deletes_a_fully_merged_branch_and_reports_one_with_commits_not_on_the_target` (owns step 2, both
  cases). The unmerged case calls the public wrapper on a branch the target lacks, since a branch land itself always
  merges the branch.
- The existing `LandOutcome` literal in the tests gained the two new fields.

## Verify

- `cargo test -p fgos-supervision --test land`: 111 passed, 0 failed.
- `cargo check -p fgos`: builds (it only reads `LandOutcome` fields).
- `cargo fmt -p fgos-supervision` run; it touched only the two files above.
- `cargo clippy -p fgos-supervision --all-targets -- -D warnings` stops in `fgos-git` (dead `trusted_root`,
  collapsible `if` at `driver.rs:327`, redundant closure at `publication.rs:346`), before reaching supervision. That is
  the clippy phase's work; I did not touch it.

## Left open

- `apps/fgos/src/wiring/supervision.rs` (outside this write scope) does not print `branch_deleted` / `branch_kept`, so
  a lead sees the deletion only through the outcome fields until a wiring change shows them. The log of the deleted
  tip is those fields.
- `scripts/plan-contract-check.mjs` may not know the `keepOpen` key; phase 4 or 11 should check it does not reject it.
- Until a release carrying this is activated, this plan's own close uses the old behaviour, as the plan's Risks say.
