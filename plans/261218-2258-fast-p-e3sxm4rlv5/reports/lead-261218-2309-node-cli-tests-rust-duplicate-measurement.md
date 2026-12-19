# Node CLI tests against Rust proofs: per-file measurement

Answers backlog row `p-e3sxm4rlv5`. Measured on main at `fae62b335e`, 2026-12-18. No test was moved, deleted or edited.

## Outcome

The move of row `p-tjt3be7edz` is mostly writing new Rust tests and porting wiring, not a deletion. The row assumes about 180 Node test files that only spawn the Rust binaries. That assumption does not hold:

- `test/` holds **181** `*.test.mjs` files. Only **105** drive Rust code at all: 61 the staged host (`fgos`), 35 the N-API addon, 9 `fgctl`. The other 76 test Node scripts, test helpers, git hooks or committed repository files.
- Of the 105, only **1** is a full duplicate of a Rust test. **71** are partial: a Rust test owns the core rule, but the Node file also asserts CLI or addon wiring, exit codes, refusal codes or end-to-end flows that no Rust test asserts. **12** need a new Rust test. **21** spawn Rust only as a fixture or config reader while testing Node code.
- One more full duplicate does not spawn Rust (`test/cli/dispatch-operability.test.mjs` reads the verb manifest), so there are 2 DUP files in all.

So retiring Node files first means writing Rust tests for what is not owned. The per-file list below names that gap for every partial file.

## Totals per group (files that drive Rust)

| group | files | drive Rust | DUP | PARTIAL | NEW-RUST | NODE-ONLY | do not drive Rust (any verdict) |
|---|---|---|---|---|---|---|---|
| cli | 17 | 12 | 0 | 11 | 1 | 0 | 5 |
| rust-host | 20 | 16 | 0 | 13 | 0 | 3 | 4 |
| setup | 14 | 10 | 0 | 5 | 4 | 1 | 4 |
| runner | 11 | 6 | 0 | 3 | 3 | 0 | 5 |
| run-supervisor | 9 | 6 | 0 | 6 | 0 | 0 | 3 |
| git | 18 | 16 | 0 | 14 | 2 | 0 | 2 |
| event-store | 9 | 7 | 1 | 4 | 1 | 1 | 2 |
| e2e | 6 | 6 | 0 | 4 | 0 | 2 | 0 |
| scripts | 37 | 14 | 0 | 4 | 1 | 9 | 23 |
| config | 3 | 2 | 0 | 2 | 0 | 0 | 1 |
| distribution | 1 | 1 | 0 | 0 | 0 | 1 | 0 |
| docs | 5 | 1 | 0 | 0 | 0 | 1 | 4 |
| githooks | 2 | 0 | 0 | 0 | 0 | 0 | 2 |
| helpers | 4 | 1 | 0 | 0 | 0 | 1 | 3 |
| holder-lock | 3 | 0 | 0 | 0 | 0 | 0 | 3 |
| identity | 1 | 1 | 0 | 1 | 0 | 0 | 0 |
| install | 2 | 0 | 0 | 0 | 0 | 0 | 2 |
| observe | 2 | 1 | 0 | 1 | 0 | 0 | 1 |
| plugins | 1 | 1 | 0 | 1 | 0 | 0 | 0 |
| repo | 2 | 0 | 0 | 0 | 0 | 0 | 2 |
| root | 3 | 1 | 0 | 0 | 0 | 1 | 2 |
| skills | 5 | 1 | 0 | 1 | 0 | 0 | 4 |
| state | 2 | 0 | 0 | 0 | 0 | 0 | 2 |
| util | 3 | 1 | 0 | 0 | 0 | 1 | 2 |
| workflow | 1 | 1 | 0 | 1 | 0 | 0 | 0 |
| **total** | **181** | **105** | **1** | **71** | **12** | **21** | **76** |

The "drive Rust" columns count only the 105 files that spawn the host or `fgctl`, or load the addon. The last column counts the files that do not, whatever their verdict. It includes 9 PARTIAL and 1 DUP file that check a Rust-owned contract file without running Rust code. Two files whose "drives" cell names the host are counted as not driving it: `test/setup/outside-labels.test.mjs` runs only a stub host, and `test/rust-host/verb-parity.test.mjs` registers no test.

By entry kind, of the 105:

| entry | files | DUP | PARTIAL | NEW-RUST | NODE-ONLY |
|---|---|---|---|---|---|
| staged host `fgos` | 61 | 0 | 40 | 10 | 11 |
| N-API addon | 35 | 1 | 22 | 2 | 10 |
| `fgctl` | 9 | 0 | 9 | 0 | 0 |

## Verdicts

- **DUP**: every behaviour the file asserts is owned by the named Rust test(s).
- **PARTIAL**: some behaviours are owned, others are not. The table names both sides.
- **NEW-RUST**: the file drives Rust, but no Rust test owns the behaviour. A Rust test must be written before the file can be retired.
- In the row's three-way terms, PARTIAL counts as "needs a new Rust test": only the parts not owned need one.
- **NODE-ONLY**: the file tests Node code (`scripts/**`, test helpers, `.githooks/pre-commit`) or lints repository files. It is not part of a Rust move.

## Which groups are safe to delete first

No group is safe to delete as a whole. Each group has partial files whose unowned behaviour would be lost.

Safe to delete now, as single files:

1. `test/cli/dispatch-operability.test.mjs`, owned by `apps/fgos/src/help.rs::the_whole_list_names_every_live_verb_with_its_effect_label`. That test asserts the same dispatch line and its `[write+external]` label.
2. `test/event-store/canonical-vectors.test.mjs`, owned by `packages/canonical-json/rust/src/lib.rs::tests::shared_vectors`. That test reads the same `canonical.v1.json` and asserts the same output; the addon binding is exercised by every other addon test. One path is lost with it: the Node wrapper first parses `rawInput` with JavaScript (`scripts/lib/native-door.mjs`), so vectors such as `-0` reach Rust already normalised there. That path is addon wiring, which the row puts out of scope.
3. `test/rust-host/verb-parity.test.mjs` is dead: `test/rust-host/parity-cases/` does not exist, so the file registers zero tests. Retiring it is principle 8's "behaviour is gone" case.

The cheapest groups after those three:

- **cli** (12 files drive Rust). Most gaps are binary-level wiring: an exit code, a refusal code, a policy-to-verb mapping. One binary test each in `apps/fgos/tests/cli_tests.rs` closes them.
- **The near-duplicates** `test/cli/fgos-post-merge-2.test.mjs` (the usage line printed with an unknown-verb refusal, `apps/fgos/src/main.rs:110`, is asserted only in Node), `test/cli/fgos-lock-fence.test.mjs` and `test/rust-host/resource-check-door.test.mjs` each have one or two unowned assertions.

The most expensive:

- **The `fgctl` flows** (9 files, all partial). The Rust side has scattered unit tests. The end-to-end flows have their only proof in Node: stage quarantine, upgrade and repair chaining, the degraded tail, and a full publish.
- **The run-supervisor crash and resume matrices** (6 files). The `--resume` refusals `resume-in-progress` and `attempt-still-running` in `packages/execution/engine/src/unit_run/start.rs` have no Rust test at all.

## Proposed split into plans

Each plan below retires Node files only after it lands the Rust tests that take over their unowned assertions.

1. **Retire the confirmed duplicates.** Retire the 3 files listed above. This is one small fast-lane plan that names the owning tests in its commit.
2. **Host CLI wiring.** Covers the `cli`, `rust-host` (host files), `setup`, `workflow`, `identity`, `observe`, `plugins` and `skills` files that drive the host: about 35 files. Write binary-level tests in `apps/fgos/tests` for each unowned exit code, refusal and envelope, then retire. It splits naturally into `cli` + `rust-host` and `setup` + the rest.
3. **`fgctl` end-to-end flows.** Covers 9 files. Write flow tests in `apps/fgctl/tests` or `packages/distribution/rust/tests`: init, stage, upgrade, repair, uninstall through a real shim. Then retire.
4. **Run-supervisor and runner execution.** Covers 6 run-supervisor files and 3 runner files. Write Rust tests for the resume refusals, supersede paths, the controller SIGKILL cases and the terminal-fallback pane handling.
5. **Content checks on the config standard.** `test/runner/dispatch.test.mjs`, `herdr-claude-invocations`, `herdr-provider-invocations`, `committed-config-login-stores` and `test/setup/capability-catalog-doctrine.test.mjs` use the host only as a `config show` reader. What they check is the content of `core/config-standard/runner.yaml`. Each needs a content test next to `golden_standard.rs`, not a port of a host behaviour. `test/docs/run-doors-doctrine.test.mjs` is the same kind of check: it reads composed start context through the host. It is marked NODE-ONLY in the table, but this plan should judge it with the other five.

Not part of the move:

- **The 35 addon-backed files**, mostly `test/git/*` and `test/event-store/*`. The row puts the native addon path out of scope. Their unowned codes are mostly the addon's own refusals: `land-call-pending`, `git-loan-already-consumed`, `event-store-admission-required` in `packages/execution/node-addon/src/**`. Those have no Rust tests, and their fate goes with the addon. A future addon plan should start from the PARTIAL rows of `git` and `event-store` below.
- **The e2e hook tests.** Their unowned parts are logic inside `.githooks/pre-commit`, which is a Node script. They stay while the hook is Node.
- **The 76 files that do not drive Rust**, and the 21 that spawn Rust only as a fixture.

## How the verdicts were checked

Five read-only agents each took one group of files. For each file they read what it spawns and asserts. They then searched the Rust tests (`*/tests/*.rs` and inline `#[cfg(test)]` modules) with `rg` for the verb, the flags, the refusal codes, the JSON fields and the contract file names it asserts on. Finally they opened the best candidate Rust test to confirm it asserts the same behaviour. The "how checked" column records the search terms, or "no match for …".

I then checked the agents' work:

- **Named tests exist: 126 of 126.** Every Rust test function named in the table was found with `git grep "fn <name>"`.
- **DUP verdicts: 2 of 6 held.** I read all six DUP pairs side by side and moved three to PARTIAL. The independent review moved a fourth:
  - `test/git/remote.test.mjs`: the Node test asserts `.git/config` is byte-identical after a push, and no Rust test in `packages/git/rust/tests/refs_remote.rs` asserts that.
  - `test/runner/dispatch-runtime-inspect.test.mjs`: "file name equals definition name" and "`row.kind` equals name" are asserted only in Node.
  - `test/event-store/triggers.test.mjs`: it is the declared binary-level wiring proof, and its Rust owners are unit tests.
  - `test/cli/fgos-post-merge-2.test.mjs` (found by the review): the usage line its unknown-verb refusal prints is asserted by no Rust test.
  
  **First-pass error rate: 4 of 6 DUP verdicts (67%) over-claimed.** That is the agents' rate before correction. The two DUP verdicts left were confirmed by both the lead and the review.
- **"Not owned" claims: 10 of 10 held.** I sampled ten unowned refusal codes and fields: `dir-differs-from-cwd`, `invalid-hooks-path`, `git-loan-already-consumed`, `resume-in-progress`, `attempt-still-running`, `restore-target-not-descendant`, `git-operation-unknown`, `land-call-pending`, `bound-worktree-requires-case-authority`, `orphanBranches`. Each appears only in production Rust code, never in a Rust test file or inline test module.
- **Independent review of the final table: 1 of 12 sampled verdicts wrong (about 8%).** The sample was 3 DUP, 6 PARTIAL or NEW-RUST, and 3 NODE-ONLY rows that start Rust; the one error was `fgos-post-merge-2`, now fixed. The review judged `test/setup/agent-wiring.test.mjs` closer to PARTIAL than NEW-RUST, because `agent_config.rs` covers one of its doctor rows; this changes no recommendation, so it stays NEW-RUST.
- **PARTIAL and NEW-RUST rows are not checked assertion by assertion.** They rest on code-string and function-name searches plus spot reads; the confidence column marks them. The largest addon-backed `test/git/*` files (`scoped-commit`, `sync`, `worktree`, `land-recovery`) are low confidence. A plan that retires a PARTIAL file must re-read that file against its owners first.

## Other findings (out of scope, for the owner to pick)

- `scripts/lib/native-door.mjs` `stopProcessesInside` reimplements `fgos_process::sweep::ProcSweeper::stop_inside` instead of calling it. It is an L10 candidate, and `test/scripts/stop-processes-inside.test.mjs` tests the copy.
- The addon port layer (`packages/execution/node-addon/src/git/*.rs`, `event_store.rs`) has no Rust tests of its own.
- `test/scripts/doc-health.test.mjs` and `test/scripts/convention-conformance.test.mjs` hold the only checks that the committed docs index, decisions index and convention state are current. A Rust move must keep them somewhere.
- The 2026-12-17 flake class (Node files failing on 600 s timeouts under load) was not measured here. The files most exposed to it are the host- and `fgctl`-spawning end-to-end files of plans 2 to 4 above.

## Per-file verdicts

### cli (17 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/cli/command-registry.test.mjs` | none | NODE-ONLY | — | prose lint; no Rust match | high |
| `test/cli/dir-differs-from-cwd.test.mjs` | host | NEW-RUST | — (apps/fgos/src/wiring/run.rs::dir_differs_warning untested) | rg dir-differs-from-cwd, dir_differs: src only | high |
| `test/cli/dispatch-operability.test.mjs` | none | DUP | apps/fgos/src/help.rs::the_whole_list_names_every_live_verb_with_its_effect_label | rg touchesState, write+external | high |
| `test/cli/execution-outcome-exit-codes.test.mjs` | host | PARTIAL | apps/fgos/tests/cli_tests.rs::run_records_the_unit_flags_and_overrides_of_a_prompt_and_answers_the_run_envelope; apps/fgos/src/wiring/workflow.rs::a_settled_foreground_run_exits_with_its_outcome…; workflow_verbs.rs::a_start_returns_at_once… | not owned: run exit 0 on pass and 11 on execution-failure at CLI level | med |
| `test/cli/exit-code-table.test.mjs` | none | PARTIAL | packages/host-runtime/rust/src/exit_codes.rs::the_reader_agrees_with_the_table_on_every_category | rg exit-codes.v1.json; not owned: no collision with 1/6, no literal process::exit lint | high |
| `test/cli/fgos-case-doors.test.mjs` | host | PARTIAL | packages/execution/rust/tests/core_unit.rs::run_request_is_built_from_flags_as_node_builds_it; cli_tests.rs::a_case_run_reaches_the_workflow_port_in_process; workflow/rust/tests/admission.rs::authority_is_one_case…; workflow_verbs.rs::gate_records_the_command_it_ran… | not owned: bound-worktree-requires-case-authority, gate exit 14, killed gate custody | med |
| `test/cli/fgos-disconnected-worktree-guard.test.mjs` | host | PARTIAL | packages/git/rust/src/invocation_root.rs::the_door_answers_every_policy_row_of_the_shared_table | not owned: verb-to-policy wiring, exit 4 | med |
| `test/cli/fgos-lock-fence.test.mjs` | host + addon | PARTIAL | apps/fgos/src/wiring/main_checkout_reset.rs::a_held_main_checkout_refuses_at_once_as_lock_timeout_and_moves_nothing | not owned: index/untracked untouched, lock free afterwards, cross-process holder | med |
| `test/cli/fgos-manifest.test.mjs` | none | PARTIAL | apps/fgos/src/routing.rs::every_route_is_a_manifest_verb_and_declares_its_store_its_owner_and_tests | not owned: key set/types, require→touchesState, vector rows, sub enum, examples, exit codes | med |
| `test/cli/fgos-post-merge-2.test.mjs` | host | PARTIAL | apps/fgos/tests/cli_tests.rs::test_unlisted_selector_fails_closed_with_exit_4, ::a_retired_verb_answers_unknown_verb_for_a_call_and_for_its_help; apps/fgos/src/help.rs::the_verbs_of_the_usage_line_are_the_route_table_verbs_in_registry_order | rg unknown verb, Some(4); review recheck: the usage line listing the route-table verbs on stderr (apps/fgos/src/main.rs:110) is asserted by no Rust test (was DUP) | high |
| `test/cli/fgos-post-merge.test.mjs` | host | PARTIAL | apps/fgos/tests/knowledge_verbs.rs::every_recorded_knowledge_call_answers_what_the_node_cli_answered; invocation_root.rs::the_door_answers_every_policy_row… | not owned: linked-worktree root, no rewrite when unchanged, deterministic order | med |
| `test/cli/fgos-setup.test.mjs` | host | PARTIAL | cli_tests.rs::init_makes_the_machine_and_project_files_in_process_and_never_starts_node; distribution coexistence.rs (2 tests); git store_admission.rs | not owned: AGENTS.md never created, .codex untouched, locks dir created | med |
| `test/cli/fgos-workflow-propose.test.mjs` | host | PARTIAL | packages/workflow/rust/tests/propose.rs::every_recorded_classification_frame_validation_proposal_and_text_is_given_again, ::a_plan_that_breaks_its_contract_is_refused… | not owned: proposed lines accepted by real start round trip, "exactly one of --slices" | med |
| `test/cli/fgos-workflow.test.mjs` | host | PARTIAL | workflow_verbs.rs::start_refuses_a_bad_timeout…, ::every_writer_refuses_a_missing_case…; wiring/workflow.rs::a_prune_age_is_a_whole_number_of_days; proposer.rs; projection.rs | not owned: --context-ref persisted, --units conflicts, close of closed case, prune --apply | med |
| `test/cli/first-run-guide.test.mjs` | none | NODE-ONLY | — | three-place text consistency lint | high |
| `test/cli/run-verb.test.mjs` | host | PARTIAL | apps/fgos/src/wiring/unit_run_host/tests/run_unit.rs::a_read_only_unit_runs_end_to_end…, ::a_writing_unit_runs_under_its_custody…; core_unit.rs::run_request_is_built_from_flags… | not owned: binary-level exit 0 + envelope, Windows refusal | med |
| `test/cli/unknown-flag-rejection.test.mjs` | host | PARTIAL | apps/fgos/src/routing.rs::every_native_flag_list_is_the_manifest_parameters…, ::a_dir_spelled_with_an_equals_sign…; cli_tests.rs::an_unknown_flag_on_a_native_verb_writes_one_record… | not owned: sweep of every verb through the binary | med |

### rust-host (20 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/rust-host/closing-block.test.mjs` | fgctl | PARTIAL | packages/distribution/rust/src/init.rs (6 closing_block/status tests) | not owned: doctor → --fix → doctor tail, completed/degraded record | med |
| `test/rust-host/command-routes.test.mjs` | none | NODE-ONLY | — | scripts/explain-command-route.mjs | high |
| `test/rust-host/dev-host.test.mjs` | host (dev door) | NODE-ONLY | — | scripts/run-rust-dev-host.mjs | high |
| `test/rust-host/envelope-contract.test.mjs` | none | PARTIAL | apps/fgos/src/cli_presenter.rs::test_serialization_corpus_*, ::every_envelope_vector_is_what_the_presenter_prints_for_its_data | not owned: drift guard of Node generate-vectors.mjs | med |
| `test/rust-host/fgctl-init-activation.test.mjs` | fgctl | PARTIAL | packages/distribution/rust/tests/activation_lock_multiprocess.rs::a_held_activation_lock_refuses_and_a_killed_holder_frees_it_at_once | not owned: staged-manifest digest mismatch, stale tmp cleanup | med |
| `test/rust-host/fgctl-init-download-sources.test.mjs` | fgctl | PARTIAL | distribution fetch.rs::precedence_flag_over_env_over_version_over_pin_over_latest; shim.rs (3 tests) | not owned: verify/repair CLI wiring, Windows cmd e2e | med |
| `test/rust-host/fgctl-init-download.test.mjs` | fgctl | PARTIAL | distribution tests/fetch_download.rs (3 tests); init.rs::pin_tags_without_a_leading_v… | not owned: pin-mismatch download, error naming, init writes nothing | med |
| `test/rust-host/fgctl-init-preflight-tail.test.mjs` | fgctl | PARTIAL | distribution init.rs::preflight_never_executes_a_hostile_but_well_formed_candidate and siblings | not owned: nothing written after preflight failure, ready-degraded | med |
| `test/rust-host/fgctl-init.test.mjs` | fgctl | PARTIAL | activation_lock_multiprocess.rs (2 tests); workspace.rs::test_workspace_root_of_non_git_refused; init.rs::pin_override_* | not owned: full publish, idempotent rerun, runtime-json nulls, pin reconcile, fresh-clone init | med |
| `test/rust-host/fgctl-stage.test.mjs` | fgctl | PARTIAL | install_lock_multiprocess.rs; extract.rs (2); verify.rs (3); canonical.rs::test_refuse_dot_segment | not owned: quarantine, re-stage no-op, empty status, tar.gz success | med |
| `test/rust-host/fgctl-uninstall.test.mjs` | fgctl + host shim | PARTIAL | apps/fgctl/tests/uninstall_surface.rs (2 tests) | not owned: run through a real shim, golden freshness (the Rust file names this Node test as owner) | high |
| `test/rust-host/fgctl-upgrade.test.mjs` | fgctl | PARTIAL | distribution tests/pin_drift.rs::a_local_build_upgrade_never_writes_the_pin…; init.rs (2 tests) | most not owned: A→B upgrade/repair, quarantine, previousArtifactDigest, refusals, degraded tail | low |
| `test/rust-host/harness.test.mjs` | host | NODE-ONLY | — | Node parity harness | high |
| `test/rust-host/help-routes.test.mjs` | host | PARTIAL | apps/fgos/src/help.rs (3 tests); cli_tests.rs::test_leading_unlisted_option…, ::test_every_help_form_starts_no_node | not owned: help leaves dir untouched, --dir from shell function | med |
| `test/rust-host/internal-routes.test.mjs` | host | PARTIAL | internal_lock_routes.rs::protocol_and_usage_errors_fail_closed; distribution source_payload.rs::the_route_answers_one_ok_line… | not owned: run-supervisor routes through binary, attempt-step exit 70, internal absent from manifest | med |
| `test/rust-host/observe-store-lock.test.mjs` | host + addon | PARTIAL | packages/observe/rust/tests/store_lock_multiprocess.rs::a_taker_times_out_on_a_holder_that_never_releases; store_door.rs::a_write_while_another_process_holds_the_lock… | not owned: metrics case open wiring | med |
| `test/rust-host/release-targets.test.mjs` | none | NODE-ONLY | — | scripts/lib/release-targets.mjs | high |
| `test/rust-host/release-tree.test.mjs` | host (last test) | NODE-ONLY | (host case overlaps apps/fgos/tests/pack_route.rs::the_coding_prefix_execs_the_pack…) | Node builder | med |
| `test/rust-host/resource-check-door.test.mjs` | host | PARTIAL | apps/fgos/src/wiring/resource_check.rs::a_bad_plan_is_rejected…, ::a_good_plan_is_accepted… | not owned: human text lines, exit wiring | med |
| `test/rust-host/verb-parity.test.mjs` | host (none in practice) | NODE-ONLY | — | parity-cases/ absent: registers zero tests (dead file) | high |

### setup (14 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/setup/agent-hooks.test.mjs` | host (doctor --fix) + addon | PARTIAL | packages/distribution/rust/src/agent_hooks.rs tests (every_hook_row_runs_from_any_directory…, a_codex_or_agy_guard_passes…, prefilter vectors) | rg shim, prefilter; not owned: opt-in mailbox handlers, runner-worker inert, shim ownership, timeout cap | med |
| `test/setup/agent-wiring.test.mjs` | host (init, doctor --fix) | NEW-RUST | — | no match for untouched HOME after init + doctor --fix | med |
| `test/setup/agy-permissions.test.mjs` | host (doctor) | PARTIAL | apps/fgos/tests/cli_tests.rs::doctor_judges_the_execution_rows_in_the_host_without_node | rg agy-sub-homes-configured; not owned: CLI wiring of agy-permissions-configured | med |
| `test/setup/capability-catalog-doctrine.test.mjs` | host (config show) | NEW-RUST | — (tests 3-6 doc lint) | no match pane-labeling, behaviorPreserving, code:refactor | med |
| `test/setup/checks-doctor-config.test.mjs` | host (doctor) | PARTIAL | apps/fgos/tests/cli_tests.rs::doctor_without_node_judges_every_row…, ::doctor_starts_no_node_child; observe.rs::a_doctor_run_in_a_repository_with_no_setup_writes_nothing… | rg gateway-token, --pretty; not owned: --fix e2e, --fix --pretty, shared config never created | med |
| `test/setup/dir-resolution.test.mjs` | host (init, doctor) | NEW-RUST | — | no match for doctor/fix from a linked worktree | med |
| `test/setup/doctor-registry.test.mjs` | host (1 test) | PARTIAL | apps/fgos/src/wiring/doctor/mailbox.rs::a_record_with_no_hook_yet_passes…, ::an_answer_with_no_record_says… | rest is helper validators and doc lint (no Rust agent-claims-resolve) | med |
| `test/setup/git-mutation-census.test.mjs` | none | NODE-ONLY | — | git-one-door-scan.mjs | high |
| `test/setup/gitignore-docs-history-not-excluded.test.mjs` | none | NODE-ONLY | — | check-ignore lint | high |
| `test/setup/instruction-projections.test.mjs` | host (dependency, partly stubbed) | NODE-ONLY | — | scripts/lib/instruction-projections.mjs | med |
| `test/setup/outside-labels.test.mjs` | stub host | NODE-ONLY | — | scripts/lib/outside-labels.mjs | high |
| `test/setup/packaged-definitions.test.mjs` | host (1 test: agents list --dir) | NEW-RUST | — (tests 1-2 helper lint) | no Rust test reads the release source for duplicates | low |
| `test/setup/skill-wrappers.test.mjs` | none | NODE-ONLY | — | scripts/lib/skill-wrappers.mjs | high |
| `test/setup/yaml-parse-failures.test.mjs` | host (doctor --json) | PARTIAL | apps/fgos/src/wiring/doctor/workflow.rs::an_unparsable_definition_fails_every_row_that_reads_the_catalog_and_the_others_are_still_judged | rg unparsable; not owned: full run lists exactly the registry rows | med |

### runner (11 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/runner/assignment-enumerator-guard.test.mjs` | none | NODE-ONLY | — | JS-source lint | high |
| `test/runner/dead-vocabulary-guard.test.mjs` | none | NODE-ONLY | — | repo grep of retired symbols | high |
| `test/runner/dispatch-runtime-inspect.test.mjs` | none | PARTIAL | apps/fgos/tests/attention_definitions.rs::the_shipped_attention_definitions_flag_a_gone_head_and_a_stalled_plan_and_the_config_key_moves_the_threshold | rg head-gone, plan-no-progress; Rust proves behaviour, not the file-name == name structure; lead recheck: file name == def.name and row.kind == name are asserted only in Node (was DUP) | high |
| `test/runner/dispatch.test.mjs` | host (config show only) | NEW-RUST | — | no match agy-cli-bwrap, coding-classify-intake, pane-labeling; data lint of config-standard | high |
| `test/runner/execution/committed-config-login-stores.test.mjs` | host (config show) | PARTIAL | packages/execution/rust/src/runner_check.rs (rule; owner test not pinned) | rg credentialStore; not owned: store.use == command basename, id names no account | low |
| `test/runner/execution/run-brief-not-delivered.test.mjs` | host (run + fake herdr) | PARTIAL | packages/execution/engine/tests/unit_run.rs::a_lost_brief_is_still_launched_once_more_on_the_same_member, ::answers_to_a_provider_limit_match_what_node_made | rg briefNotDelivered; not owned: real pane receipt mapping, exit code 11 e2e | med |
| `test/runner/execution/unit-run-result-fixtures.test.mjs` | none | PARTIAL | packages/execution/rust/tests/core_loops.rs::the_golden_unit_results_carry_the_facts_the_outcome_rules_derive | rg unit-result.; not owned: per-outcome coverage, file naming, field shape | med |
| `test/runner/herdr-claude-invocations.test.mjs` | host (config show) | NEW-RUST | — | no match z-ai/glm, herdr-spawn claude rules in standard tests | med |
| `test/runner/herdr-provider-invocations.test.mjs` | host (config show) | NEW-RUST | — | no match no-daemon, omp-herdr-bwrap | high |
| `test/runner/runner-schema-vocabulary.test.mjs` | none (reads .rs text) | NODE-ONLY | — | no match runner.schema.yaml in Rust | high |
| `test/runner/worktree-ports.test.mjs` | addon (git, holder-lock) | PARTIAL | packages/git/rust/tests/safe_restore.rs::preview_is_read_only_and_apply_preserves…; inspect.rs::inspect_checkout_diffs_counts…; refs_remote.rs | rg baseline-dirty, stray-dirt, branch-in-use; not owned: checkoutBaseline refusals, create refused by rebase/bisect, detached HEAD kept | low |

### run-supervisor (9 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/run-supervisor/contracts-terminal.test.mjs` | none | PARTIAL | packages/run-supervisor/rust/tests/envelope_digest_vectors.rs::every_vector_matches_canonical_json_and_digest; packages/identity/rust/tests/attempt_writer_id.rs | rg envelope-digest.v1.json; not owned: envelope field/mode rules, orphan agreement, outcome subset | med |
| `test/run-supervisor/contracts-unit-state.test.mjs` | none | NODE-ONLY | — | no match unit-state.v1.json in Rust tests | high |
| `test/run-supervisor/contracts.test.mjs` | none | PARTIAL | envelope_digest_vectors.rs::every_vector_matches_canonical_json_and_digest, ::the_optional_lanes_field_has_one_canonical_form_with_a_null_ceiling | rg envelope-digest; not owned: id/version suffix, containment kinds, registry rows, enums, route argv | med |
| `test/run-supervisor/crash-matrix-adopt-resume.test.mjs` | host (run --resume, adopt) | PARTIAL | packages/run-supervisor/rust/tests/adopt_matrix.rs (per adopt state) | rg adopt; not owned: --resume through adopt to unit-summary, agent run once | low |
| `test/run-supervisor/direct-crash-matrix.test.mjs` | host | PARTIAL | supervise_crash.rs::a_supervisor_killed_midway_leaves_the_agent_running…; adopt_matrix.rs::adopt_a_lock_and_an_intent_without_an_envelope…; controller_launch.rs::a_second_attempt_lock_is_refused_by_name…; supervise_lifecycle.rs::the_cwd_lease_is_free… | rg abandoned-not-started, cwd_lease; not owned: cases 1 and 7d | med |
| `test/run-supervisor/resume-adopts.test.mjs` | host | PARTIAL | packages/execution/engine/tests/unit_run.rs::the_commit_operation_is_recorded_before_the_commit…; adopt_matrix.rs (partly) | no Rust match resume-in-progress, attempt-still-running; mostly not owned | med |
| `test/run-supervisor/terminal-crash-matrix.test.mjs` | host (fake herdr) | PARTIAL | supervise_terminal_fake_herdr.rs::a_full_lifecycle_launches_briefs…, ::a_supervisor_killed_after_the_brief… | rg abandoned-before-brief; not owned: controller SIGKILL after binding | med |
| `test/run-supervisor/terminal-cutover.test.mjs` | host (fake herdr, bwrap) | PARTIAL | supervise_terminal_fake_herdr.rs; gate_terminal_socket.rs; controller_launch.rs::an_attempts_writer_id_replaces…; transport_round.rs::a_private_home_that_cannot_be_provisioned… | not owned: codex writer-id argv, invocations[] vs flat, confined pane e2e | low |
| `test/run-supervisor/terminal-fallback.test.mjs` | host (fake herdr) | PARTIAL | unit_run.rs::answers_to_a_provider_limit…, ::a_pool_member_that_fails_to_start_is_followed…; terminal_vectors.rs::terminal_every_cli_vector_resolves_as_recorded | not owned: new pane per candidate, close of stopped pane, fallback commit, frameRemaining e2e | low |

### git (18 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/git/commit-parent-death.test.mjs` | addon | PARTIAL | git tests/recovery_matrix.rs::recovery_matrix_all_payload_kinds; scoped_commit_sync.rs::explicit_recovery_observes_signed_commit… | not owned: hook keeps lock custody after controller SIGKILL, commit-attempt-recovery-required | med |
| `test/git/e2e-consumer-noncoding.test.mjs` | host | NEW-RUST | — | workflow_verbs.rs has no detached-HEAD/no-origin run | med |
| `test/git/e3-census.test.mjs` | none | NODE-ONLY | — | e3-bench.mjs pure functions | high |
| `test/git/inspect.test.mjs` | addon | PARTIAL | git tests/inspect.rs::inspect_real_repositories_byte_paths_pages_and_optional_locks, ::every_non_separator_filename_byte_round_trips… | not owned: N-API marshalling, invalid-diff-bound, lastPathCommitTime | med |
| `test/git/land-recovery.test.mjs` | addon | PARTIAL | land_crash_matrix.rs::sigkill_at_every_acknowledged_wal_pin_cas_checkout_and_receipt_boundary and 3 more; land.rs::current_target_is_pinned… | not owned: acknowledgement-required, cleanup-deferred, live session blocking recovery | low |
| `test/git/land.test.mjs` | addon | PARTIAL | git tests/land.rs (6 named tests incl. real_merge_evidence_and_same_id_replay); land_crash_matrix.rs::ignored_store_collision…; packages/land/rust/tests/land.rs | not owned: addon session waits (land-call-pending, land-session-closed, land-session-required, land-wait-with-held-locks), land-main-handle-required | med |
| `test/git/lock-handover.test.mjs` | addon | NEW-RUST | — | already-registered, already-consumed only in node-addon/src/git/handover.rs; no CLOEXEC test | med |
| `test/git/native-load.test.mjs` | addon | PARTIAL | git tests/publication.rs; node-addon single_load.rs marker tests | not owned: native-door.mjs resolver/memo/symlink refusal, ports.v1.json listing, release resolution | low |
| `test/git/one-door.test.mjs` | none | NODE-ONLY | — | git-one-door-scan.mjs, git-spawn-match.mjs | high |
| `test/git/recovery.test.mjs` | addon | PARTIAL | git tests/recovery_matrix.rs::recovery_matrix_all_payload_kinds | not owned: git-operation-unknown for an id with no journal | med |
| `test/git/refs.test.mjs` | addon | PARTIAL | refs_remote.rs::target_attempt_survives_aba_and_never_reissues, ::late_raw_checkout_switch…, ::rebase_bisect_and_user_locked_worktrees…; inspect.rs::main_checkout_root_finds_the_main_checkout… | not owned: Refs lock-order-violation | med |
| `test/git/remote.test.mjs` | addon | PARTIAL | refs_remote.rs::pinned_remote_refuses_rewrites_and_repository_transport_config, ::atomic_push_rejection_leaves_every_target_unchanged, ::lost_remote_ack_preserves_attempt…, ::replaying_a_compacted_acknowledged_transfer… | fn names + pinned; config-unchanged assertion not confirmed line by line; lead recheck: the Node test asserts .git/config is byte-identical after push; no Rust test asserts that (was DUP) | high |
| `test/git/repository-config.test.mjs` | addon | PARTIAL | repository_config.rs::hooks_fill_empty_preserve_custom_diagnose_and_remove_only_owned | not owned: invalid-hooks-path for a relative path | high |
| `test/git/safe-restore.test.mjs` | addon | PARTIAL | safe_restore.rs (3 named tests) | not owned: not-descendant, already-acknowledged | med |
| `test/git/scoped-commit.test.mjs` | addon | PARTIAL | scoped_commit_sync.rs (5 named tests incl. literal_scoped_commit_real_hook_and_replay) | not owned: baseline-stale, post-hook fences, setsid drain, invalid-commit-message, commit-worktree-restore-required | low |
| `test/git/sync.test.mjs` | addon | PARTIAL | scoped_commit_sync.rs (4 named sync tests) | not owned: resolver bytes kept on abort, foreign staged resolver, rejected-open | low |
| `test/git/worktree-recovery.test.mjs` | addon | PARTIAL | worktree.rs::lock_naming_a_live_process_is_not_a_recovery_finding, ::lock_naming_a_dead_or_unparseable_or_reused_owner_stays_a_finding | not owned: missing-worktree-preserved, partial-admin-entry, advisories | med |
| `test/git/worktree.test.mjs` | addon | PARTIAL | worktree.rs (5 named tests incl. delivery_is_proven_by_tree_content…) | not owned: worker-state strip, live-cwd, invalid-session-id, non-dumpable warning | low |

### event-store (9 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/event-store/canonical-vectors.test.mjs` | addon | DUP | packages/canonical-json/rust/src/lib.rs::tests::shared_vectors | same canonical.v1.json vector file, same output asserted; only addon wiring left | high |
| `test/event-store/consumers.test.mjs` | none | NODE-ONLY | — (related registry_identity_layout.rs::shipped_registry_registers_every_manifest_consumer_as_loading_its_files) | rg consumers.v1.json; no Rust test of package.json files shipping or unique ids | high |
| `test/event-store/door-fixtures.test.mjs` | addon (via e3-bench.mjs) | NODE-ONLY | — | Node bench script argument handling | high |
| `test/event-store/door.test.mjs` | none | NODE-ONLY | — | git-one-door-scan.mjs | high |
| `test/event-store/facade.test.mjs` | addon | PARTIAL | config/rust/src/secrets_seam.rs::tests::a_declared_secret_held_only_in_the_project_file_is_masked…; event-store tests/append_recovery.rs::declared_secret_values_are_masked…; registry_identity_layout.rs::machine_identity_precedence_and_validation | not owned: admission-required, ownOrigin null, transient retry, GIT_* env scrubbing | med |
| `test/event-store/no-spawn-in-gate.test.mjs` | addon | NEW-RUST | — | read_in_gate tested for correctness only; nothing asserts zero process creation in the gate | med |
| `test/event-store/topologies.test.mjs` | addon | PARTIAL | registry_identity_layout.rs::layouts_and_linked_worktrees_share_common_root; git tests/inspect.rs::main_checkout_root_follows_relative_worktree_links… | not owned: bare+worktree, submodule store, cross-fs worktree, git-below-floor refusal | med |
| `test/event-store/triggers.test.mjs` | host | PARTIAL | apps/fgos/src/invocation_doors.rs::tests::a_failed_event_store_child_is_recorded…; packages/observe/rust/src/invocation_fault.rs::tests::an_identical_fault_records_once_per_interval… | file header names the owners; fn bodies read; lead recheck: the file is the declared binary-level wiring proof; its Rust owners are unit tests, so a binary test in apps/fgos/tests would replace it (was DUP) | high |
| `test/event-store/verbs.test.mjs` | host | PARTIAL | packages/git/rust/src/driver.rs::tests::nul_parsers_and_redaction_preserve_bytes | no match orphanBranches, aheadBehind, export_jsonl, no_push; most behaviour not owned | med |

### e2e (6 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/e2e/main-checkout-activity-beacon.test.mjs` | host (via Node hook) | PARTIAL | packages/holder-lock/rust/tests/beacon.rs (2 tests); apps/fgos/tests/internal_lock_routes.rs::the_beacon_modes_judge_write_and_clear…, ::shared_try_answers_free_or_held… | not owned: Node hook logic (guards, stub host fail-closed) | med |
| `test/e2e/main-checkout-borrow-hook.test.mjs` | host (via Node hook) | PARTIAL | internal_lock_routes.rs::borrowed_check_accepts_the_borrowed_description_and_refuses_a_sibling | not owned: hook logic (SIGKILL mid-borrow, stale FGOS_LOCK_FD, no host) | med |
| `test/e2e/main-checkout-lock-hook-worktree-commit.test.mjs` | host (via Node hook) | NODE-ONLY | — | resync drift, .fgos guards are hook code | med |
| `test/e2e/main-checkout-lock-hook.test.mjs` | host (via Node hook) | NODE-ONLY | — | fgw/* rule and beacon placement are .githooks/pre-commit code | med |
| `test/e2e/pre-commit-config-check.test.mjs` | host (via Node hook) | PARTIAL | cli_tests.rs::config_check_fails_on_a_fail_row_and_prints_the_row_without_the_value | not owned: hook runs check only for staged config, no-host warning | med |
| `test/e2e/root-file-guard-hook.test.mjs` | host (via Node hook) | PARTIAL | packages/convention/rust/tests/golden.rs::classify_golden_outputs_match_the_published_outcome_schema; apps/fgos/tests/context_engine.rs::check_with_paths… | not owned: hook fail-closed, merge skip, rule ordering | med |

### scripts (37 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/scripts/build-domain-registry.test.mjs` | addon (yaml) | NODE-ONLY | — | Node compile/check of compiled.json staleness; no Rust staleness test | high |
| `test/scripts/check-decision-citation-drift.test.mjs` | addon (git reads) | NODE-ONLY | — | no match citation.drift, citation_drift | high |
| `test/scripts/check-decision-codes.test.mjs` | none | NODE-ONLY | — | no match decision.codes, decision_code | high |
| `test/scripts/check-decision-supersession.test.mjs` | addon (yaml) | NODE-ONLY | — | "supersed" hits only host wiring | high |
| `test/scripts/check-hook-registrations-guarded.test.mjs` | none | NODE-ONLY | — | lints .claude/settings.json; agent_hooks.rs writes the guard, no lint test | high |
| `test/scripts/check-locked-decisions-heading-drift.test.mjs` | none | NODE-ONLY | — | no match heading.drift | high |
| `test/scripts/check-undefined-names.test.mjs` | none | NODE-ONLY | — | no match undefined.names, no-undef | high |
| `test/scripts/convention-conformance.test.mjs` | host (1 repo-wide test) | NODE-ONLY | — | cutoff/posture logic is Node; convention golden.rs owns rule matching only | med |
| `test/scripts/doc-health.test.mjs` | host (docs-index, decision-index --check) | NEW-RUST | — | knowledge_indexes.rs proves the generator, not that the committed index matches; 10 of 12 tests are Node rules | med |
| `test/scripts/domain-dirs.test.mjs` | none | NODE-ONLY | — | no match domain_dirs in tests | high |
| `test/scripts/fgos-shell-integration.test.mjs` | none (stub) | NODE-ONLY | — | shell integration script against a Node stub | high |
| `test/scripts/fs-safe.test.mjs` | none | NODE-ONLY | — | scripts/lib/fs-safe.mjs only | high |
| `test/scripts/full-suite-queue.test.mjs` | addon + host | PARTIAL | packages/holder-lock/rust/tests/multiprocess.rs::a_sigkilled_holder_frees_the_lock_at_once | Rust: kill frees lock. Node only: isHeavyRun, parent-holds wait, driver-unavailable message, CLI wiring | med |
| `test/scripts/git-one-door-declarations.test.mjs` | addon (git reads) | NODE-ONLY | — | no match one_door_scan | high |
| `test/scripts/herdr-cockpit-notify.test.mjs` | none | NODE-ONLY | — | pure functions | high |
| `test/scripts/install-git-hooks.test.mjs` | addon (RepositoryConfig) | PARTIAL | packages/git/rust/tests/repository_config.rs::hooks_fill_empty_preserve_custom_diagnose_and_remove_only_owned | rg hooksPath; Node only: package.json script, no-.git no-op, exit codes, fence-missing message | med |
| `test/scripts/is-main-module.test.mjs` | none | NODE-ONLY | — | Node helper | high |
| `test/scripts/list-doc-anchors.test.mjs` | none | NODE-ONLY | — | no match doc.anchors | high |
| `test/scripts/ort-static.test.mjs` | none | NODE-ONLY | — | no match ort_static | high |
| `test/scripts/prepare-release.test.mjs` | addon (git) | NODE-ONLY | — | no match prepare_release | high |
| `test/scripts/previous-release-tag.test.mjs` | none | NODE-ONLY | — | no match previous_release | high |
| `test/scripts/project-agents.test.mjs` | host (agents list) | PARTIAL | apps/fgos/tests/cli_tests.rs::agents_list_reads_the_project_and_the_payload_tiers_and_starts_no_node; packages/execution/rust/src/agents.rs::tests::a_rigor_off_the_scale_is_a_listing_problem; packages/agent-start-context/rust/tests/goldens.rs::every_agent_file_golden_is_composed_byte_for_byte_with_no_rule_in_it | rg agents list, rigor; Node only: name/tool-scope refusals, stamp-overwrite refusal, second-run fixpoint | med |
| `test/scripts/release-packaging.test.mjs` | none | NODE-ONLY | — | asset naming, checksums, workflow YAML lint, shell scripts | high |
| `test/scripts/run-rust-dev-host-staging.test.mjs` | addon + staged host file | NODE-ONLY | — | Node staging/prune logic | high |
| `test/scripts/run-test-canary.test.mjs` | none | NODE-ONLY | — | Node runner tooling | high |
| `test/scripts/run-tests.test.mjs` | addon (process door) | NODE-ONLY | — | Node runner, watchdog, leak guards | high |
| `test/scripts/rust-test-targets.test.mjs` | none (cargo metadata) | NODE-ONLY | — | Cargo target lint | high |
| `test/scripts/sandbox-git.test.mjs` | none | NODE-ONLY | — | no match sandbox_git | high |
| `test/scripts/stop-processes-inside.test.mjs` | addon (scan, signal) | NODE-ONLY | — (twin: packages/process/rust/tests/sweep.rs::a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside) | JS processesInside is a separate copy of Rust sweep.rs | med |
| `test/scripts/test-dep-recorder.test.mjs` | none | NODE-ONLY | — | Node preload recorder | high |
| `test/scripts/test-git-config-guard.test.mjs` | none | NODE-ONLY | — | Node guard | high |
| `test/scripts/test-proof-inventory.test.mjs` | none | NODE-ONLY | — | inventory lint | high |
| `test/scripts/test-shards.test.mjs` | none | NODE-ONLY | — | Node sharding | high |
| `test/scripts/test-timing.test.mjs` | none | NODE-ONLY | — | Node timing tool | high |
| `test/scripts/write-test-marker.test.mjs` | none | NODE-ONLY | — | no match write_test_marker | high |
| `test/scripts/write-wrapper-script.test.mjs` | none | NODE-ONLY | — | cli_tests.rs hit unrelated | high |
| `test/scripts/yaml.test.mjs` | addon (yaml) | PARTIAL | packages/yaml-doc/rust/tests/golden_parse.rs::parse_matches_the_golden_cases | Rust owns refusal rules, alias/depth limits; Node only: YamlParseError mapping, __proto__/NaN, frontmatter helpers | high |

### config (3 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/config/committed-config-render.test.mjs` | addon (config.check) | PARTIAL | packages/config/rust/tests/golden_docs.rs::doc_cases | Rust owns drift detection; not owned: committed .fgos/config.yaml is clean (repo lint); rg doc-drift, drift | med |
| `test/config/config-door.test.mjs` | addon (config.*) | PARTIAL | packages/config/rust/tests/golden_snapshot.rs, golden_init.rs, machine_files.rs, golden_migrate.rs::a_linked_worktree_lists_the_global_command_value… | rg config-write-confined, config-key-out-of-scope, unavailable-confined; not owned: napi wiring, ABI marker | med |
| `test/config/verify-regenerate-formats-rust.test.mjs` | none | NODE-ONLY | — | committed-config lint plus rustfmt | high |

### distribution (1 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/distribution/native-addon.test.mjs` | addon (staged, not driven) | NODE-ONLY | — | tests git-addon-stage.mjs, dev-host-manifest.mjs, release-artifact.mjs | high |

### docs (5 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/docs/agents-doctrine-anchors.test.mjs` | none | NODE-ONLY | — | doc lint | high |
| `test/docs/decisions-corpus-retired.test.mjs` | none | NODE-ONLY | — | repo lint | high |
| `test/docs/rul104-anchor-phrase.test.mjs` | none | NODE-ONLY | — | doc lint | high |
| `test/docs/rul11-anchor-phrase.test.mjs` | none | NODE-ONLY | — | doc lint | high |
| `test/docs/run-doors-doctrine.test.mjs` | host (test 1 only) | NODE-ONLY | — | asserts doctrine text; host only renders | med |

### githooks (2 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/githooks/census-drift.test.mjs` | none | NODE-ONLY | — | .githooks/pre-commit + git-one-door-scan.mjs | high |
| `test/githooks/event-layout.test.mjs` | none | NODE-ONLY | — | check lives in .githooks/pre-commit (Node) | high |

### helpers (4 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/helpers/config-fixture.test.mjs` | host (via readEffectiveConfig) | NODE-ONLY | — | tests the helper itself | high |
| `test/helpers/fixture-dir.test.mjs` | none | NODE-ONLY | — | Node fixture cleanup | high |
| `test/helpers/js-source-lexer.test.mjs` | none | NODE-ONLY | — | js-source-lexer.mjs | high |
| `test/helpers/process-tmp-root.test.mjs` | none | NODE-ONLY | — | Node helper | high |

### holder-lock (3 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/holder-lock/hot-lock-contract.test.mjs` | none | PARTIAL | packages/holder-lock/rust/src/hot_record.rs::tests (every_read_vector…, every_clear_vector…, the_paths_are_the_contracts_record_and_reclaim_lock) | rg hot-lock.v1.json; not owned: hot-mutex registry cross-check, error keys, timeouts, prose | med |
| `test/holder-lock/main-checkout-borrow-contract.test.mjs` | none | NODE-ONLY | — (behaviour exercised in apps/fgos/tests/internal_lock_routes.rs, packages/holder-lock/rust/tests/borrow_git.rs; no Rust test reads the contract text) | no match main-checkout-borrow.v1.json | high |
| `test/holder-lock/registry-contract.test.mjs` | none | PARTIAL | packages/event-store/rust/tests/registry_rows.rs::rust_paths_names_and_ranks_match_shared_registry; packages/config/rust/tests/lock_rows.rs::registry_rows_match_the_names_ranks_and_paths_of_the_crate; packages/process/rust/tests/judge_vectors.rs | rg lock-registry.v1.json; not owned: schema, unique names, rank order, other crates' rows, Windows port | med |

### identity (1 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/identity/mint-door.test.mjs` | host (identity mint) | PARTIAL | packages/identity/rust/tests/mint.rs::a_repository_without_a_remote_claims_against_its_own_ref; ::a_claim_starts_after_the_highest_number_the_documents_already_carry | rg d-adr, no remote, "mint"; not owned: CLI envelope {kind,id,number} | med |

### install (2 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/install/install-ps1.test.mjs` | none (fake fgctl.exe) | NODE-ONLY | — | no Rust match install.ps1 | high |
| `test/install/install-sh.test.mjs` | none (fake fgctl) | NODE-ONLY | — | no Rust match install.sh | high |

### observe (2 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/observe/invocation-fault-log.test.mjs` | host | PARTIAL | packages/observe/rust/src/invocation_fault.rs tests; apps/fgos/src/invocation_doors.rs::an_unrecorded_refusal_names_no_record…; apps/fgos/tests/cli_tests.rs::an_unknown_flag_on_a_native_verb_writes_one_record… | rg invocation-faults.jsonl, unknown_verb, concurrent; not owned: unknown-verb e2e, malformed worktree exit 4, concurrent appends, gitignore | med |
| `test/observe/observe-contracts-fixtures.test.mjs` | none | NODE-ONLY | (overlaps packages/observe/rust/tests/fixture_test.rs::test_observe_golden_fixtures) | fixture schema lint | med |

### plugins (1 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/plugins/terminal-skill-attach.test.mjs` | host (terminal-control attach) | PARTIAL | packages/terminal-control/rust/tests/core_rules.rs::attach_takes_only_a_pane_whose_shell_is_the_caller_or_one_of_its_ancestors | rg pane-not-owned; not owned: plugin-skill lint | med |

### repo (2 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/repo/ci-workflow-advisory-legs.test.mjs` | none | NODE-ONLY | — | CI YAML lint | high |
| `test/repo/tracked-shell-scripts.test.mjs` | none | NODE-ONLY | — | shebang lint | high |

### root (3 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/architecture.test.mjs` | host (authority model read only) | NODE-ONLY | — | Node checkDoors source scan; authority_model_checks.rs checks model shape only | med |
| `test/install-packaging.test.mjs` | none | NODE-ONLY | — | package.json files lint | high |
| `test/smoke.test.mjs` | none | NODE-ONLY | — | trivial runner check | high |

### skills (5 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/skills/distill-porting.test.mjs` | none | NODE-ONLY | — | distill scripts | high |
| `test/skills/fgos-clarifying.test.mjs` | none | NODE-ONLY | — | skill text lint | high |
| `test/skills/fgos-coding-knowledge.test.mjs` | host (knowledge verbs) | PARTIAL | apps/fgos/tests/knowledge_verbs.rs::every_recorded_knowledge_call_answers_what_the_node_cli_answered | rg attest, vectors; not owned: attest opens no topic/doc flow claim | med |
| `test/skills/fgos-mirror.test.mjs` | none | NODE-ONLY | — | render lint | high |
| `test/skills/fgos-supervisor-idle-lead.test.mjs` | none | NODE-ONLY | — | skill text lint | high |

### state (2 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/state/events-legacy-absence.test.mjs` | none | NODE-ONLY | — | repo absence lint | high |
| `test/state/fgos-logs-bucket.test.mjs` | none | NODE-ONLY | — | check-ignore lint | high |

### util (3 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/util/host-bin-path.test.mjs` | none | NODE-ONLY | — | host-bin.mjs resolver | high |
| `test/util/host-bin.test.mjs` | host (target only) | NODE-ONLY | — | Node invokeHost/resolveHostBin | high |
| `test/util/unique-tmp-tag.test.mjs` | none | NODE-ONLY | — | fs-safe.mjs | high |

### workflow (1 files)

| file | drives | verdict | owning Rust test(s) | how checked / what is not owned | conf. |
|---|---|---|---|---|---|
| `test/workflow/guide-schema.test.mjs` | host (workflow start) | PARTIAL | packages/workflow/rust/tests/definition.rs::every_shipped_workflow_carries_a_guide_and_rebuilding_it_yields_the_same_guide | rg normalize_guide, guide; not owned: frozen golden of steps-only definition through CLI | med |
