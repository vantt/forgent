# Closing report

The change is on main at `a1e13e14ff`, landed with the owner's approval (`q-yauvljeewl`). The plan stays `running`
until the closing gate answers: `fgos release check` cannot run from a session that is not a head.

## Evidence for the acceptance criteria

- 1, 2, 4: `cargo test -p fgos-workflow --test all`, 94 passed after merging main.
- 3: `domains/coding/task-specs/investigate-cause.md` on main.
- 5: `grep -c bug domains/coding/workflows/plan.yaml` prints 0.
- 6: `core/skills/fgos-clarifying/SKILL.md` judges bug or feature and names `workType`.
- 7: `cargo test -p fgos --test backlog_add`, 28 passed.

## Tests on the landed tree

`fgos coding test run --base ec027d9058` in the main checkout: two Node tests failed, both from state only that
checkout holds, not from this change. The projection ledger under `.fgos/installation/projections/` is untracked and
dated 2026-12-18. The two post-cutoff naming violations are the untracked `plans/reports/agent-261216-linux-*.md`.

## Left open

- `reading_the_advance_status_never_makes_an_advance_see_the_lock_held` (`-p fgos-workflow --test case_state`) is
  flaky: it failed in 2 of 5 runs on the branch. The branch does not change that code. Not measured at the branch point.
- `coding/review` was opened by hand once; no real review has run through it.
- The new routes and `workType` act only after a release that carries them is activated.
- The plan footprint names `apps/fgos/src/wiring/backlog_door.rs`; the file changed was `backlog_host.rs`.
