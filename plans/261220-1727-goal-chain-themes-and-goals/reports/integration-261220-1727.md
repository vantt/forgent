# Integration: goal chain, themes and goals

Checked on a clean worktree of `origin/main` at `b4d0002555` (goal-chain phases 01 to 04 landed: `37e31dd874`, `943e6f33ff`, `9d9984460a`, plus phase 03 `ea39b08414`).

| Criterion | Evidence |
|---|---|
| 1 | `fgos coding authority locate "strategic themes, vision and mission"` returns `project-direction` first; `fgos coding authority render --check` answers `"drift": []`; `docs/platform/project-direction/spec.md` exists. |
| 2 | `fgos convention path --kind strategic-themes --slug x` answers `plans/strategic-themes.md`; `plans/standing-orders.md` line 5 points to it and no longer states the order. |
| 3 | `cargo test -p fgos-work-item`: 139 passed; `cargo test -p fgos --test backlog_door`: 33 passed. The `strategic-theme-unknown` and `not-a-goal` refusals and the `query goals` theme grouping are in the work-item crate's own tests. |
| 4 | Same two runs cover `--goal`, `--goal ""` and the `not-a-goal` refusal; the ordering under a goal is the unchanged `packages/supervision/rust/tests/pull_order.rs`. |
| 5 | `reports/backlog-review-261220-1727.md`: 487 open rows, 11 candidate goals, all 26 rows of goal 1, and the review wrote no event (phase 03). |
| 7 | Phase 04 renamed the platform packaging vision document to `roadmap.md` and repointed links; the host-step part is named debt below. |

I did not run `backlog set --goal` or `--strategic-theme` against the real store: that writes real events, and the owning tests above prove the same behaviour.

## Closing gate

`fgos coding verify --base origin/main`: plan-contract, authority, fmt and citations passed. The test step failed on one target, `fgos-execution-engine`, in `an_assignment_that_writes_lends_the_supervisor_its_attempt_lock_and_cwd_lease_as_descriptors_3_and_4` (Held, expected Free). This plan changes nothing in that crate; the test passes run alone on a clean main and fails in full runs on main, so it is trunk red, now owned by row `p-j6viqliokf`. The release check was not run (owner order: no `fgos release check`); `noNewRed` is therefore the verify comparison above, not that report.

## Named debt

- **p-e6l64hhbvn** (criterion 6, `[core][live-proof: secretary]`): on an activated release carrying phase 02, record goal 1 "vòng đời seat và account ổn định" (strategic theme GB) with its 26 rows carrying `goal` and a `ceiling`, and confirm `fgos backlog query goal <id>` lists all 26.
- **p-rmyasec76q** (criterion 7, `[debt-ok]`, secretary host step): close stale row `p-7fdjwopmmw` and correct step 3 of the 2026-12-04 12:20 order in the owner's words.
