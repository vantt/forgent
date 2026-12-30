# Criteria, checked again on the tree that rehearsal stage 1 tests

Phase 16, step 5, after round 2. Commit `a4cc901b24` (tree `fe2197ccd7`, the same tree as `b2674cfb55`), merge base `0ae9924f8b`.
Source: the log of ticket `c-100704-1798559616213`, `fgos coding verify --base main` on the host, 2026-12-30: `passed: true`, all five
checks exit 0. 7,600 Rust test lines ok, 0 failed, 31 ignored; Node 1,014 tests, 1,013 pass, 0 fail, 1 skipped. The lines
`not ok 1 - alpha` and `not ok 2 - beta` in the log are fixture output (row `p-ytwruswjbk`).

- **1 to 6, 9 to 35:** every test named in `phase-16-261227-2300-criteria.md` (plan branch) is `ok` in this log, with one name changed.
  Criterion 27 is now proven by `an_ended_entry_leaves_the_view_after_the_keep_time_and_a_late_report_reopens_nothing` in `ledger.rs`,
  `ok`; round 2 replaced the old name, since ended ids are now forgotten.
- **7:** the Placement section (1.2) of the supervision spec has not changed since its review. Section 1.5 changed with round 2; its last
  wording passed a reviewer and a red-team reader (`unit-run-1798534920768-2638b8ae`).
- **8:** live, open by design; follow-up in the closing report.

The last unit, `unit-run-1798539848396-28d8f5ad`, settled `verdict-inconclusive`. Both its readers passed the diff. Its own verify stopped on a
missing field `intent` in a test, and four two-machine tests cannot run in a sandbox. On the host the whole tree compiles and
`allocator_two_machines` is 18 of 18.

Left open, not ours: `docs/how-to/install-fgos-in-a-project-and-use-doctor.md` line 323 and `docs/platform/work-state/spec.md` still name
`fgos events migrate`; main has the same text.

Not checked: real data, two real hosts, a real activation. That is phase 17. Main was 213 commits ahead of the branch on 2026-12-30, so
the branch is merged and verified again before the land.

## At the next merge of main

Asked by the supervisor on 2026-12-30, optional: run the whole `land.regenerate.run` command inside one confined unit (`fgos run --writes`, in
this plan's own worktree), as the live proof of row `p-dra7cdpg2c`. Report the unit run id, any refusal, and `git status` right after.
