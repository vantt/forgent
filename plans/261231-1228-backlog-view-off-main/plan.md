---
contract: plan-v1
title: "Backlog facts and text live in the record, any head closes its own work, and main keeps a dated print"
status: draft
blockedBy: []
footprint:
  - plans/261231-1228-backlog-view-off-main/**
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/**
  - apps/fgos/tests/**
  - packages/work-item/contracts/**
  - packages/work-item/rust/src/**
  - packages/work-item/rust/tests/**
  - packages/supervision/rust/src/pending.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/discussion_source.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/questions/contracts/question-event-payloads.v1.json
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/src/refcheck.rs
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/land/rust/tests/land.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/components.yaml
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/config/contracts/fixtures/**
  - core/config-standard/scheduler.yaml
  - core/config-standard/backlog.yaml
  - core/config-schema/**
  - core/instructions/writes-to-main.md
  - core/instructions/work-item-door.md
  - core/skills/**
  - domains/coding/rust/src/plan/rules.rs
  - domains/coding/rust/src/plan/port.rs
  - domains/coding/rust/tests/plan_check.rs
  - domains/coding/skills/**
  - docs/platform/work-state/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/land/spec.md
  - docs/platform/git/spec.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/system-overview/spec.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - changelog.d/261231-1228-backlog-view-off-main.md
source:
  - discussion:ds-qrbrstb7ej
  - plans/discussions/ds-qrbrstb7ej-backlog-view-off-main/DISCUSSION.md
  - p-e5hfbk7yuj
created: 2026-12-31
base: 7d4d629573ddcc90f617606fa453c5b164a4c056
host: fg-server-sqs7es
---

# Backlog view off main

Mode: high-risk. Flags: stored event format, lock and land path, permissions and sandbox, a one-time data copy, existing covered behaviour,
more than three components. A smaller lane would hide the format and the data copy.
`impact-analysis: full` by the gate (tool present); not used here, callers were found with `rg` and are named per phase. A lead that uses
it cross-checks with `rg`.

D1 to D5 below are the decisions of [the discussion](../discussions/ds-qrbrstb7ej-backlog-view-off-main/DISCUSSION.md), section 4. None is
reopened. The owner named fg-server as the machine that runs this plan (2026-12-31), hence `host`.

## Outcome

Any agent, on any machine, from inside its sandbox, closes its own work with one write to the record, and nothing waits for a rendered file.
The text of a backlog row lives in the record. Main still holds a readable, dated copy, printed a few times a day by the scheduler.

## Facts found while planning

| Fact | Where | What it decides |
|---|---|---|
| A release that meets an unknown event **kind** refuses every backlog read (`work-item-event-unreadable`); an unknown **field** of a known kind is ignored | `kept_rules.rs` `work_item_event`, `kept.rs` `unreadable_row`; no `deny_unknown_fields` in `model/event.rs` | All new facts are optional fields of existing kinds, so a machine still on the old release keeps working |
| An event whose `baseVersion` is not the current one is dropped by the fold | `view.rs` `apply_converging` | A note appended on two machines at once would lose one; appends need their own fold rule |
| The store writes a list of events in one transaction | `Decision::Write(Vec<EventInput>)`; `identity_log.rs` passes one | Closing a plan with its rows is one append of several events; no new kind |
| Every read of the view loads all kept rows | `backlog_host.rs` `current` | Row text (3.1 MB) goes into a second fold of the same ledger, read by row id |
| 2,093 row files, all with `# Why`, `# Done when`, `# Notes` once and in that order, no text before them, no unclosed fence | counted 2026-12-31 | The copy is mechanical; other `# ` sections go to the end of the notes as `## ` |
| `source`, `keepOpen` and the plan's status are read from the main checkout's files | `portfolio.rs` `citing_of` | Status must come from the record; the lists from origin's tip |

**Prior art.** The checkpoint and the reverse load came with the work-item record (D-ADR0087), so that hand edits of files were not lost.
`f57137c2a6` later let heads run the checkpoint themselves, and `changelog.d/261230-2139-checkpoint-plan-and-rows-together.md` made a plan and its rows land
together. Both treat the symptom. Reused here: `render_index`, `render_item_over`, `archive_moves`, `plan_on_record`, `run_land`, `create_worktree`, the
scheduler's built-in job table, the stdin field of a head's window frame (`head_request.rs` `window_stdin`). Missing: text in events, a guard between two
printers, a print outside the main checkout.

## Approach

**Chosen.**

1. *Facts and text in existing kinds (D2, D5).* `work-item.created` gains optional `text` (`why`, `doneWhen`, `notes`). `work-item.facts-set` gains optional
   `text` (whole sections, each with the previous text) and `noteAppend`. `work-item.artifact-host-set` gains optional `widen` (`add` or `withdraw`: phase,
   paths, reason); the kind's name does not fit well, but a new kind would stop the other machine's backlog until it is upgraded. Replacing a sentence is
   resolved at the door into the section's new text, on the current version.
2. *Append rule.* An append on the current version is an ordinary accepted event. An append on a stale version still adds its text and does **not** move the
   version, so an old release, which drops it, keeps the same version chain. The key makes a replay harmless.
3. *One write closes a plan.* `set plan:<dir> --status done` reads `source` and `keepOpen` of `plan.md` at origin's tip, checks every row, and appends the plan's
   status and each row's status together; the append's guard checks every base again. One row that cannot close refuses all and is named.
4. *Decisions read the record.* `citing_of` lays the recorded status over the files, and every reader of the discussion's section 3, row 8, moves with it.
5. *Print (D1, D3).* `fgos backlog print` works in a private worktree on a branch cut from origin's tip and lands it with the ordinary squash branch land.
   - The index carries a marker: the print time and the record positions it was printed from. A printer whose positions do not cover the marker's skips.
   - Content equal apart from the marker prints nothing.
   - A row file is written only when the record holds that row's text, and only when main's copy is what the last print wrote (compared in git with the last
     commit that changed the marker). A hand-edited file is named and left alone.
   - A broken row is printed with a warning in its own file and stops no other row.
6. *What a print never touches (D4).* `plan.md` and `DISCUSSION.md`. The index shows the live state (status, holder, machine) of every plan and discussion that has
   not ended. The author's last land carries the final status line. A planner has no branch, so `ready` stays a fact, shown in the index.
7. *The copy of old text (D5).* `fgos backlog import --text` copies the row files and this machine's pending row files into the record: idempotent, one event per
   row, then each row is rendered in memory and compared. The only accepted difference is `# ` lowered to `## `. A row with no text in the record is never printed
   over, so the order of machines does not matter. `backlog set` on a row not yet copied copies that row first, so no agent waits for the copy.

**What is code and what is guidance.** Code: the atomic close, the text commands, the print and its guards. Guidance: when to close, ask or land.
Configuration: how often to print (`backlog.print.intervalSec`, default 14400, which gives at most 6 a day) and whether (`backlog.print.enabled`, default true).

**Rejected.**

- *New event kinds.* Cleaner names, but a machine not yet upgraded refuses every backlog read.
- *Row text in the kept view.* Every `show` and `query` would load 3 MB more.
- *Building the tree in git without a worktree.* A second publishing path beside `land`; the discussion chose to try the ordinary branch land first.
- *Print copies missing text by itself.* D3 says print imports nothing.
- *Several plans.* The steps are one chain over the same five files; splitting adds merges, not parallel work.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| Row text lost or changed by the copy | high | phase 10 copies the real row files into a scratch store and compares every row; a deliberately broken row is reported and its file untouched |
| The old release on the other machine stops or diverges | high | phase 2 folds a stream with the new fields using the event model of `base` and compares versions, statuses and claims |
| A print dies halfway, an older machine wins, or a print blocks another land | high | phase 3, before anything is built on it: stop at each step, two stores with different positions, a branch editing `plan.md` |
| A close is half done | high | phase 4: a row that cannot close, and a write between the check and the append |
| A decision still reads a file | medium | phases 5 and 10: every status line in the files set to a wrong value, same answers |
| Two writers of row text during the change | medium | the sandbox writes of `plans/backlog/*` go in the same land as the text commands |
| A print holds the merge slot too long | medium | live measure, criterion 14 |

## Acceptance criteria

Numbers 1 to 18 are the discussion's; 19 is the live run of the copy.

1. [core] From a head's sandbox, closing a plan closes its rows in one write; if one row cannot close, nothing changes and the refusal names it. `cargo test -p fgos --test backlog_door close_plan`
2. [core] A row made on one machine shows its full text on the other with no file on main. `cargo test -p fgos --test backlog_door text_on_the_other_machine`
3. [core] No decision reads a status from a printed file: with every status in the files made wrong, the commands answer the same. `cargo test -p fgos --test supervision_verbs wrong_statuses_in_files`
4. [core] Stopping the print at any step leaves `git status` of the main checkout unchanged and the next land runs. `cargo test -p fgos --test backlog_print stopped_at`
5. [core] One broken row does not stop the others from printing. `cargo test -p fgos --test backlog_print broken_row`
6. [core] A machine with an older record does not overwrite a newer print. `cargo test -p fgos --test backlog_print older_record`
7. [core] A clone without fgOS shows the index, every row's text, the state of plans and discussions, and the print time. `cargo test -p fgos --test backlog_print plain_clone`
8. [core] No code, permission or guidance calls `fgos backlog checkpoint`. The search of phase 10 step 2 finds only decision history in the specs, each line listed in its report.
9. [core] A print never makes the land of a branch that edits `plan.md` or `DISCUSSION.md` refuse `land-base-overlap`. `cargo test -p fgos --test backlog_print authored_files`
10. [core] A running plan whose `plan.md` has no `lead` line passes the plan check. `cargo test -p fgos-coding --test all record_holder`
11. [core] Notes appended on two machines at once are both kept; after a text change the previous text can be read. `cargo test -p fgos-work-item text`
12. [core] A discussion just made and not on main has its status, source row and holder readable on the other machine. `cargo test -p fgos --test all new_discussion_on_record`
13. [core] A discussion can be put up for approval before its branch is on main; after `Approve` it lands once, and merging main into the branch does not void the approval. `cargo test -p fgos --test questions_verb approved_commit`
14. [core][live-proof: supervisor] In the 7 days after activation: at most 6 prints a day per machine, and a p50 merge-slot hold of at most 6 seconds per print.
15. [core] No file is printed over until the text of its row matches the old file, rows pending on another machine included; the only accepted difference is `# ` lowered to `## `. `cargo test -p fgos --test backlog_print unmatched_text` and the corpus proof of phase 10.
16. [core] Replacing a sentence, appending a note and rewriting a section are one command each with no draft file; text with backticks, `$`, tables and code blocks reads back unchanged. `cargo test -p fgos --test backlog_door text_commands`
17. [core] Replacing a sentence another machine already changed is refused, changes nothing and shows the current text. `cargo test -p fgos --test backlog_door sentence_moved`
18. [debt-ok] A row over about 10 KB gets a reminder and is still written; one section can be read alone. `cargo test -p fgos --test backlog_door long_row`
19. [core][live-proof: supervisor] `fgos backlog import --text` ran on both machines after activation, with 0 rows unmatched.

## Non-goals

- Merging the changes of two machines automatically (`p-4cstmijshx`); redesigning supervision (`p-zhrxtog5j2`).
- A fast lane an agent opens itself, one approval instead of two, a planner worktree, a queue in the request door.
- A separate view branch (D1). Rewriting links when a closed row moves to the archive.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Row text, note appends and widens as facts | work-item | optional fields of existing kinds |
| Second kept fold for row text | work-item | same ledger, declared in its event-streams contract |
| Closing a plan with its rows | work-item | inside the existing `set` door |
| `fgos backlog print` | work-item | survivor: work-item; retired: apps/fgos/src/wiring/backlog_checkpoint.rs |
| Publishing the print | land | the ordinary branch land; no new git operation |
| The timed print | scheduler | one row in `scheduler.builtinJobs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Stop printing running facts into authored files](phase-01-stop-second-writer.md) | - | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/work-item/rust/src/render/artifact.rs, packages/work-item/rust/tests/render/artifact.rs, domains/coding/rust/src/plan/rules.rs, domains/coding/rust/src/plan/port.rs, domains/coding/rust/tests/plan_check.rs | 1 | draft |
| 2 | [Text and widens as facts of the record](phase-02-facts-in-the-record.md) | - | packages/work-item/contracts/work-item-events.v1.json, packages/work-item/contracts/work-item-event-streams.v1.json, packages/work-item/rust/src/lib.rs, packages/work-item/rust/src/model, packages/work-item/rust/tests/model, apps/fgos/src/wiring/kept_rules.rs | 1 | draft |
| 3 | [Prove the print end to end, thin](phase-03-print-slice.md) | - | apps/fgos/src/wiring/backlog_print.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/backlog_print.rs, apps/fgos/Cargo.toml, plans/261231-1228-backlog-view-off-main/reports/print-slot-hold.md | 1 | draft |
| 4 | [Close a plan and its rows in one write](phase-04-atomic-close.md) | 1, 2 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/identity_log.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/value_signals.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/portfolio_check.rs, packages/work-item/contracts/work-item-refusals.v1.json | 2 | draft |
| 5 | [Every decision and widen reads the record](phase-05-readers-and-widen.md) | 4 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/resource_check.rs, apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/src/pending.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/discussion_source.rs, packages/supervision/rust/tests/portfolio.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/supervision_verbs.rs, plans/261231-1228-backlog-view-off-main/reports/status-readers.md | 3 | draft |
| 6 | [Row text through the backlog door](phase-06-text-doors.md) | 4 | apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-refusals.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/run-supervisor/rust/tests/head_request.rs | 3 | draft |
| 7 | [Approval on the branch, a discussion on record at birth](phase-07-approval-on-branch.md) | 5, 6 | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/head_relay.rs, packages/questions/contracts/question-event-payloads.v1.json, packages/questions/rust/src/usecase.rs, packages/questions/rust/src/refcheck.rs, packages/run-supervisor/rust/src/head_relay.rs, apps/fgos/tests/questions_verb.rs, apps/fgos/tests/head_session.rs | 4 | draft |
| 8 | [The print replaces the checkpoint](phase-08-print-replaces-checkpoint.md) | 3, 7 | apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring, apps/fgos/tests, packages/work-item/contracts, packages/work-item/rust/src/render, packages/work-item/rust/tests/render, packages/supervision/rust/src/pending.rs, packages/supervision/rust/tests/portfolio.rs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/holder-lock/contracts/lock-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/land/rust/tests/land.rs, packages/distribution/contracts/doctor-registry.v1.json, packages/component-authority/model/components.yaml, packages/config/contracts/fixtures, core/config-standard/scheduler.yaml, core/config-standard/backlog.yaml, core/config-schema | 5 | draft |
| 9 | [Guidance and specs](phase-09-guidance-and-specs.md) | 7 | core/instructions/writes-to-main.md, core/instructions/work-item-door.md, core/skills, domains/coding/skills, docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/land/spec.md, docs/platform/git/spec.md, changelog.d/261231-1228-backlog-view-off-main.md | 5 | draft |
| 10 | [Integration and the corpus proof](phase-10-integration.md) | 8, 9 | plans/261231-1228-backlog-view-off-main/reports, .agents/skills, .claude/skills, plugins/fgOS/skills, .fgos/instructions/effective/rules.json, AGENTS.md, packages/agent-context-engine/shipped/core-rules.json, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/system-overview/spec.md | 6 | draft |

**Land points.** Two: after phase 1, which stands alone and removes the known cause of `land-base-overlap` on discussions, and once at the end. Between them the plan
branch holds the change.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the plan branch, after phase 1 and at the end | fgos land 261231-1228-backlog-view-off-main/plan | lead |
| open the row that carries criteria 14 and 19 | fgos backlog add --input - | lead |
| after activation, copy the row text, once on each machine | fgos backlog import --text | supervisor |

### Cleanup

Standing rule. The print's private worktree belongs to the print: each run removes its own, and one a dead run left.

### Beyond the rule

| item | question |
|---|---|
| After activation the text of about 2,090 backlog rows is copied into the record and the record becomes the original. Going back later means printing once, then reverting. | asked with the plan's approval |

### Split

One change on one plan branch with one early land for phase 1: staged releases would need two writers of the same text side by side, which is the fault being removed, and a tested way back exists (Risks and rollback).

## Owner questions

- The approval question of this plan (stage `approve-end-state`), which carries the item under Beyond the rule.

## Reality check

Reader: pending; a fresh reader and a red team follow the draft land.
Worst case: pending.
Not checked: pending.

## Risks and rollback

- **Before activation**: revert the land; nothing outside git changed.
- **After activation, before the copy**: run `fgos backlog print` so rows added meanwhile are on main, then activate the previous release. It ignores the new fields.
- **After the copy**: run `fgos backlog print` so main holds all current text, activate the previous release, revert the land. The old release reads the files again.
- **A wrong print on main**: revert that commit and set `backlog.print.enabled` to false until the fault is fixed; the record is untouched.
- **The other machine lags**: it keeps reading and writing facts. Its old checkpoint may refuse over a new row that has no file, as it does today.
- **Overlap**: `261229-1246-waiting-head-hears-a-continued-run` (ready) edits `supervision.rs`, `backlog_checkpoint.rs` and `lifts.rs`. Whoever lands second merges; no order is needed.
