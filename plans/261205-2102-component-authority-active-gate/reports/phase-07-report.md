# Phase 7 report: the land gate is on, true values, Node twins deleted

Status: done. Worktree branch `component-authority-active-gate/p07`.

## Changes

1. `.fgos/config.yaml` `land.gates`: one entry after the plan contract check, `npm run fgos:dev -- authority check --diff {base}`
   (working-tree host; the activated binary lacks the verb, same form as the release recipe), `when`: `src/**`, `bin/**`,
   `packages/**` (covers `packages/component-authority/model/**`), `apps/**`, `domains/**`; `@fgos:why` names D1 and q-ibpo55wijp.
   `fgos config check` gives the same findings with and without the entry (the `config-doc-drift` fail on `land.gates` is
   already there on the base); `cargo test -p fgos-config` passes. The file was skip-worktree and absent here; it is now a
   normal tracked file in the commit.
2. Held files: the data holds 26 held lines, not 34 (the measure report's count is older; 8 of its files had lost their lines
   before this phase). All 26 reasons no longer name q-rvwbfgqkyh and say only what the file does; the model has no line
   naming it. Values (`git grep q-rvwbfgqkyh packages/component-authority/model` is empty):
```
src/cli/verb-exit.mjs; src/verbs/events/context.mjs; src/verbs/merge/{approve,catchup,iron-law-level,merge,promote-to-component,reject,review,sync-root}.mjs; src/verbs/state/{edit,move,read,step}.mjs (14 files, host-surface: stay at `use-case`, they sequence state-store, land and git work behind the CLI; reasons now say only what each does)
src/runner/main-checkout-activity.mjs, promote-preflight.mjs, worker-log.mjs (runner: `use-case` -> `infra`, file or git-state work done directly)
src/util/capped-jsonl-log.mjs, host-bin-path.mjs, identity-mint.mjs, payload-root.mjs, refuse-symlink.mjs, session-identity.mjs, spawn-detached-fgos.mjs, yaml.mjs (platform-foundations: `kernel` -> `infra`, file, process or native work done directly)
src/native/door.mjs (process: `kernel` exception removed; the component default `infra` is its true value)
```
   Edited the YAML text minimally, not through `declare --update`: `--update` replaces a whole `exceptions` list of a
   component row, a far larger rewrite than 26 reason edits; the loader and `check --all` validate the result.
   `check --all`: no unowned and no ambiguous file, `ok: true`; violations 702 -> 592 (hexagon order-downward 223 -> 157,
   port-wiring 468 -> 424, ring 11, stack 0, domain-scope 0). They are old edges, reported, never blocking.
   The 13 `changesNothing` exceptions of phase 4: 11 were held lines (now real exceptions, or removed for `door.mjs`). Left:
   `src/state/decision-question.mjs` (hexagon `domain`, a documented known gap) and `src/runner/work-dispatch.mjs`
   (orchestration-ring `launcher`): follow-up, not widened here.
3. `test/architecture.test.mjs`: 3577 -> about 2300 lines. Removed the one-way-import guard, both domain-siloing tests and
   their helpers (`extractDomainCouplings`, `checkDomainSiloingViolation`), `resolveComponentForFile`, the model loader's
   layering part, and the whole layering section (rules, readers, coverage, measurement report, `after` hook,
   `FGOS_LAYERING_REPORT`; no other script used it; the backlog row that told to measure with it now names `fgos authority
   check --all`). Content guards, door rows, config guards and the node-files list stay; the doors still come from
   `fgos authority model --json`. `scripts/lib/rust-source.mjs` and `scripts/lib/js-source-lexer.mjs` stay: the door check,
   `scripts/git-one-door-scan.mjs`, `scripts/run-tests.mjs` and other tests still import them.
4. Aliases "architecture gate" and "layering check" added through `authority declare --update`. Aliases are matched by phrase
   contained in the sentence, so they alone do not answer "check and rate the foundation architecture"; the row's
   `meaning` (also through `declare --update`) now says it runs the architecture gate and can check and rate the foundation
   architecture. `fgos authority locate "check and rate the foundation architecture"`: `component-authority` first (score 4,
   next 2). `authority render` re-rendered the alias rows in `docs/platform/governance.md`, `README.md`,
   `system-overview/spec.md`; `render` then writes nothing more. `component-boundary.md` and `architecture-map.md` did not
   restate the old rule and are untouched.
5. Spec (`docs/platform/component-authority/spec.md`): section 4 item 4 states the D1 rule, plan review and release score;
   the step B paragraph is present tense; section 7 has an entry saying D1 replaces answer q-rvwbfgqkyh (A). `fgos doc
   locate` answered `partial` with no candidates (index not ready here), so the unit was chosen by the area spec's own
   section 4. Changelog fragment `changelog.d/261207-1500-authority-land-gate.md`.
6. Replay below.

## Deleted Node tests and the Rust test that owns each behaviour

| Deleted test (`test/architecture.test.mjs`) | Owner now |
|---|---|
| import một chiều xuống (hexagon, hand guard) | `check_rules.rs`: `order_downward_catches_an_upward_edge_and_accepts_same_value_and_downward_edges`, `order_downward_lets_the_implementer_of_a_port_reach_the_file_that_declares_it` (this Node guard also failed on the true values: it had its own rank table) |
| domain-siloing (real tree) | `check_edges.rs` `a_domain_is_coupled_by_import_path_literal_path_join_or_quoted_name` plus `check_rules.rs` `isolation_catches_core_to_domain_and_cross_domain_edges_and_accepts_same_domain_and_domain_to_core` |
| domain-siloing fixture test | same two tests (the DEFAULT_DOMAIN declaration and `../domains/` literal cases are in `domain_scope.rs` unit tests and `check_edges.rs`) |
| layering rule orderDownward ... | `check_rules.rs` `order_downward_*` |
| layering rule isolation ... | `check_rules.rs` `isolation_catches_core_to_domain...` |
| layering rule portWiring ... | `check_rules.rs` `port_wiring_catches_non_infra_reaching_infra_and_unwired_infra_reaching_inward_and_allows_wired_adapters` |
| layering edge readers catch dynamic import(), require(), re-export, Cargo, Rust use | `check_edges.rs`: `a_dynamic_import_and_a_require_are_edges_and_a_commented_one_is_not`, `an_import_of_a_relay_also_reaches_what_the_relay_re_exports`, `a_path_dependency_is_an_edge_between_the_entry_files_of_the_two_crates`, `mod_and_use_crate_declare_edges_and_comments_and_test_code_do_not`, `a_grouped_use_lists_one_edge_per_module_it_names_and_follows_nested_directories` |
| stack order-downward catches ... by every import form | `check_rules.rs` `order_downward_*` over the stack layering, and `a_diff_refuses_an_edge_it_adds_that_breaks_a_rule_...` in `check_rules.rs` |
| exceptionLinesNeeded ... (report-only measurement helper) | removed with the measurement report; `--all --record` and `check_score.rs` own the score |
| model coverage check catches unowned files / duplicate prefix, ignored paths | `check_rules.rs` `model_coverage_catches_unowned_files_and_a_prefix_two_components_claim`, `check_edges.rs` `covered_files_keep_files_under_a_root_minus_the_ignored_ones` |
| model coverage: every file has one owner (real tree) | `check_rules.rs` `a_whole_tree_run_reports_and_counts_violations_without_failing_and_fails_on_an_unowned_file`; `apps/fgos/tests/authority_check.rs`; the land gate on the real tree |
| layering report x4 (hexagon order-downward, port-wiring, ring, domain-scope) | report mode is `check --all`; same tests as the rules |
| layering rule: stack order-downward blocks on the real tree (incl. valueless files, dead exception lines) | blocking now at land for any new edge (`check --diff`); a new dead exception is refused by `check_rules.rs` `a_new_exception_that_changes_nothing_is_refused`; old dead lines are reported by `--all` (`changesNothing`), no longer failing |

Behaviour removed rather than moved: the Node "after re-rank" hexagon variant and the markdown measurement report.

## Replay: `check --diff <parent>` for the last 20 commits of main

One detached checkout (`fgos worktree create ... --detach --base main`), each commit checked out in turn and judged by the
working-tree host built in this worktree with `--dir <replay checkout>` (the replay had no project config, so a
`.fgos/config.yaml` with `authority.modelDir: packages/component-authority/model` was placed in it). The replay worktree was
removed with `fgos worktree remove --delivered-to main --discard-ignored` (first try refused with
`worktree-worker-state-preserved` because of its skip-worktree `.fgos` entries; restoring them removed the block).

2 of 20 would have been refused, both for the same single new edge (a land merge and the commit that introduced it):

| commit | subject | result | why |
|---|---|---|---|
| 57ec4ec2eb | land stabilize-unit-runs-release-and-heads/p03 | passes | no new edge |
| b5d7506d92 | land stabilize-speed-resources-and-flaky-tests/p11 | passes | no new edge |
| 3162c89b15 | land stabilize-unit-runs-release-and-heads/p10 | REFUSED | new edge `packages/run-supervisor/rust/src/lib.rs` -> `packages/write-scope/src/lib.rs` breaks hexagon order-downward and port-wiring |
| e75bd29494 | fix(engine): launch renewal reuses refresh-ahead window; one door for  | passes | no new edge |
| 29d044d5fe | plan(261205-1653-stabilize-unit-runs-release-and-heads): phases 1, 2,  | passes | no new edge |
| 80d156b868 | fix(release): list restore files from the canonical entry and skip dir | passes | no new edge |
| 58d082812c | land stabilize-unit-runs-release-and-heads/p06 | passes | no new edge |
| d72912d7af | docs(plans): record phase 11 measurements, most rows not measurable in | passes | no new edge |
| 8632d54eae | land stabilize-unit-runs-release-and-heads/p11 | passes | 6 old violation(s) on touched files, reported only |
| 9abf9fc391 | docs(head:supervisor-forgent): write plans/backlog/p-vxklimatrs-the-ho | passes | no new edge |
| d834385b3b | fix(release): restore declared files through the shared write-scope ma | REFUSED | new edge `packages/run-supervisor/rust/src/lib.rs` -> `packages/write-scope/src/lib.rs` breaks hexagon order-downward and port-wiring |
| 44fa7dd4e8 | feat(engine): launch waits for login renewal only inside the launch wi | passes | no new edge |
| 0150b67dee | land stabilize-unit-runs-release-and-heads/p05 | passes | no new edge |
| 4634b562d4 | plan(261205-1653-stabilize-speed-resources-and-flaky-tests): add phase | passes | no new edge |
| 427afcb2d6 | docs(secretary): write plans/backlog/p-lavb757dgw-run-the-live-proof-t | passes | no new edge |
| 39c98bfb62 | docs(secretary): write plans/backlog/p-kocmvdgak7-a-land-that-holds-th | passes | no new edge |
| e135932a71 | land stabilize-unit-runs-release-and-heads/p04 | passes | no new edge |
| a6b200fdab | land stabilize-unit-runs-release-and-heads/p02 | passes | no new edge |
| 32764f2a90 | land stabilize-speed-resources-and-flaky-tests/p14 | passes | no new edge |
| 8c42ff065c | style(rust): format assignment_runner test and git driver with rustfmt | passes | no new edge |

That edge is a real violation the old test gate did not see (the Node guard read only src/ and bin/ for hexagon, no Rust crate
edges for port-wiring): `packages/run-supervisor/rust/src/lib.rs` now depends on `packages/write-scope`. Not changed here. An
exceptions line with a reason and a backlog row, or a code fix, clears it at land. Commit 8632d54eae shows 6 old
violations on touched files, reported only. No other commit is refused: the other 17 add no edge that breaks a rule.

## Verify

`CARGO_TARGET_DIR=.../targets/cag-p07`, `-j 8`:
- `cargo test -p fgos-component-authority`: 57 + 11 + 21 + 28 pass (+ score tests, 3 pass).
- `cargo test -p fgos --test authority --test authority_check`: pass.
- `cargo test -p fgos-config`: pass. `cargo fmt --all --check`: clean.
- `node --test test/scripts/plan-contract-check.test.mjs`: 58 pass, 0 fail.
- `FGOS_HOST_BIN=<dev host> node --test test/architecture.test.mjs`: 85 pass, 1 fail ("A4 boundary guard ... name no domain or
  Workflow step literal": `git-addon-not-shipped`, environmental; fails identically before the deletions). Before the deletions
  (on the new true values) "import một chiều xuống" also failed: the hand guard with its own rank table disagrees with the
  Rust rule on `infra`, which is why it had to go in this change.
- `check --all --json`: ok, no unowned file. `git grep q-rvwbfgqkyh packages/component-authority/model`: empty.
- Not run (integration phase): `npm test`, `cargo test --workspace`.
