# Closing report: workflow chaining by declared artifacts

Plan status stays `draft` on purpose (the run was told never to set `ready`, claim or land). The main session lands.

## Commits (branch `plan/workflow-chaining-impl`, base `origin/main` 8303b6c74b)

| Phase | Commit | What |
|---|---|---|
| refresh | `fb6ca16239` | plan refreshed on main after land point 2 |
| 1 | `a6f3990e8a` | a definition declares `input`, `output`, `runner` and workType `variants` |
| 2 | (earlier) | `reports/harvest-work-layer.md` (owner chose A) |
| 3 | `fae0abbcc7` | six short coding workflows; `feature.yaml`/`bugfix.yaml` retired; propose defaults to `coding/deliver` |
| 4 | `da2fc2e370` | the route table `workflowFor`, read and checked by the kernel |
| 5 | `b1b2f6d786` | the seam picks an item's next workflow, stopping at its ceiling |
| 6 | `1af340832f`, `a8de26bed2` | cut 1: planner and lead hand-offs through the seam; `sources::Discussions` deleted; admission starts no lead; the skill-text pin follows |
| 7 | `df5e2c04cd`, `7cb0f6788c` | specs, decision history, runner row, reading map; the authority locate proof uses a live runner alias |
| 8 | this report and `reports/integration.md` | |

Push: the branch was pushed once after phase 3; the later rebase onto a newer main made it diverge, and force-push is
not allowed, so the rebased branch is pushed as **`plan/workflow-chaining-impl-r2`**. The old remote branch
`plan/workflow-chaining-impl` holds only superseded copies of the refresh, phase 1 and phase 3 and can be deleted.

## Deviations from the plan (decided and recorded, not asked)

1. `coding/deliver` is the full conductor guide (judge, validate, implement, integrate, all `must` rows), not a thin
   execute hop: `fgos workflow propose` needs a judge, a validate and an implement activity in one guide.
2. `input` carries a required root `stage`, so the seam's ceiling check reads it instead of inferring it.
3. A `case` runner hop gives a judgement record, not a capability need: `fgos run --case <item>` would name a case
   that does not exist yet.
4. The seam is fed only the two cut-1 hand-offs (ready plans; settled discussions no plan names). Bare items, open
   discussions and done plans are set C's pull.
5. The item to artifact link is not on the work-item record; the wiring joins through the `source:` backlog ids of
   plans and discussions.
6. "Stopped at ceiling" shows on the seam's answer (`stoppedAtCeiling` in `fgos workflow records`), not in the
   work-item display. See owner decision 1.
7. Variant routes use the same row normaliser as base decision rows; no "route is a declared activity" check (base
   rows have none either).
8. Seam role records are keyed for continuity: the planner on step `plan` (the retired source's key, so round caps
   keep counting) and the lead on step `lead`, waiting on the event `admission`.
9. Found and fixed on the way: the keeper's resource check refused every start (`lane-snapshot-empty`) on a machine
   where no worker had yet taken a lane; it had hidden keeper lead restarts in the scene test.
10. `fgos release check --worktree` could not run: it is a lead-only verb from a head session. Its four recipe checks
    were run by hand (`reports/integration.md`).

## Owner decision

**1. Where "stopped at ceiling" is shown (AC4 [core]).**
- What is happening: AC4 asks for a display case in `packages/work-item/rust/tests/`. The run shows the stop on the
  seam's answer (`fgos workflow records` → `stoppedAtCeiling`), proven in `packages/workflow/rust/tests/projection.rs`.
- Cause: the work-item record cannot tell "stopped at the ceiling" from "working at the ceiling stage"; only the seam,
  which knows the route table, can. Putting it in the work-item render means the work-item crate reads routes, and
  that read path is being changed by the parallel plan `261216-2346-work-item-leftovers-after-harden`.
- Options:
  - A (recommended, default): accept the seam answer as the display and amend AC4's check to `projection.rs`. Cost:
    none; `fgos backlog show` does not show it.
  - B: add a "stopped at ceiling" field to `fgos backlog show` after the parallel plan lands. Cost: one more phase
    touching the work-item read path; a work-item to workflow dependency to check against the authority model.
- Scope: AC4 of this plan only.

## Named debt

None, if decision 1 is A.

## Owner ideas from the harvest (not built, RUL104)

From `reports/harvest-work-layer.md`, "Ideas for the owner":
1. Capture worker-discovered work again (RUL45, `fgos-discovered` blocks): no code reads them now, while CTR003 and
   the untrusted-input rule still describe the channel. If not built, those two texts should be corrected.
2. A mechanical evidence check on review-item and validate-plan claims (the deleted `operation-choice` checks).
3. Pin a validate-plan verdict to the `plan.md` digest it judged.

## Frictions

- `fgos release check --worktree` is refused outside a lead head session, so a plan run by a plain session cannot
  run its own closing gate.
- "Rebase at each phase boundary" plus "push after each green phase" plus "never force-push" cannot all hold once
  the branch is pushed; a new branch name was the way out.
- `npm run build:skills` without `CARGO_TARGET_DIR` exported built an older tree and failed with compile errors that
  named code this branch had added.

## Cleanup

- `/home/vantt/projects/forgent-worktrees/wfc-test`: detached test worktree of this run, removed at close.
- `/home/vantt/projects/forgent-worktrees/wfc-replan`: this worktree, holds the branch; kept for the land.

## Final suites (on `7cb0f6788c`)

- `cargo test --workspace --no-fail-fast`: 6253 passed, 2 failed. `apps/fgos/tests/authority.rs`
  `locate_resolves_old_component_ids_to_successors_and_returns_all_four_layerings` was mine (it resolved
  `work-driver`); fixed in `7cb0f6788c`, passes. `wiring::mailbox_body::tests::a_body_is_read_from_the_senders_mirror_and_a_missing_ref_or_blob_is_expired`
  (`git-driver-io: No such file or directory`) passes alone (5/5) and is outside this diff: load.
- `npm test`: 1596 tests, 1592 pass, 2 fail. `test/distribution/native-addon.test.mjs` failed on a write error
  under load and passes alone (9/9). `test/scripts/convention-conformance.test.mjs` "no blocking convention
  violation": 2 post-cutoff naming violations; the main checkout's `fgos convention check --all` lists the same 91
  paths as this branch, none of them touched here: trunk red, not this plan's. It needs an owner on the trunk-red row.
- Affected runs: after phase 5, one red (the mutation census, regenerated in phase 6) and the known flake
  `test_supervisor_cancellation_path`; after phase 6, one red (the skill pin, fixed).
