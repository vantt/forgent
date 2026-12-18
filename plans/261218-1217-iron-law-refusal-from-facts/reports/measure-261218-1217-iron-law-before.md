# Iron Law at the land: the measure before the change

Measured 2026-12-18 on `main` at `c0d3ec1f4f`, by the planner of row p-mi3rofswm7.

## Method

- Window: every first-parent commit of `main` since `956461cba6` (2026-12-15, "the land door asks merge consent and
  the Iron Law at the trunk"), the commit that put the Iron Law into `fgos land`. 204 commits.
- A commit "meets the Iron Law" when its diff against its first parent changes a path of the `iron-law` class of
  `.fgos/config.yaml` (`packages/execution/rust/src/**`, `packages/execution/engine/src/**`,
  `apps/fgos/src/main.rs`, `apps/fgos/src/wiring/backlog_door.rs`, work-item `transition.rs` and `stage.rs`,
  workflow `classify.rs` and `catalog.rs`, distribution `bin_cache.rs`).
- "Carries a test" means the same diff changes a file under `tests/` or `test/`, or a `*_test(s).rs` file, of the same
  crate (`packages/<name>` or `apps/<name>`) as the Iron Law path.
- Refusals: the land prints `iron-law-unacknowledged` on stderr only; nothing records it. Searched every agent
  transcript under `.fgos/assignments` and `.fgos/runtime` for the refusal code and for the acknowledge line.

## Result

| Measure | Value |
|---|---|
| First-parent commits since the land gained the Iron Law | 204 |
| Of those, meeting the Iron Law | 19 (9.3 percent): 12 linear commits and 7 plan-branch merges |
| Linear commits meeting it that carry a test of the same crate | 10 of 12 |
| Linear commits meeting it with no such test | 2: `a28880fe14` (docs commit; one `apps/fgos/src/main.rs` line), `0cf26a074a` (a refactor whose test is in `packages/git`, the crate the call moved to) |
| Plan-branch merges meeting it that carry a test of the same crate | 7 of 7 |
| Transcripts holding the refusal code | 1 file; the acknowledge line in none |

A second count by the session that filed the row (non-merge commits since 2026-12-08, 1300 commits) found 74 (5.7
percent) meeting the class, 68 of them (92 percent) carrying some test file in the same commit.

## What it says

- The refusal meets about one land in ten, all in the execution crates and the host's composition root.
- The evidence it names, a failing test first, is never read: the flag is the caller's word, and the land records
  neither the refusal nor the acknowledgement, so how often it fired cannot be counted after the fact.
- Where a test is missing, the commit is a doc line or a move to another crate: the two cases a "test in the diff"
  rule would refuse with no gain.
- What protects these paths today is elsewhere: the class is `risk: high`, so merge consent asks (and plan
  261218-1049-merge-consent-plan-footprint grants inside an admitted footprint), and the closing gate
  (`fgos release check --worktree`) proves no new red against the branch point with the affected tests.
