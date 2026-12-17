# Phase 1 — Facts inventory and parity cases

> Re-plan 261217: inventory confirmed on main `6ee377a190` (no selector change since Plan 2 phase 4). The harness replays cases in a scratch clone under `$TMPDIR` (its own main checkout, a copy of the live dep map), not a linked worktree: the Rust side reads `verify.tests` from the trusted main checkout.

Wave 1. Depends on Plan 2 landed. One implementer, text + one scratch harness in the plan directory. No source edits.

## Context links
- `scripts/test-affected.mjs` (391 lines), `scripts/lib/test-deps.mjs` (501), `scripts/lib/test-dep-recorder.mjs` (138),
  `scripts/run-tests.mjs:120-145` (env protocol, reporter), `scripts/lib/full-suite-queue.mjs:29-47`
- Owning Node tests: `test/scripts/test-deps.test.mjs` (23 tests), `test/scripts/run-tests.test.mjs:375` (heavy
  queue), `:1696-1703` (static import closure), `test/scripts/full-suite-queue.test.mjs:101` (`isHeavyRun`, stays)
- Prior harness: `plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs` (class rules, commit walk)
- <!-- Updated: Rebase on harden-next-round 2026-12-15 --> Harden end state (`f46d942c4a` ∪ `d59cfa87d6`, base
  `b7c0fa4f77`): `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `scripts/lib/test-dep-recorder.mjs`,
  `scripts/run-tests.mjs`, `scripts/lib/full-suite-queue.mjs` and `test/scripts/{test-deps,run-tests,full-suite-queue}.test.mjs`
  are untouched by harden, so the inventory below holds; the selector's imports `scripts/lib/git-ports.mjs` and
  `scripts/test-proof-inventory.mjs` `readSuiteBaseline` still exist (harden changed only `cliCost` there);
  `test/suite-baseline.json` keeps the `fileCpu` shape (values re-measured). Harden adds workspace member
  `packages/workflow/rust` (no selector rule changes).

## Behaviour inventory (frozen; the port keeps every generic row with one owning Rust proof)

CLI modes today (`build` is not ported: red team R17): `build --from <jsonl> [--out <map>]`, `refresh [-- <args>]`, `plan [--base] [--defer-over] [--json]`,
`run [--base] [--only node|rust] [--defer-over] [--record] [-- <args>]`, `report`. Unknown argument → `test-affected:
unknown argument X`, exit 2; no command → usage, exit 2. `--base` default `FGOS_RELEASE_BASE` else `main`.
Outputs: plan text/JSON; run prints the plan then children output; files under `<main>/.fgos/runtime/`:
`test-deps.json` (+`.lock`), `test-affected-runs.jsonl` (one line per run: `at, sha, base, mode, why?, counts{all,
selected, run, deferred, unmapped}, rust, nodeSeconds, cargoSeconds, nodeStatus, cargoStatus, rerun?`),
`test-affected-audit.jsonl` (refresh only), scratch `tmp/test-deps-<pid>.jsonl`, `tmp/test-failed-<pid>.txt` (removed
after). No `fgos metrics record` call exists today. Suite baseline weights: `test/suite-baseline.json` `fileCpu`
(path → CPU seconds), read via `readSuiteBaseline` (absent file → `{}`).

| # | Behaviour | Class | Node owning test (`test/scripts/test-deps.test.mjs` unless named) | Rust owner after (phase: test) |
|---|---|---|---|---|
| B1 | run-produced path → no dep; artifact name → `rust:<pkg>`; `cmd:` → `rust:workspace`; `rust:bin:X` → `rust:X` | generic (table → config) | `a run-produced path is no dependency…` | 3: `depmap::tests::a_run_produced_path_is_no_dependency_and_a_built_artifact_maps_to_its_package` |
| B2 | records of one file from several processes fold into one sorted list incl. the file | generic | `records of one test file…` | 3: `depmap::tests::records_of_one_test_file_fold_into_one_sorted_list_that_includes_the_file` |
| B3 | merged map replaces passing entries only, keeps full-run sha, stamps `recorded` | generic | `a merged map replaces…` | 3: `depmap::tests::a_merged_map_replaces_only_passing_entries_and_keeps_its_full_run_commit` |
| B4 | legacy map without `recorded` reads at `generatedAt` | generic | `a map written before entries carried…` | 3: `depmap::tests::a_map_without_entry_times_reads_every_entry_at_its_full_run` |
| B5 | second writer waits on `.lock`; dead owner's lock taken over | generic | `a second map writer waits…` | 3: `tests/test_depmap_lock.rs` `a_second_writer_waits_and_a_dead_holders_lock_is_free` (kernel lock `test-deps-map`) |
| B6 | missing/foreign map is an error, never an empty selection | generic | `a missing or foreign dependency map…` | 3: `depmap::tests::a_missing_or_foreign_map_is_an_error_never_empty` |
| B7 | select exactly the tests whose deps a change touches, with reason; dir deps by prefix | generic | `a change selects exactly…` | 4: `select::tests::a_change_selects_exactly_the_tests_whose_dependencies_it_touches_and_says_why` |
| B8 | changed test file and unmapped test always selected | generic | `a changed test file and a test the map has never seen…` | 4: `select::tests::a_changed_or_unmapped_test_is_always_selected` |
| B9 | Rust change selects tests using an artifact of a reached crate | generic | `a Rust change selects only…` | 4: `select::tests::a_rust_change_selects_only_tests_using_a_reached_artifact` |
| B10 | crate closure: artifact (normal+build deps), tests (dev-deps) | generic | `a crate change reaches…` | 2: `cargo::tests::a_crate_change_reaches_linking_artifacts_and_dev_dependent_tests` |
| B11 | `tests/`/`benches/`/`examples/` change is test-only | generic | `a change only under a crate's tests/…` | 2: `cargo::tests::a_change_only_under_tests_benches_examples_is_test_only` |
| B12 | package-root rule; own-`Cargo.lock` workspace reaches nothing; unowned path/manifest → whole workspace | generic (prefixes derived from crate dirs; `components/` no longer a prefix) | covered inside B10/B11 cases + `affectedCrates` | 2: `cargo::tests::package_root_other_workspace_and_unowned_paths` |
| B13 | `cargo metadata --no-deps --offline` read into crates | generic | (none; seam) | 2: `tests/test_cargo_adapter.rs` `a_fixture_workspace_reads_into_crates_with_deps_and_dev_deps` |
| B32 | `build --from <jsonl> [--out]` CLI mode | generic, no caller | (none) | **removed** (red team R17; `refresh` builds the map) |
| B14 | importer joins only through an edge new since the map's sha | generic | `an importer joins a change only…` | 3: `node::tests::an_importer_joins_only_through_an_edge_new_since_the_maps_commit` |
| B15 | changed module reaches direct and transitive importers by current graph | generic | `a changed module also reaches…` | 3: `node::tests::a_changed_module_reaches_its_importers_by_the_current_graph` |
| B16 | heavy test (≥20 s CPU) selected only through a dep is deferred | generic (weights → config) | `a heavy test selected through a dependency…` | 4: `select::tests::a_heavy_dependency_selected_test_is_deferred_and_a_changed_or_unseen_one_runs` |
| B17 | base default `FGOS_RELEASE_BASE`, explicit wins | generic | `a release run measures the change…` | 9: `cli::tests::the_base_defaults_to_the_release_base_then_main_and_an_explicit_base_wins` |
| B18 | plan runs all, with reason: unresolvable base, missing map, no change | generic | `the plan runs everything…` | 7: `tests/test_run.rs` `the_plan_runs_everything_with_a_reason_for_a_bad_base_a_missing_map_or_no_change` |
| B19 | changed paths: committed/staged/unstaged/untracked, rename halves, symlinked `node_modules`/`target` ignored, bad base error | generic | exercised via B18 + `collectChangedPaths` import | 4: `tests/test_changes_git.rs` `changed_paths_come_from_four_sources_and_keep_both_rename_halves` |
| B20 | recorder writes loaded/read/listed/started repo paths only | fgOS runner | `the recorder writes…` | stays Node: moved to new `test/scripts/test-dep-recorder.test.mjs` (asserts raw JSONL records) |
| B21 | staged-manifest reuse without fingerprinting (`reuseGitAddon`) | fgOS runner | `a test process whose env names the run's staged manifest…` | stays Node: moved to `test/distribution/native-addon.test.mjs` |
| B22 | audit: miss and drift | generic | `the audit counts…` | 4: `select::tests::the_audit_counts_misses_and_drift` |
| B23 | audit judges the old map by paths since its commit; skips with reason | generic | `the audit judges…` | 7: `tests/test_run.rs` `the_audit_judges_the_old_map_by_paths_since_its_commit_and_skips_with_a_reason` |
| B24 | reporter names failing files to `FGOS_TEST_FAILED_FILES_TO` | fgOS runner | `a full run names the test files that failed…` | stays Node: moved to `test/scripts/run-tests.test.mjs` |
| B25 | run summary; metrics write failure only warns | generic | `run metrics are summarised…` | 4: `select::tests::run_metrics_are_summarised` + 7: `test_run.rs` `a_metrics_write_that_fails_only_warns` |
| B26 | red run reruns ≤10 named files once; green = flaky, recorded | generic | `a red run reruns…` | 7: `test_run.rs` `a_red_run_reruns_its_named_failing_files_once_and_a_pass_is_green_but_flaky` |
| B27 | heavy run holds the queue across node and cargo; node child marked held; light run never queues | generic (stage step removed) | `run-tests.test.mjs:375` | 7: `test_run.rs` `a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child` |
| B28 | `--record` merges passing files; full run with extra args does not record; red run with no named file leaves the map | generic | part of B3 + run code | 7: `test_run.rs` `a_recorded_run_updates_only_passing_entries_and_a_full_run_with_runner_args_records_nothing` |
| B29 | stage the Node lock driver before queueing | Node-only | part of B27 | **removed** (Rust takes the `full-suite` lock through `fgos_holder_lock`) |
| B30 | `parseArgs` unknown argument / usage exit 2 | generic | (none) | 9: `tests/test_verbs.rs` `an_unknown_flag_is_a_usage_refusal_and_runner_args_pass_after_double_dash` |
| B31 | `-- <args>` forwarded to the runner | generic | part of `run-tests.test.mjs` R5 | 9: same test as B30 |

Wiring proof above the pack: `tests/test_verbs.rs` (binary over the use cases); `release-tree.test.mjs` is Plan 2's
e2e for the pack route and needs no new case.

## Requirements
1. Confirm the inventory against the code at the branch point (Plan 2 merged): any behaviour Plan 1/2 added to the
   Node selector (e.g. `domains/` prefix) is added as a row; update this file in place.
2. Write `reports/parity-cases.txt`: one case per line, `commit <sha>` for the last 40 first-parent commits of
   `origin/main` at the branch point whose diff touches `src|bin|scripts|apps|packages|components|domains|test|Cargo.*`,
   then the 8 probes as `probe <op>:<path>[,<op>:<path>…]` (plan.md "Parity strategy"). The harden land (and any
   other commit) counts as one case like any other; a squashed commit of hundreds of paths stays in the list (it
   proves the large-change path, typically a workspace-wide Rust reach).
3. Write `reports/parity-selector.mjs` (Node, read-only on the repo except the scratch worktree it creates and
   removes): args `--rust-bin <path> --config <file> --cases <file> --out <md>`; procedure exactly as plan.md
   "Parity strategy" 2-3; asserts `S` is listed by `git worktree list` before any `reset`/`remove`; removes `S` with
   `git worktree remove --force S` at the end; prints one row per case (equal / diff with the first differing field).
   Mode `--self-check` runs the Node selector on both sides (no Rust binary needed yet) to prove the harness.
   <!-- Updated: Red Team 2026-12-15 --> Replay commits are local throwaway commits in the scratch worktree: make them with
   `git -C S -c core.hooksPath=/dev/null commit --no-verify -q` (red team R6: the repo's pre-commit hook refuses many
   replayed paths: `.fgos/` deletions, docs health, plan contracts; the hook guards real commits, none of these is
   ever pushed or landed). Ops: `M` append a newline, `A` create, `D` delete, and `E:<path>:<line>` append a line (the
   probe "a new JS import edge" needs real import text). The self-check includes one docs case and one `.fgos` case.
   <!-- Updated: Rebase on harden-next-round 2026-12-15 --> Replay against the branch point, where a case's path may no
   longer exist (harden deleted many files, e.g. `scripts/export-command-selectors.mjs`, `src/session-host/head-request.mjs`):
   an `M` or `D` of a path absent at `S` is skipped and listed in the case row; an `A` of a path present becomes `M`.
   A case left with no operation is reported `skipped` and the next older qualifying commit is taken, so the report
   still holds 40 commit cases.
   Classify a difference as `intended` only for paths under a top-level directory with no crate (`components/`),
   which the Rust selector no longer widens to the whole workspace (phase 2 req 4); every other difference fails.

## Owned files
- Create: `plans/261215-1327-coding-pack-test-and-verify/reports/parity-cases.txt`,
  `plans/261215-1327-coding-pack-test-and-verify/reports/parity-selector.mjs`; edit this phase file.

## Verify
```bash
node plans/261215-1327-coding-pack-test-and-verify/reports/parity-selector.mjs --self-check \
  --cases plans/261215-1327-coding-pack-test-and-verify/reports/parity-cases.txt   # both sides Node: every case equal
wc -l plans/261215-1327-coding-pack-test-and-verify/reports/parity-cases.txt          # 48
```

## Done when
- Inventory confirmed; 48 cases written; the harness's self-check passes and leaves no worktree behind.

## Result (261217)
- Inventory confirmed at `6ee377a190`; no row added (the `domains/<pack>/rust/` and `pack.yaml` rule of the Node
  selector is covered by B9-B12 through the crate graph).
- `reports/parity-cases.txt`: 40 commit cases and 8 probes. `reports/parity-config.json`: the `verify.tests` value
  phase 11 writes (runner, weights, the Node artifact table), which the harness puts in the clone's config.
- `reports/parity-selector.mjs` deviates from req 3 in three places, each for the re-plan's reason: the scratch is a
  `git clone --shared` under `$TMPDIR/fgos-work/` (its own main checkout, so both selectors read its config and map;
  the harness refuses any directory without its own marker before a reset or the removal); `--config` takes the JSON
  value of `verify.tests`; the Node selector's git addon is staged once per clone in a cargo folder of its own and
  every Node run reuses that staged manifest (otherwise each case rebuilds and stages one, which filled the tmpfs
  quota: EDQUOT, and shared artifact names with this checkout's cargo folder).
- Self-check (Node on both sides): 48 cases equal, one skipped commit replaced, no scratch left behind.
