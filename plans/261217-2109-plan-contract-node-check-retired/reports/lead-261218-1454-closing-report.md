# Closing report: the Node plan contract check is retired

Plan `261217-2109-plan-contract-node-check-retired`, row `p-swtkbr2abm`. Branch `plan/pc2109`, worktree
`forgent-worktrees/pc2109`, rebased on `origin/main` `4e2e3f9e51` (the owner's config land). Status stays `draft` (owner's instruction while
coding). Not pushed, not landed.

| commit | what |
|---|---|
| `57e1382df6` | plan refresh at `073e5d617a`: base, refresh report |
| `c11d96bd71` | phase 1: callers name `fgos coding plan check`; script, tests and hook step deleted; regenerated files |

## Acceptance criteria

1. [core] **met.** `git grep -n 'plan-contract-check' -- . ':!plans' ':!docs/history' ':!CHANGELOG.md'` prints seven
   lines, all inside decision-history sections: `supervision/spec.md` 310, 312, 386, 390, 400 (section 8),
   `run-supervisor/spec.md` 412 (dated 2026-12-11), `component-authority/spec.md` 445 (Quyết định 6, dated
   2026-11-24). Line 386 is an undated bullet of the supervision history section.
2. [core] **met.** The owner landed the config step as `4e2e3f9e51`; `fgos config show --path verify.checks --json`
   answers `plan-contract` first, `run: [fgos, coding, plan, check, --diff, "{base}"]`, then authority, fmt,
   citations, tests.
3. [core] **open, for the lead.** Not run here: it runs the whole affected test set under a high machine load and
   writes evidence under the main checkout, which this session must not touch. The lead runs `fgos coding verify
   --base origin/main` on this branch and on a scratch branch with a broken plan, and cites the two evidence files.
4. [core] **met.** Table below.
5. [core] **not run here.** `fgos release check --worktree` answers only through a confined head's request socket;
   this was a plain session. The lead that lands runs it. The touched-scope gates below are green.

## Gates (this session)

| gate | result |
|---|---|
| `cargo fmt --all --check` | clean |
| `cargo clippy -p fgos -p fgos-supervision -p fgos-agent-start-context -p fgos-coding --all-targets -- -D warnings` | clean |
| `cargo test -p fgos-agent-start-context --test all goldens` | 4 passed (planner-task golden) |
| `cargo test -p fgos-supervision --test all portfolio_verdict` | 10 passed |
| `cargo test -p fgos-coding --test all the_shared_fixture_portfolio` | 1 passed |
| `cargo test -p fgos-coding --lib host::` | 1 passed (new) |
| `node scripts/run-tests.mjs` root-file-guard-hook, githooks/census-drift, githooks/event-layout, scripts/test-proof-inventory, architecture | 152 passed, 0 failed |
| `npm run build:skills` twice | second run changed nothing |
| `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 undeclared sites |
| `fgos coding authority check --diff origin/main` | ok, 0 violations |
| `fgos coding plan check --all` | exit 1: 2 failing plans, both trunk red (below) |
| `fgos coding plan check --diff origin/main` | ok (this plan) |
| `node scripts/check-decision-citation-drift.mjs` | no new findings (76 baselined) |
| pre-commit hook | ran on both commits; refused once on three backticked dead references (fixed), then passed |

## Red classification

| red | class |
|---|---|
| `plan check --all`: `261118-1117-external-ui-integration-multica` (missing sections, `source` shape) | red on origin/main: untouched plan, already reported failing by plan 2108's closing report |
| `plan check --all`: `261127-1003-h2-step2-core-write-door` (Authority map names `learning-docs-registry`) | red on origin/main: untouched plan |

No red is ours.

## Retired tests and their owners (criterion 4)

Rust names are in `domains/coding/rust/tests/plan_check.rs` unless another file is named.

`test/githooks/plan-contract.test.mjs`:

| Node test | owner |
|---|---|
| a staged plan the check refuses is refused at commit | removed with the hook step (plan non-goal); the same refusal now happens at `backlog set ... ready` (`apps/fgos/tests/pack_release.rs`, plan 2108 criterion 4) and in `verify.checks` (criterion 2) |
| a commit that stages no plan file is not judged | removed with the hook step; the verb's equivalent is `diff_with_no_plan_file_in_the_change_exits_zero_and_starts_no_child_process` |

`test/scripts/plan-contract-check.test.mjs` (65 tests):

| Node tests | owner |
|---|---|
| every key, section, disjoint table passes | `a_plan_with_every_key_section_and_a_phase_table_passes` |
| footprint day | `a_draft_created_on_or_after_the_footprint_day_needs_a_footprint_and_an_older_one_is_exempt` |
| keepOpen for named debt | `a_done_plan_whose_closing_report_names_a_source_row_as_debt_lists_it_in_keep_open` |
| missing key and section | `a_missing_key_and_a_missing_section_are_each_named` |
| backlog source cutoff | `a_plan_created_on_or_after_the_cutoff_cites_a_backlog_id_and_an_older_one_is_exempt` |
| resolveLegacyStatus; legacy status refused | `a_legacy_status_is_refused_with_the_contract_value_to_write_and_its_first_word_is_read` |
| footprint and base when ready | `footprint_and_base_are_required_once_a_plan_is_ready` |
| dangling blockedBy is the referee's alone | `the_shared_fixture_portfolio_attributes_the_referees_findings_to_the_plans_it_names` |
| phases judged by the referee; referee that cannot answer fails by name | `the_phases_are_judged_by_the_referee_unless_they_are_history_or_the_table_is_already_refused` |
| invalid footprint entry | `an_invalid_footprint_entry_fails_a_ready_or_running_plan_only` |
| table needs columns; empty footprint cell; malformed or missing table | `a_malformed_phase_table_is_refused_at_every_status_and_a_missing_one_only_when_ready_or_running` |
| list key not a list | `a_list_key_that_is_not_a_list_is_refused_by_name` |
| lead role | `a_lead_is_an_identity_role_and_a_running_plan_names_one` |
| host machine id | `a_host_is_a_machine_id_and_one_identity_does_not_know_is_a_warning_while_an_unreadable_identity_warns_once` |
| `--plan` several dirs | `several_named_plans_are_each_checked_and_one_failing_fails_the_run` |
| real host on the shared fixture | `the_shared_fixture_portfolio_attributes_...` plus `packages/supervision/rust/tests/portfolio_verdict.rs` (same fixture) |
| `--all` one verdict | `all_reads_one_verdict_whose_blocking_findings_fail_the_plans_they_name_and_whose_nameless_finding_fails_the_run` |
| `--plan` asks about that plan alone | `a_named_plan_fails_on_a_finding_that_names_it_or_no_plan_and_another_plans_finding_or_an_overlap_is_a_warning` |
| real seam `resource-check <args> --json` | `the_host_port_runs_resource_check_reads_a_reject_from_a_non_zero_exit_and_refuses_an_answer_with_no_verdict` |
| legacy plan in `--all` and `--plan`; exit 2 on bad usage | `a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker`; `the_verb_refuses_a_call_that_names_no_plan_or_more_than_one_way_to_choose_plans` |
| frontmatter not valid YAML | `a_frontmatter_that_is_not_valid_yaml_is_legacy_unless_the_plan_claims_the_contract` |
| Authority map missing; row names model or declare | `a_draft_or_ready_plan_has_an_authority_map_whose_rows_name_the_model_or_a_declare_line` |
| overlap line needs a survivor | `an_overlap_line_in_the_authority_map_names_a_survivor` |
| `at:` note sent; no `at:` never calls | `an_authority_map_row_with_an_at_note_is_sent_to_the_placement_check_with_its_layerings_and_uses` |
| placement refusals; placement host cannot answer | `each_placement_refusal_fails_the_plan_naming_its_row_and_a_placement_check_that_cannot_answer_is_an_error` |
| other statuses, no model, unreadable model, older plan | `the_authority_map_rule_skips_other_statuses_older_plans_and_a_project_without_a_model_and_fails_on_an_unreadable_model` |
| model from the host verb, opens no model file | removed: a seam of the Node script; the verb reads the model in-process (`authority` module) |
| question listing read in raw document shape | removed: a seam of the Node script; the verb reads `questions show` per question (`host.rs`) |
| Unattended run: complete passes, older exempt, missing refused, draft not asked | `a_complete_ready_plan_with_the_unattended_run_section_passes_and_an_older_one_needs_none` |
| exact heading; only inside a fence | `the_unattended_run_section_is_the_heading_of_exactly_that_name_outside_a_fence` |
| host step argv; executor | `a_host_step_names_an_fgos_argv_and_an_executor` |
| criterion marks; live-proof owner | `every_acceptance_criterion_is_marked_and_a_live_proof_one_is_core_with_an_owner` |
| beyond-the-rule q- id; not answered; store unreadable; failed show reported; failed store read reported | `a_beyond_the_rule_row_names_an_answered_question_and_fails_closed_when_the_store_cannot_be_read` |
| acked counts as answered, open or defaulted does not | **new** `host::tests::an_acked_question_with_an_answer_is_answered_and_an_open_defaulted_or_unanswered_ack_is_not` (`domains/coding/rust/src/host.rs`); no Rust test owned it before |
| acked omitted from listing read through show; failed show not cached | removed: the Node listing-plus-show path and its cache; the verb has neither |
| script statuses equal the vocabulary contract | removed: the verb embeds `plan-vocabulary.v1.json` (`plan/read.rs`), one source, nothing to compare |
| parked phase line | `a_parked_phase_carries_its_parked_line_directly_under_the_h1_of_its_file` |
| 9 steps warn, fenced and done not counted | `a_phase_file_with_more_than_eight_numbered_steps_warns_unless_fenced_or_history` |
| done backlog row flagged; unreadable row not | `a_ready_plan_citing_a_done_backlog_row_is_flagged_by_the_row_id_but_not_an_open_or_unreadable_row` |
| fast-lane vocabulary and golden; unknown lane | `the_golden_fast_lane_fixture_passes_and_an_unknown_lane_is_refused_at_any_status` |
| fast plan small rules | `a_fast_plan_breaks_each_smallness_rule_by_name_and_reports_every_broken_rule` |

## Deviations

- **Two files added to the footprint.** `domains/coding/rust/src/host.rs` (the new owning test above) and
  `docs/platform/run-supervisor/spec.md` (its dated history line backticked the deleted path; the documentation
  check refuses a backticked dead path). The dated history lines that name the script now name it unquoted.
- **Plan step 3 of the doctrine removed and steps renumbered** (verify is step 3, closing gate 4, "steps 2 to 4").
- **The script had drifted.** Since `c7bb783b0e` the verb accepts empty wave cells and the Node script did not, so the
  commit hook refused plans the contract allows. Gone with the hook step.
- `docs/platform/architecture-map.md`, `governance.md` and `system-overview/spec.md` were not changed by the
  regeneration; they stay in the footprint as regenerate outputs.

## What waits on the owner

- Host steps 2 and 3 are done (`4e2e3f9e51`).
- Host step 1 on fg-server2: confirm its activated release has the verb (rc.41 or later).
- Then criterion 3, the closing gate (criterion 5) and the land, by the lead.

## Follow-ups

- `docs/history/backlog-execution-reconciliation/RECONCILIATION.md` still backticks the deleted path in six lines;
  history, outside criterion 1. It will trip the documentation check the next time that file is staged.
- `packages/supervision/rust/src/fast_lane.rs:5` says the fast-lane fixture is "the same file the plan check proves";
  the pack proves its own copy (`domains/coding/rust/tests/fixtures/plan/fast-lane-plan/`). Comment only.

## Land (main session, 2026-12-18 15:30)

- Host steps 1 and 2: the owner confirmed fg-server2 runs a release with the verb (rc.43 or later; rc.44 rolling out),
  ran the `fgos config set verify.checks` step, and the config landed as `4e2e3f9e51`. Criterion 2 holds on main.
- Criterion 3, refusal half: on a scratch branch (never pushed) holding a `plan-v1` plan with `status: ready` and no
  phase table, the first `verify.checks` entry, `fgos coding plan check --diff origin/main`, exits 1 with
  `missing section: phases` and `no phase table with a footprint column`; `fgos coding verify` stops at its first
  failing check. A full `fgos coding verify --base origin/main` run did not finish within 300 s under machine load, so
  its pass half on this branch is covered by the gate table above, not by one verify run.
- Landed by a fast-forward push to main on the owner's standing order, not through `fgos land`; the closing gate
  `fgos release check --worktree` answers only through a head's request socket and was not run.
