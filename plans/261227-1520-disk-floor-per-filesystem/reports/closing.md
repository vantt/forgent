# Closing

Landed on main with the store branch. The landing verify passed on tree d01cc4d39d228214262398f412e555b8a4d90d0d (2026-12-27T18:45:36Z) and covers the test suites the criteria name. Release activated on this machine 2026-12-28T01:53Z. No independent reviewer read this plan or its diff.

- Criteria 1-3 and 5: passed.
- Criterion 1: the proof is `the_trim_floor_is_crossed_when_only_the_worktrees_filesystem_is_under_it`; the filter `disk_floor` written in the plan does not select it.
- Criterion 4: one match remains, a test fixture in `apps/fgos/tests/supervision_verbs.rs`; no product code names the path.
- Not checked: two real filesystems, Windows, macOS.
