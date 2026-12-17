# Integration: workflow chaining by declared artifacts

Integrated tree: branch `plan/workflow-chaining-impl` (pushed as `plan/workflow-chaining-impl-r2`, see the closing
report), all phases rebased on `origin/main` 8303b6c74b. Branch point for "no new red": `origin/main`.

## Acceptance criteria

| # | Check | Result |
|---|---|---|
| 1 [core] | `cargo test -p fgos-workflow --test definition --test proposer` | definition 25 passed, proposer 9 passed |
| 1 | `ls domains/coding/workflows/` | `cleanup.yaml deliver.yaml discover.yaml plan.yaml retro.yaml shape.yaml` |
| 1 | `rg -n "coding/(feature\|bugfix)" domains core packages/workflow/rust apps/fgos/src packages/host-runtime/contracts` | nothing (recorded vectors under `packages/workflow/contracts/` keep the old ids, as allowed) |
| 2 [core] | definition route-table cases (`the_shipped_coding_route_table_loads_and_a_bug_row_wins_over_the_any_row`, `a_route_row_without_a_reason_or_to_an_undeclared_workflow_is_refused_when_the_table_loads`); `node scripts/build-domain-registry.mjs --check` | pass; rc 0 |
| 3 [core] | `cargo test -p fgos-supervision`; `cargo test -p fgos --test supervision_verbs` | all pass (118 + 71 wake + 50 + 44 + 16 + 5; supervision_verbs 51 passed) |
| 3 | `rg -n "struct Discussions\|sources::Discussions\|start\(\"lead\"" packages/supervision apps/fgos/src`; `rg -n "discussions" core/config-standard/watcher.yaml` | nothing; nothing |
| 4 [core] | ceiling cases in `packages/workflow/rust/tests/projection.rs` (`mod seam`) | pass (13). The display is on the seam's answer (`stoppedAtCeiling` in `fgos workflow records`), not in `packages/work-item/rust/tests/`: see the closing report, owner decision 1 |
| 5 [core] | every row of `reports/harvest-work-layer.md` has a disposition and evidence; carry rows written in phase 3 | yes (51 rows: 29 present, 7 carry, 3 carry + idea, 1 idea, 11 dropped; carries landed in phase 3 files `discover.yaml`, `plan.yaml`, `deliver.yaml`) |
| 6 [core] | own tests + `node scripts/test-affected.mjs run --base origin/main`; `fgos release check --worktree` | affected run after phase 6: 1 red, mine, fixed (skill pin); release check not runnable from this session (lead-only verb, needs a head session); its four checks were run by hand, below |

## Release recipe checks, run by hand

`fgos release check` is granted to a lead in a head session only; this run is not one. Its recipe's checks
(`.fgos/config.yaml` `release.checks`) were run directly in this worktree:

| Check | Result |
|---|---|
| `node scripts/test-affected.mjs run` (node and rust), base `origin/main` | after phase 6: Node 985 tests, 983 pass, 1 fail (`fgos-supervisor-idle-lead` skill pin, fixed in the next commit, 4/4 pass alone); Rust: one known flake `test_supervisor_cancellation_path` |
| `fgos authority check --all` | 21 violations, all in files this plan did not touch; main checkout shows the same 21 |
| `cargo fmt --all --check` | clean |

## Full suites

`cargo test --workspace`: 6253 passed, 2 failed (one mine, fixed; one load, passes alone). `npm test`: 1596 tests,
1592 pass, 2 fail (one load, passes alone; one trunk red, the convention conformance post-cutoff pair, same on main).
Details in the closing report.
