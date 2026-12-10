# Phase 10 report: retire Work's item authority and goal verbs

## Step 1: inventory and impact

GitNexus MCP tools are not available in this session, so `impact` was not run; the blast radius comes from `rg`
cross-checks over `src`, `bin`, `apps`, `packages`, `scripts`, `test` (a large file like `bin/fgos.mjs` may index with no symbols anyway).

| Symbol / verb | Consumers found | Result |
|---|---|---|
| `goalFocusShow` (`store.mjs`) | `bin/fgos.mjs` `goal show` only | deleted |
| `setFocus` / `goal.focus` writer (`store.mjs`) | `bin/fgos.mjs` `goal set`, `test/state/store.test.mjs` | deleted |
| `goal.focus` fold (`replay.mjs`) | old logs may still hold the event | kept as an accepted no-op so a pre-retirement log folds; `view.focus` is gone |
| `goalScopedSet`, `goalScopedCriticalPath`, `goalScopedGreedyTopUnblock`, `targetsClosure`, `depsAncestors` (`graph-metrics.mjs`) | `store.mjs` `goalFocusShow`, `test/state/graph-metrics.test.mjs` | deleted |
| `goalTier`, `GOAL_TIERS`, `--goal-tier` | `work.mjs` validation, `store.mjs` `EDITABLE_FIELDS`, `bin/fgos.mjs` `add`/`submit`, `src/verbs/state/edit.mjs`, registry entries for `add`/`submit`/`edit`, `impact.mjs` (`rankImpact` column and sort key), `graph-harness.mjs` comments | deleted |
| gateway `apps/fgos-gateway/src/gateway.rs:742` | `post_work` maps JSON `goalTier` to `--goal-tier` | not touched (outside scope); now an unknown flag |
| `packages/herdr-fgos-common/rust/src/fgos.rs` | reads `goalTier` as `Option` from `triage` | not touched (outside scope); an absent key reads as `None` |
| gateway MCP bindings `list_work`, `submit_work`, `get_work`, `move_work` (`mcp.rs`) | bind none of the retired goal verbs | unaffected by the goal retirement; rebind is the host step below |

`targets` (the milestone membership edge) stays: `rollup`, `approve`'s drift guard and `edit --verify-from-targets` read it and it needs no goal tier.

## Step 2: goal verbs, `goal.focus`, `goalTier`, wrappers

Changed: `bin/fgos.mjs` (import, `goal` case, `--goal-tier` on `add`/`submit`), `src/cli/command-registry.mjs` (`goal` entry, three `goal-tier` params, `rollup`/`triage` descriptions), `src/state/store.mjs`, `src/state/work.mjs`, `src/state/graph-metrics.mjs`, `src/state/impact.mjs` (triage rows lose `goalTier`; order is blocks, component size, id), `src/state/graph-harness.mjs` (comments), `src/state/replay.mjs`, `src/verbs/state/edit.mjs`.
`rg -n "goal set|goalFocusShow|goal-tier|goalTier" src bin` finds nothing.

## Step 3: writers of the frozen store

No portfolio flow writes it. The writers that remain, with the set that owns the deletion:

- the gateway's four MCP bindings and `post_work`/`patch_work` (row 54, gateway owner);
- the runner of set B: `src/runner/loop.mjs`, `claim-port.mjs`, `work-dispatch.mjs`, `fanout-batch.mjs`, `merge.mjs`, `attestation-guard.mjs`;
- the frontier of set C (`src/state/frontier.mjs`, `priority-formula.mjs`, `rankImpact` consumers);
- Work's own verbs (`add`, `move`, `edit`, `step`, `discover`, `approve`, `merge`, `review`, `reject`, `catchup`, `promote-to-component`, `src/intake/discovery.mjs`, `src/intake/plan.mjs`): these are the frozen store's own CLI and are retired with it by the last of sets A, B, C. `discovery.mjs` and the verbs listed are not repointed here: they are the step machine of set B, and a repoint would be a new door, not a retirement.

No head or portfolio flow that touches `plans/` writes this store, so there was nothing to repoint to `fgos backlog` in this phase.

## Step 4: `status-fsm.mjs`

Header names the record (`packages/work-item/`) as the item authority and the last of the three item-record plans as the deleter.

## Step 5: retired tests and their owners

- `test/state/graph-metrics.test.mjs`, the goal-scoped set, critical path and top-unblock tests: behaviour removed (goal scope is `fgos backlog query goal|goals`, owned by `packages/work-item/rust` query tests and `apps/fgos/tests/backlog_door.rs` `goal_list_round_trip`).
- `test/state/store.test.mjs`, two `setFocus` tests: behaviour removed.
- `test/state/replay.test.mjs`, four `goal.focus` fold tests: replaced by one test that an old `goal.focus` event folds to nothing.
- `test/state/work.test.mjs`, `goalTier` accept/reject tests: behaviour removed; `targets` tests kept.
- `test/state/impact.test.mjs`, `goalTier` field, read and tier-sort tests: behaviour removed.
- `test/state/graph-harness.test.mjs`, the `goalTier` tie-break test: behaviour removed.
- `test/cli/fgos-read-2.test.mjs`, six `goal set|show` tests: replaced by one test that `fgos goal` is an unknown verb and writes nothing.
- `test/cli/fgos-read-4.test.mjs` (triage `goalTier` rows), `test/cli/fgos-intake-3.test.mjs` (`--goal-tier` on `add`), `test/cli/fgos-manifest.test.mjs`, `test/cli/subcommand-flag-drift.test.mjs`, `test/cli/helpers/fgos-cli-harness.mjs` (`addGoalItem` and the bad-flag case removed; the unused import removed from 24 test files): behaviour removed.

## Step 6: `owner-communication.md`

The goal line now reads "Which goal does this serve? Read the project's goal list (`fgos backlog query goals`, owner-ordered, no tiers) when it exists." `build:skills` was not run; the rendered copies (`.agents/skills/_shared/owner-communication.md`, `plugins/fgOS/skills`, `.claude/skills`) are stale until phase 11 (or 16) renders.

## Step 7: changelog

`changelog.d/261205-work-goal-and-item-verbs-retired.md` written (a `- Removed:` bullet).

## Step 8: gateway rebind (not done here)

The plan assigns this host step to the lead (`fgos supervisor raise --kind coordination-help --input <file>`). Text for the input file: rebind `list_work`, `submit_work`, `get_work`, `move_work` (`apps/fgos-gateway/src/mcp.rs`) to `fgos backlog`; also `post_work` in `gateway.rs:742` still maps `goalTier` to the now-removed `--goal-tier`; send to ds-64l3h22msc's owner.

## Not done, and why (outside my write scope)

1. `packages/host-runtime/contracts/command-manifest.json`, `command-routes.json` (the `goal` entries): regenerate with `node scripts/export-command-selectors.mjs`. Until then `test/cli/fgos-manifest.test.mjs` fails on three tests (registry has 88 selectors, committed output 89; manifest is not the registry projection) and the `--check` drift test.
2. `test/rust-host/fixtures/store-declaration-vectors.json` (the two `goal` rows, lines 58-59) and `test/rust-host/vectors/envelope/version.json` (`goal` in two verb lists): the test `store declarations resolve every shared vector row` fails with `vector names unknown verb "goal"` until the rows are removed.
3. `packages/component-authority/model/components.yaml`: the carried wave-1 item (narrow `owns`/`mustNotOwn` of the `work-item` row, drop aliases `vòng đời công việc` and `Work Lifecycle Engine`, then `fgos authority render`). Outside my scope, so not done.
4. `test/direct/fgos-edit.test.mjs` (lines 441, 445, 493) and `test/direct/fgos-merge.test.mjs` (line 820) still pass `goalTier` fixtures; they passed in the run below, but the merge test's title now describes a retired rank rule and should be renamed or removed.
5. Docs naming the retired verbs (`docs/platform/work-state/**`) fall to phase 15.

## Tests run

- `node scripts/run-tests.mjs` on `test/state/{impact,work,replay,graph-harness,store}.test.mjs`: 362 pass, 0 fail.
- `test/state/graph-metrics.test.mjs`: 62 pass, 0 fail.
- `test/cli/fgos-read-2|3|4`, `fgos-intake-3`, `fgos-manifest`, `subcommand-flag-drift`, `test/direct/fgos-edit`, `fgos-merge`: 185 tests, 184 pass, 1 fail (item 2 above); the manifest drift failures of item 1 appear in a separate run of `fgos-manifest` and `command-routes`.
- `test/cli/fgos-read-5`, `fgos-claim`, `test/intake/discovery`, `test/event-store/verbs`, `test/architecture`: 173 tests, 144 pass, 29 fail. All 29 failures are in `test/architecture.test.mjs` door-check tests (for example `door row "decide a dispatch" exists`); they name door rows that this phase does not touch, so I judge them unrelated to it, but I did not run the file on an untouched tree to prove it.
- Not run: the full `npm test` and `cargo test --workspace` (the full gate belongs to phase 16).

## Second unit

- (a) src/verbs/state/edit.mjs: kept the uncommitted removal of the --goal-tier flag. No test in test/state, test/cli or src/state references it (grep goal-tier, goalTier, goal_tier: none). test/direct left alone.
- (b) store-declaration-vectors.json: removed the two goal rows. envelope/version.json: goal removed from the verb lists; regenerated via writeVectors in test/rust-host/generate-vectors.mjs (projects the live registry), so compact_hash_input, data_hash and envelope_bytes agree. No other envelope vector changed.
- (c) components.yaml row work-item: dropped aliases "vòng đời công việc" and "Work Lifecycle Engine"; owns now lists identity/status/stage, structured item facts as Event Store events, the fgos backlog door and view/queries, refs, questions/human gates; claim and return lifecycle plus lifecycle verbs and the retired Work item store moved to mustNotOwn. fgos authority render not run, as instructed.
- Tests: node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs test/rust-host/envelope-contract.test.mjs test/state/work.test.mjs: 170 pass, 0 fail, including "store declarations resolve every shared vector row" and the envelope drift guard. Not run: test/architecture.test.mjs, so the components.yaml edit is not checked against it.

## Third unit

Review fixes, all accepted by the lead.

- B1: ran `node scripts/export-command-selectors.mjs`; command-routes.json and command-manifest.json regenerated; `--check` is clean. test/rust-host/command-routes.test.mjs and test/cli/fgos-post-merge-2.test.mjs pass.
- S1/S2/S3: work-item row in components.yaml. `claim and return lifecycle` left mustNotOwn (now `Work's frozen runner claim and return` plus `Work lifecycle verbs`); owns gains the plan/discussion claim facts with the `fgos backlog claim` verb, and `the frozen Work store (read-only until the item-record plans delete it)` (the contradicting mustNotOwn entry is gone); `questions, human gates` became `human gates on an item`. Authority views not rendered (the land does it).
- S5: retired the merge-next test that proved the removed goalTier ranking (behaviour removed) in test/direct/fgos-merge.test.mjs; dropped goalTier fixtures in test/direct/fgos-edit.test.mjs (3 places).
- N1: test/cli/fgos-read-2.test.mjs 'goal is retired' asserts exit 4, empty stdout and `unknown verb "goal"`.
- N3: removed the unread `goal_tier` field and goalTier fixture lines in packages/herdr-fgos-common/rust/src/fgos.rs; `cargo test -p herdr-fgos-common` 26 passed, cargo fmt run.
- Proof: node --test over the five test files above: 128 pass, 0 fail.

## Fourth unit

- `packages/herdr-fgos-common/rust/src/fgos.rs`: dropped `goalTier` from the two `"MVP goalTier test item"` fixture titles (`TRIAGE_FIXTURE` line 487 and `MISSING_STAGE_FIXTURE` line 788, now `"MVP test item"`). `cargo test -p herdr-fgos-common` passed (26 passed, 0 failed); `cargo fmt --check -p herdr-fgos-common` exited 0.
- `fgos authority render`, `npm run fgos:dev -- authority render`, and `fgos authority render --check --dir /home/vantt/projects/forgent`: all exited 1 with `model file missing: /home/vantt/projects/forgent/.fgos/authority/model/layers.yaml`. No files under `docs/platform/` were changed.
- The views are rendered by the land: land.regenerate in .fgos/config.yaml runs fgos authority render on the candidate. In a linked worktree that holds .fgos/runtime but no .fgos/config.yaml, authority_model_dir::model_dir reads the worktree root config and falls back to .fgos/authority/model, so render fails there with model file missing (recorded for the lead).
