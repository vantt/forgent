# Head target budget

## Before (this machine, measured 2026-12-08, read-only `du`)

`<worktrees>/targets` holds no `head-<key>` directory on this machine: its only entry is `group1-cargo` (2.4 GiB),
the build directory of this implementation run, which is not a head directory and is not covered by the budget.
`fgos worktree targets --json` was not run here (host step, supervisor); the landing machine records its own
head sizes before and after the first real trim.

## After

Proof by fixture: `a_head_target_is_listed_kept_by_reap_and_trimmed_to_its_own_budget_unless_a_process_uses_it`
(`packages/distribution/rust/tests/targets.rs`). A head directory of 301 bytes with a 250-byte budget is trimmed to
201 bytes by removing its oldest output (1 entry); the same directory with a process using it stays at 301 bytes;
`reap` answers `kept: head-target` for it.

## Budget fit

Default `cleanup.headTargetBudgetGb` is 15 (Q1 default). Head directories join the same proportional clamp as the
land, release and seat targets: with every present head counted, the sum of budgets plus `cleanup.diskFreeFloorGb`
is shrunk in proportion to the disk total when it does not fit (`effective_budgets`).
