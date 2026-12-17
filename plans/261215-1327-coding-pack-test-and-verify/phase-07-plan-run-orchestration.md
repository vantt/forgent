# Phase 7 — Plan, run, refresh, build, report

> Re-plan 261217: as written (no `build` verb).

Wave 2. Depends on phases 2, 3, 4, 5, 6 (merge their branches first). One implementer. The largest phase.

## Context links
- `scripts/test-affected.mjs:69-381` (`selectFor`, `plan`, `printPlan`, `runMetrics`, `mergeRecorded`, `rerunFailed`,
  `jobShape`, `runBody`, `run`, `audit`, `printAudit`, `refresh`, `report`)
- `scripts/lib/full-suite-queue.mjs:29-47` (thresholds, `QUEUE_HELD_ENV`), lock `full-suite` in
  `packages/holder-lock/contracts/lock-registry.v1.json:65`; Rust door `fgos_holder_lock::port::acquire`
  (`packages/holder-lock/rust/src/port.rs:855`, mode exclusive, wait: poll every 2 s, print the holder while waiting
  like `full-suite-queue.mjs`)
- `scripts/run-tests.mjs:120-145` (env names; reporter)

## Requirements
1. `src/test/mod.rs`: `pub mod cargo; pub mod changes; pub mod depmap; pub mod node; pub mod plan; pub mod run; pub mod select;`
2. `src/test/plan.rs`: `plan(input)`:
   - <!-- Updated: Red Team 2026-12-15 --> all tests = `node::discover_tests(root, settings.node_files)` always; when `settings.node_run` is null and
     that list is non-empty, `plan` answers refusal `node-runner-undeclared` (exit precondition) instead of a plan
     (red team R1/FM1: never a green run with zero Node tests because the runner is missing); empty list → Node part
     off;
   - `changes::collect_changed(root, base)` error → full with that why; no change →
     `no change against <base>: the trunk tip itself, so the whole suite`; map at
     `<main checkout>/.fgos/runtime/test-deps.json` (`fgos_git` `main_checkout_root`) error → full with its text;
   - else rust reach (`cargo::rust_reach`, prefixes derived), importer closure over changed JS paths through
     edges new since `map.sha` (`changes::text_at_revision`), `select::select_affected`, `select::defer_heavy` with
     `settings::weights`; `refreshedEntries` = entries whose `recorded` ≠ `generatedAt`.
   - `render_text` reproduces `printPlan` line for line (40-test cap, "deferred (each costs at least 20 s …)").
   - `audit(old, new, to, failed, all_tests, root, settings)` → today's audit line (`skipped` reasons verbatim).
3. `src/test/run.rs`:
   - Job shape as `jobShape`; heavy = node files ≥ `HEAVY_NODE_FILES` or rust scope workspace or crates ≥ `HEAVY_CRATES`;
     heavy → `ports.queue()` held across both children (drop releases), node child env adds
     `FGOS_FULL_SUITE_QUEUE_HELD=1`; light → no lock. The production queue port returns a no-op hold when the caller's
     env has `FGOS_FULL_SUITE_QUEUE_HELD=1` (a parent already holds it) or `FGOS_FULL_SUITE_QUEUE=off` (the documented
     operator escape), exactly as `full-suite-queue.mjs:79-80` (red team R4: otherwise a nested heavy run waits on its
     own parent forever). `refresh` is heavy by definition and follows the same rule.
   - Node child: `settings.node_run ++ files ++ rest`, env adds `FGOS_TEST_FAILED_FILES_TO=<scratch>` and, when
     recording, `FGOS_TEST_DEP_RECORD_TO=<scratch>`. `--record` and `refresh` with a Cargo workspace and an empty
     `rust.artifacts` → refusal `artifacts-undeclared` before any child starts (red team R10: a map written without
     the table loses every binary edge for every later selection). Scratch under `<main>/.fgos/runtime/tmp/`,
     removed after.
   - Record merge (B28) under `depmap::with_lock`; rerun ≤ `RERUN_LIMIT` failing files once with the same runner args;
     flaky printed `test-affected`-style but prefixed `coding test:`; cargo child `cargo test -p … | --workspace`.
   - Every child: `scrub_host_set(cmd)` (guard and `FGOS_HOST_BIN` only), cwd root, stdin null, stdio inherited, no
     shell, in its own process group. SIGINT/SIGTERM/SIGHUP received by the pack are forwarded to the group; the pack
     waits for the children before releasing the `full-suite` hold and exits `128+n` (red team R11: a pack that dies
     first frees the lock while node/cargo still run).
   - Metrics line appended to `<main>/.fgos/runtime/test-affected-runs.jsonl` (fields as phase 1); failure only warns.
   - `refresh`: full run recording → build map (sha = HEAD) → audit against the old map → append audit line → write map
     under the lock; `report` (summary text as today). `build --from --out` is **not** ported (red team R17: no live
     caller; `refresh` builds the map) — behaviour removed, named in the changelog.
   - Seams are the `RunPorts` struct (spawn, queue, runtime dir): production fills them in `cli.rs`; tests pass fakes.
     No env switch, no test-only branch.

## Owned files
- Create: `domains/coding/rust/src/test/{mod.rs,plan.rs,run.rs}` (`run.rs` holds the production queue port and the
  signal forwarding), `domains/coding/rust/tests/test_run.rs`,
  `domains/coding/rust/tests/fixtures/run/**` (temp-repo builders live in the test file)

## Tests (rows B18, B23, B25-warn, B26, B27, B28; plus the env scrub)
- `the_plan_runs_everything_with_a_reason_for_a_bad_base_a_missing_map_or_no_change`
- `the_audit_judges_the_old_map_by_paths_since_its_commit_and_skips_with_a_reason`
- `a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child` (fake queue records order:
  `queue, node, cargo, release`; light job: `node, cargo`)
- `a_red_run_reruns_its_named_failing_files_once_and_a_pass_is_green_but_flaky`
- `a_recorded_run_updates_only_passing_entries_and_a_full_run_with_runner_args_records_nothing`
- `a_metrics_write_that_fails_only_warns`
- `the_cargo_child_never_receives_the_recursion_guard_or_a_foreign_host_and_keeps_a_pinned_state_root`
- `node_test_files_without_a_declared_runner_refuse_instead_of_a_green_empty_run`
- `a_nested_heavy_run_under_a_held_or_disabled_queue_takes_no_lock`
- `recording_without_an_artifact_table_in_a_cargo_workspace_is_refused`
- `a_signal_to_the_pack_reaches_its_children_and_the_hold_outlives_them` (`#[cfg(unix)]`, real child `sleep`)

## Verify
```bash
cargo test -p fgos-coding --test test_run
cargo test -p fgos-coding test::
```

## Done when
- Rows B18, B23, B25-B28 owned and green; `render_text` matches the Node text for the phase-1 fixtures used in tests.
