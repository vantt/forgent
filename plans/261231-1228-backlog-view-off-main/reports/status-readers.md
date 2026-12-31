# Readers of a status, and of a widen (phase 5)

Listed with `rg` for `frontmatter_status`, `read_plan(`, `plan_on_record`, `status:` readers, `plans/backlog`, `PendingStore` and
`effective_footprint` in `apps/fgos/src`, `packages`, `domains` and `scripts`. "Commit" is this phase's commit on the plan branch.

## Decides

| reader | decides what | moved by | proof |
|---|---|---|---|
| `head_relay.rs` `plan_text_of_head` | which plan a lead or planner name is | commit: `plan_status` (record, else file, never `ready` unrecorded) | `supervision_verbs::wrong_statuses_in_files` covers the same `plan_status` rule only through `supervisor plans`; no test drives the name lookup with wrong files (open) |
| `head_relay.rs` `task_of_head` (planner on a draft plan) | whether the planner gets the plan | commit: `plan_status` | no own test (open) |
| `head_relay.rs` `backlog_row_task` | what a head on a row reads, its domain | commit: record first, `fgos backlog show <id>` with no file | no own test (open) |
| `head_session/start.rs` `workflow_of` | the workflow the head runs | commit: record status of the plan or discussion | no own test (open) |
| `resource_check.rs` `read_portfolio` and `--plan` | which plans and phases claim paths | commit: `plan_on_record` | `wrong_statuses_in_files` |
| `supervision.rs` `HostPortfolio` `needsJudgement` of a refused plan | whether the supervisor must look | commit: the record only; `refused_ready_plan` removed | existing wake tests of `fgos-supervision` |
| `supervision.rs` `read_standing_facts` (rows of the newest order) | which orders are planned | commit: the record view | existing standing-order tests |
| `supervision.rs` `trunk_settled` / `discussion_source.rs` `settled` | which discussions want a planner | commit: `settled_on_record` | existing `discussion_source` tests for the unrecorded case; no test with a wrong marker (open) |
| `supervision.rs` `run_widen` phase status | whether a phase can still be widened | commit: recorded phase status | `portfolio::a_widen_is_judged_by_the_recorded_status_when_the_file_still_says_draft` |
| coding `plan/rules.rs` done source rows | refuses a ready plan | commit: `PlanPort::row_status` | `plan_check::a_ready_plan_citing_a_row_the_record_calls_done_is_flagged_by_the_row_id_whatever_the_row_files_say` |
| coding `authority/rows.rs` | whether an `exceptions` line cites a row | commit: tracked file, else the record through the host | `authority_check_verb::a_new_exception_line_without_a_backlog_row_fails_and_with_one_passes_and_prints_the_land_report_line` |

## Widen readers

| reader | moved by |
|---|---|
| `plan_on_record` (every supervision reader, `supervisor footprint`, `resource-check`) | `ArtifactFacts.widens`; `portfolio::the_widens_of_the_record_are_in_the_footprint_of_the_plan_read_on_record` |
| `unit_run_host/host.rs` `plan_effective_footprint` | `backlog_host::live_widens` |
| `backlog_checkpoint.rs` widen step, `text_with_pending`, `PendingStore` | removed |

## Only shows, validates, or already read the record

| reader | why it stays |
|---|---|
| `land.rs` `admitted_scope` | the footprint at the claim base on purpose; `running_plans` reads the record |
| coding `plan/rules.rs` other status rules | `lay_record` already lays the record over the file |
| `portfolio.rs` `portfolio check` and load (phase 6's file) | validates the word, or imports files |
| `observe_sources/plan_text.rs`, `doc_ticket.rs` | reporting only |
| `discussion_source.rs` history records | what the trunk said at each commit |
| `scripts/identity-ids-unique.mjs`, `check-backlog-reconciliation.mjs` | check the text of files; no status of work is decided |
| `supervision.rs` fast lane `row_markdown` | the row's Why and Done when; its status comes from `backlog show` |

## Not proven here

- `wrong_statuses_in_files` compares `supervisor plans`, `supervisor footprint` and `resource-check --portfolio` only. Claims (they read the
  record already), admission, a head start and a planner's name lookup are not driven by it.
- No test reads a widen on a second clone: a copied event store refused to open (`store-open-failed`). No test drives
  `plan_effective_footprint` of a unit run either; it calls the same `live_widens` the withdraw and footprint doors call.
- The repeat of a close is tested with a `blocked` row beside an open one; `paused` and `awaiting-human` take the same refusal path and have
  no case of their own.

## Left for other phases

- `head_claim.rs` (phase 6) still asks for the row's file when a head claims a row: a row with no file on this machine is refused at the
  claim, after the head's task now resolves from the record.
- Prose that still says a widen is pending until a checkpoint writes it: `packages/host-runtime/contracts/command-manifest.json`,
  `packages/run-supervisor/contracts/head-request.v1.json`, `core/skills/fgos-workflow/references/leading-a-plan.md`,
  `docs/platform/supervision/spec.md` sections 4.2 and 4.4.
- The keeper's repeat takes only plans created from 2026-12-09, the day the plan check started requiring `keepOpen` for rows a `done`
  plan leaves open. An older plan's open rows cannot be told from a lost close, so none is closed for it.
