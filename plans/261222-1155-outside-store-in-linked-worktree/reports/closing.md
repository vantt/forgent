# Closing report

- p-aho4qjp3fl: reproduced in a worktree made by `fgos worktree create` (chain dropped 9 lines of AGENTS.md); fixed by `StoreHome.outside_root` + host `held_store_root`. Proof in a clean clone of the branch with a stripped linked worktree: `npm run build:skills` and `fgos coding authority render` leave AGENTS.md byte-equal (`cmp`). Test `compile_in_a_stripped_linked_worktree_carries_the_outside_units_its_main_checkout_holds` fails without the change.
- p-arszphqjdi: code defect already fixed by `ee9ee6893e`; added `a_check_run_twice_in_a_stripped_linked_worktree_counts_the_rules_main_counts_both_times` (passes before and after phase 1).
- Tests: fgos-agent-context-engine 134 passed; fgos `--test all context_engine` 9 passed; `portfolio` 38 passed; fmt and git-one-door census clean.
- Caveat: a stripped worktree reads the main checkout's working-tree held store (dirty state included), as the model directory already does.
