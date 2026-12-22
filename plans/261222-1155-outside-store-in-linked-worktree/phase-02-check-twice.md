# Phase 2: Check twice in a stripped worktree (p-arszphqjdi)

The row's code defect is already fixed on main by `ee9ee6893e` (see plan findings). This phase adds the one wiring proof the Done-when names: a context-engine check run twice in a stripped linked worktree counts the rules main counts both times. The test is `a_check_run_twice_in_a_stripped_linked_worktree_counts_the_rules_main_counts_both_times`; it passes before and after phase 1 because the context engine does not read the model directory, so it guards the property rather than a fix.

## Verify

`cargo test -p fgos --test all context_engine`.

## Rollback

Revert the commit.
