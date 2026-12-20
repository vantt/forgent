# Closing report: orchestration reacts faster

Closed 2026-12-20. Phases 01 to 08 are on main (`882974c32f`, `4a90ed9255`, `ac9c471ae5`, `f9ff3b06b9`, `3551b51b0f`, `d88d74926d`, `3c2d65dad0`, `500d177c4e`); phase 09 is this report, `checks.md` and the supervision spec entry.

## Evidence

| Criterion | Evidence |
|---|---|
| 1-5, 7-10 | Each phase's own tests, run in that phase's verify; owning tests are named in each phase commit. |
| 11 | Phase 08 (`500d177c4e`, `f530a3a10c`): the four read verbs on `claude-cli-bwrap` and `review-due: start-review`, per the owner's answer A to q-47nia23qni. |
| 14 | `reports/checks.md`. |
| Health of main | The affected-test run over today's landings failed two supervisor timing tests under load; each passed twice alone on a clean `origin/main` (`ea39b08414`). fmt and the census were clean. |

Deviation, criterion 9: a `supervisor-wake-failed` row cannot name the error, because Observe has no `latest:<attr>` aggregate. Opened as row `p-imjrhho52c`.

## Named debt

- **p-5qreqhts4k**: who opens a case-run hop (criterion 6, `[debt-ok]`).
- **p-hiuuaescu3, p-cl3rqf4sdb** (criterion 12, `[core][live-proof: supervisor]`): one watcher-started periodic review must settle on the claude seat on an activated release carrying this plan. Rollback of the setting: `fgos watcher tune actions.review-due=none`.
- **p-7km3tedgez, p-mxd3twqmkt, p-5lzbe67n7y** (criterion 13, `[core][live-proof: supervisor]`): one day of watcher ticks on that release, every error row naming its problem and no `keeper-failed` `sender-share-full`.
- Open question for the owner, from phase 08: `fgos watcher tune` has no `--dir`, so the phase's step 3 was done by hand in a worktree. Either `tune` gets `--dir` or the phase text says hand-edit.
