# Closing report: work-layer-lost-guards

Branch `plan/work-layer-lost-guards`, rebased on `origin/main` `17a0e3f4ff`. Plan status stays `draft`: no head here
sets it, claims it or lands it.

## Commits

| phase | commit | what |
|---|---|---|
| plan | `e8c28e056b` | plan.md and four phase files |
| 1 | `bedc7d2a55` | worker-discovered work captured at settle again (RUL45) |
| 2 | `1e012e5cb1` | a review or validate verdict without its evidence shape is no receipt (RUL-WF-43) |
| 3 | `281bdad727` | a validation pinned to the plan.md it judged (RUL-WF-44) |
| 4 | this commit | changelog fragment, regenerated census, door-schema path list, propose fixture report, citation gloss, this report |

## Acceptance criteria

| AC | mark | evidence |
|---|---|---|
| 1 | core | `cargo test -p fgos-execution --test all discovered`: 3 passed |
| 2 | core | `cargo test -p fgos-execution-engine --test settlement discovered`: 1 passed (37 in the file) |
| 3 | core | `cargo test -p fgos --test backlog_add discovered`: 1 passed (22 in the file) |
| 4 | core | `cargo test -p fgos-execution --test all evidence`: 3 passed |
| 5 | core | `cargo test -p fgos-workflow --test admission evidence`: 1 passed |
| 6 | core | `cargo test -p fgos-workflow --test admission plan_md`: 1 passed |
| 7 | core | CTR003 (`packages/component-authority/model/contracts.yaml`), RUL45 (`docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`), RUL-WF-43, RUL-WF-44 and the decision-history entry (`docs/platform/workflow/spec.md`) |
| 8 | core | see Gate below |
| 9 | debt-ok | named debt below |

## Gate

Measured on the rebased branch (base `b280e374e1`), 2026-12-17:

- `cargo fmt --all -- --check`: clean. `cargo clippy --locked --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast`: 6329 passed, 2 failed. Both are
  `fgos-run-supervisor` `supervise_terminal_fake_herdr::*` timing tests (a package this plan does not touch); rerun
  alone they pass (13 passed): a load flake.
- `npm test`: 1598 tests, 1593 passed, 2 skipped, 3 failed:
  - `test/cli/fgos-workflow-propose.test.mjs` (the propose lines are admitted end to end) failed because of phase 2:
    its fake worker's thin report no longer validates the plan, so the implementation lines were refused
    `entry-milestone-unmet`. The fixture worker's report now carries the reality-gate lines (the behaviour change is
    intended; the test still proves the same admission).
  - `test/scripts/check-decision-citation-drift.test.mjs`: a bare `RUL45` in the new workflow decision-history entry;
    glossed.
  - `test/distribution/native-addon.test.mjs` (`UNKNOWN: unknown error, write`): the known addon write flake.
  - The three files rerun through `node scripts/run-tests.mjs`: 11 passed, 0 failed (citation drift: 26 passed).
- `npm run fgos:dev -- coding authority check --diff origin/main`: ok, 0 new violations, 0 problems.
- Generated files regenerated (`cargo fmt`, `npm run build:skills`, census, `fgos coding authority render`); only the
  census changed.
- After a second rebase onto `17a0e3f4ff` (coding pack phases 11-13): fmt and workspace clippy clean; census
  regenerated; authority check ok; `cargo test` of `fgos`, `fgos-workflow`, `fgos-execution`, `fgos-execution-engine`,
  `fgos-supervision`, `fgos-work-item`: 2384 passed, 2 failed (`mailbox_body` a_body_is_read_..., engine
  `an_assignment_that_writes_lends_the_supervisor_...`), both pass alone (load flakes); the propose and citation-drift
  npm tests: 28 passed.

## Deviations from the plan

- Phase 1 touched files the plan's first footprint did not list, all added to it: `apps/fgos/src/main.rs` (the add
  environment is now built once, `backlog_host::add_env`, shared by `fgos backlog add` and the discovered-work port),
  `packages/supervision/rust/src/plan_guard.rs` (`string_list` made public to read a plan's `source:`), and the
  assignment vectors `packages/execution/contracts/assignment/brief.json` and `prompt.json` (the claim instructions
  gained one line naming the `fgos-discovered` channel).
- Phase 2 added `record_facts::unit_plan_at` (the Unit record's plan dir and worktree): a read-only activity's
  reservation has no worktree, so the plan is read in the Unit run's worktree.
- Phase 3 also touched `packages/workflow/rust/src/inherit.rs`, so a case that inherits a pinned milestone keeps its
  pin.
- `apps/fgos/tests/backlog_door_schema.rs` lists `add_row` on the add door's path (the body of `add_backlog_row`
  moved there in phase 1); the fix is in the phase 4 commit, so the phase 1 commit alone fails that one test.
- A discovered row's source item is the run's `workId` when it names an item, else the single `source:` row of the
  Unit's plan; case-engine runs rarely carry a work id. A run with neither records nothing (a warning on stderr).
- The capture is not gated by a workflow's declared `output: [{ items: discoveredFrom }]`: every settled attempt
  reads its blocks, as the Node runner did.
- The new refusal `discovered-already-captured` is reachable only from the in-process port (the CLI input has no
  `discoveredFrom`), so it is not listed in `packages/work-item/contracts/backlog-door.v1.json`.

## Named debt

- AC 9: `domains/coding/workflows/deliver.yaml` still lists `review-cites-diff-and-verify` under `unenforced`. It is
  enforced now (RUL-WF-43); the row belongs to the coding pack, which a parallel plan (261215-1327) edits, so it is
  left for that owner. The secretary is asked to open the row.
- A review's diff and verify refs are checked for shape only, never resolved against the item's branch (plan
  non-goal; the old `isResolvableDiffRef` needs an item-to-branch link the record does not keep).
- No backlog row carries these three ideas; `source` cites `p-xz3rns7o52`. The secretary may open a dedicated row.

## Host steps (not run here)

| step | argv | executor |
|---|---|---|
| overlap check before ready | `fgos resource-check --plan plans/261217-0805-work-layer-lost-guards` | planner |
| closing gate | `fgos release check --worktree /home/vantt/projects/forgent-worktrees/wlg` | lead |
| land | `fgos land plan/work-layer-lost-guards` | lead |

## Owner decisions

None open.
