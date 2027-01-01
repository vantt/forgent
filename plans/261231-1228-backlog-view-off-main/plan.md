---
contract: plan-v1
title: "Backlog facts and text live in the record, any head closes its own work, and main keeps a dated print"
status: running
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
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/src/refcheck.rs
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/**
  - packages/agent-start-context/goldens/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/land/rust/tests/land.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/component-authority/model/components.yaml
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/config/contracts/fixtures/**
  - core/config-standard/scheduler.yaml
  - core/config-standard/backlog.yaml
  - core/config-standard/sessionRotation.yaml
  - core/config-schema/**
  - core/instructions/writes-to-main.md
  - core/instructions/work-item-door.md
  - core/instructions/head-start-ritual.md
  - core/skills/**
  - domains/coding/rust/src/plan/rules.rs
  - domains/coding/rust/src/plan/port.rs
  - domains/coding/rust/tests/plan_check.rs
  - domains/coding/rust/src/authority/rows.rs
  - domains/coding/rust/src/authority/verb.rs
  - domains/coding/rust/tests/authority_check_verb.rs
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
  - packages/land/rust/src/land.rs
  - scripts/lib/git-one-door-declarations.v1.json
  - packages/config/rust/src/bundle.rs
  - packages/supervision/rust/src/fast_lane.rs
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/platform/scheduler/spec.md
  - test/rust-host/fixtures/store-declaration-vectors.json
  - domains/coding/rust/tests/fixtures/plan/fast-lane-plan/phase-01-fast-lane.md
  - test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md
  - domains/coding/rust/src/plan/fast_lane.rs
  - packages/supervision/rust/tests/discussion_source.rs
  - core/instructions/ready-plan-runs-unattended.md
  - docs/platform/observe/spec.md
  - docs/platform/semantic-search/spec.md
  - docs/platform/agent-confinement/spec.md
  - docs/reading-map.md
  - core/agents/secretary.yaml
  - .claude/agents/secretary.md
  - test/docs/agents-doctrine-anchors.test.mjs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/route.rs
  - packages/run-supervisor/rust/examples/internal_harness.rs
  - packages/run-supervisor/contracts/head-request.v1.json
source:
  - discussion:ds-qrbrstb7ej
  - plans/discussions/ds-qrbrstb7ej-backlog-view-off-main/DISCUSSION.md
  - p-e5hfbk7yuj
created: 2026-12-31
base: 90f2a744d4a757c6fe78b9f40dcdda7af74bd3d3
lead: head:lead-forgent-261231-1228-backlo-888f2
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
| 2,093 row files, all with `# Why`, `# Done when`, `# Notes` once and in that order, no text before them, no unclosed fence | counted 2026-12-31 | The copy is mechanical |
| The fold judges each event against its own target only | `view.rs` `apply_converging` | One append is all-or-nothing on one machine; after a sync a row's `done` can still lose to an earlier write from the other machine, so a close must be repeatable |
| A branch land that deletes a tracked file is `high` risk and asks the owner; an approved scope never covers a delete | `packages/human-gate/rust/src/decide.rs` `risk_class`, `inside_approved_scope` | Every archive move would ask; the print needs its own check in place of that consent |
| Merge-slot hold of landed lands on fg-server since 2026-12-24: branch p50 12.0 s (83), paths p50 7.7 s (79); since 2026-12-28 9.8 s and 5.9 s | `fgos.land.attempt` records | The limit of 6 s in criterion 14 fits only a land that writes into the main checkout, which criterion 4 forbids |
| 43 rows have extra `# ` sections, 14 of them before `# Notes` | counted 2026-12-31 | An extra section stays where it is, as `## ` under the section before it, so the order of the text never changes |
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
2. *Writes that never compete.* A note append and the one-time copy of a row's text carry a base that can never match. The new fold always adds them and never moves the
   version; an old release always drops them. So they cannot be lost, cannot push out another machine's fact, and both releases keep the same version chain. Their
   keys are remembered, so a replay adds nothing. A section change that lost to another machine's change is kept as "not applied" and `backlog show` names it.
3. *One write closes a plan.* `set plan:<dir> --status done` reads `source` and `keepOpen` of `plan.md` at origin's tip, checks every row, and appends the plan's status, each
   row's status and the release of the claim together; the append's guard checks every base again. One row that cannot close refuses all and is named. The claim ref on
   origin is deleted only after the append. The same command on a plan that is already `done` closes the rows still open; the keeper repeats it for a row that lost to the other machine, closes what can close, and raises the rest once to the supervisor.
4. *Decisions read the record.* `citing_of` lays the recorded status over the files, and every reader of the discussion's section 3, row 8, moves with it, in the coding pack too.
5. *Print (D1, D3).* `fgos backlog print` works in a private worktree on a branch cut from origin's tip and lands it with the ordinary squash branch land.
   - *Consent.* In place of the merge consent the print's land runs a fixed check on its real diff: only `plans/backlog.md`, `plans/backlog/*.md` and `plans/backlog-archive/*.md`, and each deleted row file reappears under the archive with the same id. Anything else is refused.
     The command takes no path and no text, so a caller cannot choose what it lands. Today's checkpoint lands the same files with no consent and no such check.
   - *First print.* An index with no marker makes this a first print: nothing is printed until every row file on the trunk was handled by the copy (`text-not-copied`), and each file must match the record's text or be left alone. After that a file whose row has no text is left alone and named, and stops no other.
   - *Marker.* The index carries the print time and the record positions it was printed from. A printer whose positions do not cover the marker's skips. Content equal apart from the marker prints nothing.
   - *Hand edits.* A row file is written only when main's copy is what the last print wrote (compared in git with the last commit that changed the marker). Otherwise it is named and left alone.
   - *Broken row.* It is printed with a warning in its own file and stops no other row.
   - *Leftovers.* A run first discards the worktree and branch a dead run left. The worktree door gets a discard limited to branches under `backlog-print/`, whose bytes are all generated.
6. *What a print never touches (D4).* `plan.md` and `DISCUSSION.md`. The index shows the live state (status, holder, machine) of every plan and discussion that has
   not ended. The author's last land carries the final status line. A planner has no branch, so `ready` stays a fact, shown in the index.
7. *The copy of old text (D5).* `fgos backlog import --text` copies the row files and this machine's pending row files into the record: idempotent, one event per
   row, then each row is rendered in memory and compared. The only accepted difference is `# ` lowered to `## `. `backlog set` on a row not yet copied copies that row first,
   so no agent waits for the copy.

**What is code and what is guidance.** Code: the atomic close, the text commands, the print and its guards. Guidance: when to close, ask or land.
Configuration: how often to print (`backlog.print.intervalSec`, default 14400, which gives at most 6 a day) and whether (`backlog.print.enabled`, default true).

**Rejected.**

- *New event kinds.* Cleaner names, but a machine not yet upgraded refuses every backlog read.
- *Row text in the kept view.* Every `show` and `query` would load 3 MB more.
- *Building the tree in git without a worktree.* A second publishing path beside `land`; the discussion chose to try the ordinary branch land first.
- *Print copies missing text by itself.* D3 says print imports nothing.
- *Landing phase 1 early.* The discussion hoped it could stand alone. It cannot: `workflow_of` in `start.rs` still reads the file's status, so a lead would start with no workflow. One land at the end.
- *Several plans.* The steps are one chain over the same five files; splitting adds merges, not parallel work.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| Row text lost or changed by the copy | high | phase 11 copies the real row files into a scratch store and compares every row; a deliberately broken row is reported and its file untouched |
| The old release on the other machine stops or diverges | high | phase 2 folds a stream with the new fields using the event model of `base` and compares versions, statuses and claims |
| A print dies halfway, an older machine wins, or a print blocks another land | high | phase 3, before anything is built on it: stop at each step, two stores with different positions, a branch editing `plan.md` |
| A close is half done | high | phase 4: a row that cannot close, a write between the check and the append, and a write of the other machine that arrives after it |
| A print lands something it should not, without the owner's consent | high | phase 3: a diff with a foreign path, a delete with no archive twin, a twin with another id; each refused |
| A decision still reads a file | medium | phases 5 and 11: every status line in the files set to a wrong value, same answers |
| Two writers of row text during the change | medium | the sandbox writes of `plans/backlog/*` go in the same land as the text commands |
| A print holds the merge slot too long | medium | phase 3 beside ordinary branch lands on the real machine; live measure, criterion 14 |

## Acceptance criteria

Numbers 1 to 18 are the discussion's; 14 is changed as Beyond the rule says; 19 is the live run of the copy.

1. [core] From a head's sandbox, closing a plan closes its rows in one write; if one row cannot close, nothing changes and the refusal names it. `cargo test -p fgos --test backlog_door close_plan`
2. [core] A row made on one machine shows its full text on the other with no file on main. `cargo test -p fgos --test backlog_door text_on_the_other_machine`
3. [core] No decision reads a status from a printed file: with every status in the files made wrong, the commands answer the same. `cargo test -p fgos --test supervision_verbs wrong_statuses_in_files`
4. [core] Stopping the print at any step leaves `git status` of the main checkout unchanged and the next land runs. `cargo test -p fgos --test backlog_print stopped_at`
5. [core] One broken row does not stop the others from printing. `cargo test -p fgos --test backlog_print broken_row`
6. [core] A machine with an older record does not overwrite a newer print. `cargo test -p fgos --test backlog_print older_record`
7. [core] A clone without fgOS shows the index, every row's text, the state of plans and discussions, and the print time. `cargo test -p fgos --test backlog_print plain_clone`
8. [core] No code, permission or guidance calls `fgos backlog checkpoint`. The search of phase 11 step 2 finds only decision history in the specs, each line listed in its report.
9. [core] A print never makes the land of a branch that edits `plan.md` or `DISCUSSION.md` refuse `land-base-overlap`. `cargo test -p fgos --test backlog_print authored_files`
10. [core] A running plan whose `plan.md` has no `lead` line passes the plan check. `cargo test -p fgos-coding --test all record_holder`
11. [core] Notes appended on two machines at once are both kept; after a text change the previous text can be read. `cargo test -p fgos-work-item text`
12. [core] A discussion just made and not on main has its status, source row and holder readable on the other machine. `cargo test -p fgos --test all new_discussion_on_record`
13. [core] A discussion can be put up for approval before its branch is on main; after `Approve` it lands once, and merging main into the branch does not void the approval. `cargo test -p fgos --test questions_verb approved_commit`
14. [core][live-proof: supervisor] In the 7 days after activation: at most 6 prints a day per machine, a p50 merge-slot hold of at most 15 seconds per print, and at most 120 seconds of holding a day per machine. (The discussion said a p50 of 6 seconds; see Beyond the rule.)
15. [core] No file is printed over until the text of its row matches the old file, rows pending on another machine included; the only accepted difference is `# ` lowered to `## `. `cargo test -p fgos --test backlog_print unmatched_text` and the corpus proof of phase 11.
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
| Publishing the print | land | the ordinary branch land, with the print's own check in the consent port |
| Discard of a print's leftover worktree | git | limited to branches under `backlog-print/` |
| A lock for one print at a time | holder-lock | rank between 15 and 20; survivor: holder-lock; retired: the `work-item-checkpoint` row |
| The timed print | scheduler | one row in `scheduler.builtinJobs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Stop printing running facts into authored files](phase-01-stop-second-writer.md) | - | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, packages/work-item/rust/src/render/artifact.rs, packages/work-item/rust/tests/render/artifact.rs, domains/coding/rust/src/plan/rules.rs, domains/coding/rust/src/plan/port.rs, domains/coding/rust/tests/plan_check.rs, `scripts/lib/git-one-door-declarations.v1.json` | 1 | done |
| 2 | [Text and widens as facts of the record](phase-02-facts-in-the-record.md) | - | packages/work-item/contracts/work-item-events.v1.json, packages/work-item/contracts/work-item-event-streams.v1.json, packages/work-item/rust/src/lib.rs, packages/work-item/rust/src/model, packages/work-item/rust/tests/model, packages/work-item/rust/tests/query, packages/work-item/rust/tests/render/support.rs, packages/work-item/rust/tests/render/classify.rs, apps/fgos/src/wiring/kept_rules.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs | 1 | done |
| 3 | [Prove the print end to end, thin](phase-03-print-slice.md) | - | apps/fgos/src/wiring/backlog_print.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/worktree.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/tests/backlog_print.rs, apps/fgos/Cargo.toml, packages/holder-lock/contracts/lock-registry.v1.json, packages/git/rust/src/worktree.rs, packages/git/rust/tests, plans/261231-1228-backlog-view-off-main/reports/print-slot-hold.md, `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs` | 1 | done |
| 4 | [Close a plan and its rows in one write](phase-04-atomic-close.md) | 1, 2 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/identity_log.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/value_signals.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/portfolio_check.rs, packages/work-item/contracts/work-item-refusals.v1.json | 2 | done |
| 5 | [Every decision and widen reads the record](phase-05-readers-and-widen.md) | 4 | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/head_relay.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/resource_check.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/supervision, apps/fgos/src/wiring/unit_run_host/host.rs, domains/coding/rust/src/plan/rules.rs, domains/coding/rust/src/plan/port.rs, domains/coding/rust/src/authority/rows.rs, domains/coding/rust/src/authority/verb.rs, domains/coding/rust/tests/plan_check.rs, domains/coding/rust/tests/authority_check_verb.rs, packages/supervision/rust/src/pending.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/discussion_source.rs, packages/supervision/rust/tests/portfolio.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/head_relay.rs, apps/fgos/tests/supervision_verbs.rs, plans/261231-1228-backlog-view-off-main/reports/status-readers.md | 3 | done |
| 6 | [Row text through the backlog door](phase-06-text-doors.md) | 4 | apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/backlog_door_schema.rs, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-refusals.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/run-supervisor/rust/tests/head_request.rs | 3 | done |
| 7 | [Approval on the branch, a discussion on record at birth](phase-07-approval-on-branch.md) | 5, 6 | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/head_claim.rs, apps/fgos/src/wiring/head_relay.rs, packages/questions/rust/src/usecase.rs, packages/questions/rust/src/refcheck.rs, packages/run-supervisor/rust/src/head_relay.rs, apps/fgos/tests/questions_verb.rs, apps/fgos/tests/head_session.rs | 4 | done |
| 8 | [The full print](phase-08-full-print.md) | 3, 7 | apps/fgos/src/main.rs, apps/fgos/src/routing.rs, apps/fgos/src/wiring/backlog_print.rs, apps/fgos/src/wiring/doctor, apps/fgos/src/wiring/scheduler.rs, apps/fgos/tests/backlog_print.rs, apps/fgos/tests/scheduler_verbs.rs, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/rust/src/render, packages/work-item/rust/tests/render, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/distribution/contracts/doctor-registry.v1.json, packages/config/contracts/fixtures, core/config-standard/scheduler.yaml, core/config-standard/backlog.yaml, core/config-schema, `packages/config/rust/src/bundle.rs`, `apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/tests/backlog_door_schema.rs`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md`, `docs/how-to/install-fgos-in-a-project-and-use-doctor.md`, `docs/platform/scheduler/spec.md`, `test/rust-host/fixtures/store-declaration-vectors.json` | 5 | done |
| 9 | [Remove the checkpoint](phase-09-remove-checkpoint.md) | 8 | apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/wiring, apps/fgos/tests, packages/work-item/contracts, packages/supervision/rust/src/pending.rs, packages/supervision/rust/tests/portfolio.rs, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/holder-lock/contracts/lock-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/land/rust/tests/land.rs, packages/component-authority/model/components.yaml, `packages/supervision/rust/src/fast_lane.rs`, `test/rust-host/fixtures/store-declaration-vectors.json`, `domains/coding/rust/tests/fixtures/plan/fast-lane-plan/phase-01-fast-lane.md`, `test/scripts/fixtures/fast-lane-plan/phase-01-fast-lane.md`, `domains/coding/rust/src/plan/fast_lane.rs`, `packages/supervision/rust/tests/discussion_source.rs`, `domains/coding/rust/src/plan/rules.rs`, `domains/coding/rust/tests/plan_check.rs`, `packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/src/route.rs`, `packages/run-supervisor/rust/examples/internal_harness.rs`, `packages/run-supervisor/rust/tests/head_request.rs`, `packages/run-supervisor/contracts/head-request.v1.json` | 6 | running |
| 10 | [Guidance and specs](phase-10-guidance-and-specs.md) | 8 | core/instructions/writes-to-main.md, core/instructions/work-item-door.md, core/instructions/head-start-ritual.md, core/config-standard/sessionRotation.yaml, core/skills, domains/coding/skills, packages/agent-start-context/goldens, docs/platform/work-state/spec.md, docs/platform/supervision/spec.md, docs/platform/session-host/spec.md, docs/platform/land/spec.md, docs/platform/git/spec.md, changelog.d/261231-1228-backlog-view-off-main.md, `core/instructions/ready-plan-runs-unattended.md`, `docs/platform/observe/spec.md`, `docs/platform/semantic-search/spec.md`, `docs/platform/agent-confinement/spec.md`, `docs/reading-map.md`, `core/agents/secretary.yaml` | 6 | done |
| 11 | [Integration and the corpus proof](phase-11-integration.md) | 9, 10 | plans/261231-1228-backlog-view-off-main/reports, .agents/skills, .claude/skills, plugins/fgOS/skills, .fgos/instructions/effective/rules.json, AGENTS.md, packages/agent-context-engine/shipped/core-rules.json, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/system-overview/spec.md, `.claude/agents/secretary.md`, `test/docs/agents-doctrine-anchors.test.mjs` | 7 | running |

**Land point.** One, at the end. The plan branch holds the change until then.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos ticket coding verify --base main --worktree <path> | lead |
| land the plan branch | fgos land 261231-1228-backlog-view-off-main/plan | lead |
| open the row that carries criteria 14 and 19 | fgos backlog add --input - | lead |
| once **both** machines run the new release, copy the row text, once on each | fgos backlog import --text | supervisor |

### Cleanup

Standing rule. The print's private worktree belongs to the print: each run removes its own and discards one a dead run left.

### Beyond the rule

| item | question |
|---|---|
| After activation the text of about 2,090 backlog rows is copied into the record and the record becomes the original. Going back later needs both machines and the steps in Risks and rollback. | q-gjfphpzv3t |
| The print lands on main without the merge consent; the fixed check of Approach 5 stands in its place. | q-gjfphpzv3t |
| Criterion 14 changes from a p50 of 6 s per print to a p50 of 15 s and at most 120 s a day per machine. On 2026-12-30 the checkpoint lock was held about 600 s: 255 s by the checkpoint command and 344 s by the heads' supervisor process, read as row edits through `session write`. This plan removes both. | q-gjfphpzv3t |

### Split

One change on one plan branch, landed once: staged releases would need two writers of the same text side by side, which is the fault being removed, and a tested way back exists (Risks and rollback).

## Owner questions

- `q-gjfphpzv3t`: approve this plan with the three items under Beyond the rule. Answered `Approve` by the owner, 2026-12-31.

## Reality check

Reader: two fresh agents that did not write the plan, both read-only, on 2026-12-31: a reality check against the code and data, and a red team. Both read the revised plan again and named what was still open; those points are the last rows of the table and were fixed after their second reading. The planner checked again, in the code or the records, the consent rule, the worktree door, the claim order, the missed widen reader, the 14 rows and the slot times.
Worst case: both machines write the same rows while the link between them is down. A plan is then `done` while a row stays open until the keeper repeats the close, and a section text that lost shows as "not applied" and must be written again. No text is lost. For printing: about 6 prints of 12 s, 72 s of merge slot a day per machine, with a single hold of up to 74 s as seen on branch lands since 2026-12-24 (109 s since 2026-12-17). Two such lands in one day can break the daily limit of criterion 14.
Not checked: no build or test was run; the state, release and pending files of fg-server2; the store's speed with 3 MB of row text; whether a print stopped in the middle of a land leaves the main checkout clean (phase 3 proves it first).

| finding | disposition |
|---|---|
| An archive move deletes a file, so nearly every print would ask the owner | accepted: the print's own check in the consent port, Approach 5, phase 3, Beyond the rule |
| Closing a plan is atomic on one machine only | accepted: a repeatable close, the keeper's repeat, a late-event test, Approach 3, phases 4 and 5 |
| A dead print's worktree blocks the next prints | accepted: a discard limited to `backlog-print/`, phase 3; `stopped_at` also proves the next print |
| Phase 1 does not stand alone | accepted: one land at the end |
| An old checkpoint on the other machine defeats the print's guards | accepted: the copy starts when both machines run the new release, and nothing prints before the copy is complete |
| A section change can be lost after it reported success, and the copy can push out a fact | accepted: "not applied" is kept and shown; appends and the copy never move the version, Approach 2 |
| The rollback after the copy loses widens and may lack current text | accepted: Risks and rollback rewritten; rehearsed in phase 11 |
| 14 rows cannot meet the only accepted difference | accepted: an extra section stays in place under the section before it. This departs from the discussion's section 6, which sent it to the end of the notes, and keeps criterion 15 as written |
| The approval comparison can be fooled or block honest work | accepted: a digest of the discussion and one fixed log line, phase 7 |
| A refused close has already deleted the claim ref | accepted: the ref goes after the append, phase 4 |
| The 6 s limit fails on today's branch lands | accepted: measured again, criterion 14 changed, Beyond the rule |
| Missed readers: `unit_run_host/host.rs`, the coding pack's `rules.rs` and `authority/rows.rs`, the head start ritual, session rotation | accepted: phases 5 and 10 |
| `identity-ids-unique.mjs`, `check-backlog-reconciliation.mjs` and `check-decision-citation-drift.mjs` read row files | rejected: they check the text of files that stay on main; none decides a status of work |
| No lock fits a print that holds across a land | accepted: a lock with a rank below the merge slot, phase 3 |
| The kept rows forget the key of a stale append; a second fold needs its own version chain | accepted: phase 2, with incremental against full fold |
| Two verify commands cannot pass, and the first host step is denied | accepted: corrected |
| Nobody hears about files a print left alone | accepted: the doctor row shows their number, phase 8 |
| "The old release keeps working" is too strong | accepted: its limits are in Risks and rollback |
| Phase 8 is too large | accepted: split into phases 8 and 9 |
| No command answers all plans at once for the check; `add` refuses a section over 8 KiB | accepted: phase 1 asks per plan and only for plans whose file states no ended status; phase 6 says `set` has no such cap and `add` keeps its own |
| Second reading: one uncopied or broken row would stop every print | accepted: the whole print waits only at the first print, Approach 5, phase 8 |
| Second reading: a digest in the question's `ref` hides the question from an old release, for good | accepted: a fixed line in `scope.allows`, no schema change, phase 7 |
| Second reading: going forward after a rollback could print over text edited in files | accepted: an index with no marker counts as a first print; the rehearsal edits before an old checkpoint runs |
| Second reading: files missing from phases 2, 3 and 5; `supervisor plans` is too large for a head's window | accepted: footprints and phase 1 step 4 corrected |
| Second reading: no mechanism takes `plans/backlog` out of a granted `plans` | accepted: that clause is dropped; `session write` refuses and the print leaves a hand edit alone |
| Second reading: one row that cannot close would block the keeper's repeat for all | accepted: Approach 3, phase 5 |

## Risks and rollback

- **Before activation**: revert the land; nothing outside git changed.
- **After activation, before the copy**: rows added meanwhile have text only in the record. Finish the copy and follow the next line.
- **After the copy**, both machines together: stop writing row text; run `fgos backlog print` until it answers `nothing-to-print` with no file left alone; write each live widen of a running plan into its `plan.md`; then activate the previous release on both and
  revert the land. Going forward again: the old checkpoint has removed the marker, so the next print is a first print. It names every file that differs from the record, and each goes in with `fgos backlog import <path>`.
- **A wrong print on main**: revert that commit and set `backlog.print.enabled` to false until the fault is fixed; the record is untouched.
- **While one machine is on the old release**: it reads and writes facts as before, but it does not see row text, new widens or notes, its checkpoint refuses a plan that cites a row with no file, and its `session write` puts row text only in files. So both machines
  are activated on the same day, and the copy, which takes those files, runs only after that.
- **Overlap**: `261229-1246-waiting-head-hears-a-continued-run` (ready) edits `supervision.rs`, `backlog_checkpoint.rs` and `lifts.rs`. Whoever lands second merges; no order is needed.
