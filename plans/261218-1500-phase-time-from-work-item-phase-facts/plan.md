---
contract: plan-v1
title: "Time per plan reads without a lookup: phase time comes from the phase status facts the work-item door already records, the lead records when a phase starts, and the owner-wait definitions say what they measure"
status: ready
priority: P2
blockedBy: []
base: f6e4ea18314350459bfdd3961609d34698c3dbc6
footprint:
  - plans/261218-1500-phase-time-from-work-item-phase-facts/**
  - apps/fgos/src/wiring/observe_sources/phase_status.rs
  - apps/fgos/src/wiring/observe_sources/mod.rs
  - apps/fgos/src/wiring/observe_sources/tests/mod.rs
  - apps/fgos/src/wiring/metrics_sources.rs
  - apps/fgos/observe-kinds.json
  - apps/fgos/tests/driving_definitions.rs
  - domains/coding/observe/definitions/phase-time.query.json
  - domains/coding/observe/definitions/m2-owner-wait.query.json
  - domains/coding/observe/definitions/m2-worker-time.query.json
  - domains/coding/observe/README.md
  - docs/platform/observe/spec.md
  - changelog.d/261218-1500-phase-time-from-work-item-phase-facts.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-lead/**
  - plugins/fgOS/skills/fgos-lead/**
  - packages/git/contracts/mutation-census.v1.json
source:
  - p-jt5odgcguq
  - plans/reports/measure-261210-1114-where-plan-time-goes-p-mqxnwwhnf4.md
created: 2026-12-18
---

# Time per plan reads without a lookup

Bound backlog row: `p-jt5odgcguq`. Prior work this plan builds on, not repeats: `12e765e094` (2026-12-10) already
tags a question with the plan its own ref names, records the owner's wait as `fgos.question.wait_ms`, adds the
`plan-owner-wait` definition, and has the head relay tag a lead's writing run with the lead's plan
(`apps/fgos/src/wiring/head_relay.rs`, `plan_of_caller`).

## Facts measured on 2026-12-18 (base `05de3075b9`)

Read live with `fgos metrics query` before writing this plan:

1. **Owner wait per plan is already read with no per-question lookup.** `plan-owner-wait` returns a row for 83 plans.
   Of 183 questions asked since 2026-12-11, 133 carry `ref:plan`. The other 50 have a ref that names no plan:
   `case:head-window-*` (37) and `work:<id>` (13). No writer can attach a plan to them that their own ref does not
   name. That part of the row is done.
2. **Unit run time per plan is tagged when a unit runs, but recent plans run none.** There were 94 `fgos.run.attempt`
   records since 2026-12-10, 16 since 2026-12-14, and one a day since. The 26 records without a plan are advisor,
   critic, researcher and synthesizer runs of advise or group-thinking work, not plan phases. The five most recent done
   plans (`261218-0042`, `261218-1003`, `261217-2113`, `261217-2108`, `261125-1125`) ran their phases in the lead's own
   session (inline, the decide-door default when no executor is configured). They have no run record, so
   `m2-worker-time` and `phase-time` (both over `fgos.run.attempt`) have nothing to group, whatever the tags.
3. **The phase facts exist, but no definition reads them.** The work-item door records each
   `fgos backlog set plan:<dir>#phase-<id> --status ...` as an event with its instant (`Envelope.at`,
   `packages/work-item/rust/src/model/event.rs`). For example, `plan:261217-2007-macos-git-wal-port#phase-1` is `done`.
   Observe projects plan status only from the git history of the rendered `plan.md`
   (`apps/fgos/src/wiring/observe_sources/plan_history.rs`). Phase rows are not projected, and a render's instant is
   the checkpoint's, not the fact's.
4. **The lead records a phase's end, never its start.** `core/skills/fgos-lead/SKILL.md` step 6 sets `done` (or
   `parked`) and never `running`, although `phaseStatuses` admits `running`
   (`packages/supervision/contracts/plan-vocabulary.v1.json`). With no start fact, no span can be read.
5. Some recent plans recorded no phase fact at all (`plan:261218-1003-coach-transcript-read-grant#phase-1` answers
   `unknown-item`): they were run by a session that skipped the lead's step 6. No code change brings that time back.
6. **Since OSP phase 14 (`2cff766ed6`, on main before this plan's first base) a lead runs each phase's writing work
   inside a workflow case:** `fgos run ... --case <caseId> --activity <a> --plan plans/<dir> --phase <id>`
   (`core/skills/fgos-lead/SKILL.md`, "Per wave" step 2), and the head relay refuses a writing lead run with no case
   (`lead-run-outside-case`). Plans a lead runs from now on should therefore emit `fgos.run.attempt` records tagged
   with plan and phase, so `m2-worker-time` gains rows for them. This does not replace the phase facts: a run record
   measures a unit's own run, not the phase's wall span (review, merge into the plan branch, waits), and sessions
   that run a plan without the lead skill still emit none. Both definitions stay, each saying what it measures.

Refreshed on `f6e4ea1831` (2026-12-18): no file in the footprint, nor `backlog_door.rs`, `event.rs` or
`plan-vocabulary.v1.json`, changed since `05de3075b9`; fact 6 was added.

## Outcome

`fgos metrics query --def domains/coding/observe/definitions` answers, per plan and with no per-question or per-run
lookup:

- owner wait: `plan-owner-wait`, unchanged;
- unit run time: `m2-worker-time`, for plans that ran units;
- phase time: `phase-time`, now the wall span of each phase from the lead's `running` fact to its `done` fact on the
  work-item stream, so phases a lead runs inline are counted.

Every value comes from a record its own writer emitted. The phase facts are written by the work-item door and
projected under the existing kind `fgos.plan.status` with `fgos.plan.change: phase-status`, so no new record kind is
added. Both stale "unmeasured" reasons on the owner-wait and worker-time definitions now say what is measured.

## Acceptance criteria

1. [core] A record source in the host projects every work-item status event on an address `plan:<dir>#phase-<id>`
   as one `fgos.plan.status` record. The record carries subject `plan` `plans/<dir>`, refs `plan` and `phase`,
   `fgos.plan.change: phase-status`, `fgos.plan.to: <status>`, and `ts` equal to the event's `at`. Proof:
   `cargo test -p fgos --lib phase_status` passes, with more than 0 tests run (test names carry `phase_status`).
2. [core] `phase-time` reads those records: the span from a phase's `running` to its `done`, by `ref:plan` and
   `ref:phase`. A phase with only a `done` fact reports `insufficient`, never `0`. Proof: the phase-time proof in
   `apps/fgos/tests/driving_definitions.rs` (`cargo test -p fgos --test driving_definitions`) asserts both cases.
3. [core] Every existing consumer of `fgos.plan.status` is unchanged by the new records. The watcher definitions,
   `plan-no-progress`, `m1-completion` and `plan-lead-time` filter `fgos.plan.change` on `status` or `priority`.
   Proof: `cargo test -p fgos --test driving_definitions` and `cargo test -p fgos-supervision --test definitions` pass,
   and `rg -n '"fgos.plan.change"' core/watcher core/attention domains/coding/observe/definitions` shows a filter on
   every hit.
4. [core] `apps/fgos/observe-kinds.json` declares `phase-status` among the values of `fgos.plan.change` and `phase`
   among the refs of `fgos.plan.status`. Nothing else is declared.
5. [core] The `row.reason` of `m2-owner-wait` and `m2-worker-time` no longer says the source is missing.
   `m2-owner-wait` says it is the per-question span and names `plan-owner-wait` for wait per plan. `m2-worker-time`
   says a plan whose phases ran inline has no unit row and names `phase-time`. Proof: `rg -n 'unmeasured' domains/coding/observe/definitions/m2-owner-wait.query.json domains/coding/observe/definitions/m2-worker-time.query.json`
   finds no reason claiming the kind is not emitted.
6. [core] The lead skill records a phase's start. Step 6 of `core/skills/fgos-lead/SKILL.md` sets
   `fgos backlog set plan:<dir>#phase-<id> --status running` when the phase's work starts, inline or through a unit,
   beside the existing `done` and `parked`. The renders under `.agents/skills/fgos-lead/` and
   `plugins/fgOS/skills/fgos-lead/` are regenerated by `npm run build:skills`, and a second run leaves no diff.
7. [core] `docs/platform/observe/spec.md` (the record list and the definitions paragraph near line 154) and
   `domains/coding/observe/README.md` say where phase time comes from. The spec no longer says owner wait is
   unmeasured. A fragment `changelog.d/261218-1500-phase-time-from-work-item-phase-facts.md` exists.
8. [core][live-proof: lead] On the activated release that carries this plan, after five plans have reached `done`
   with their leads following step 6, `fgos metrics query --def domains/coding/observe/definitions` returns for each
   of them a `plan-owner-wait` row (when it asked a question), a `phase-time` row per phase, and an `m2-worker-time`
   row when it ran a unit. This is the backlog row's done-when, read on plans that recorded their facts.

## Non-goals

- No retroactive time for plans that recorded no phase fact (fact 5). Their time is gone.
- `fgos.plan.status` for the plan itself keeps reading the git history of renders, with its checkpoint-time instants.
  Moving plan status to the work-item stream too would change the watchers' wake source. It is a separate change,
  named below as an addition, not done here.
- No tag on the 50 questions whose own ref names no plan, and no plan derived from an asker's role. The row asks that
  the ref come from the writer, and those writers name no plan.
- Refused or waiting lands, waiting for a seat or account, and machine waits: `p-mqxnwwhnf4` keeps them.
- No new record kind, verb, flag or config key.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A host record source projecting work-item phase status events as `fgos.plan.status` records with `fgos.plan.change: phase-status` | observe | Lives beside the other projected sources in `apps/fgos/src/wiring/observe_sources/`. It reads the stream through the backlog door's existing read (`apps/fgos/src/wiring/backlog_door.rs`); the work-item crate (`work-item`) stays unaware of Observe |
| `phase-time` reads phase status spans instead of summed run durations | coding-domain | survivor: `phase-time.query.json`; the run-duration reading per phase stays readable as an ad-hoc query over `fgos.run.attempt` by `ref:phase`, so no definition is added |
| The lead records a phase's `running` fact at start | coding-domain | extends `fgos-lead` step 6; uses the existing `backlog set` door and the existing `running` phase status |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Phase status records and the phase-time definition](phase-01-phase-status-records.md) | - | apps/fgos/src/wiring/observe_sources/phase_status.rs, apps/fgos/src/wiring/observe_sources/mod.rs, apps/fgos/src/wiring/observe_sources/tests/mod.rs, apps/fgos/src/wiring/metrics_sources.rs, apps/fgos/observe-kinds.json, apps/fgos/tests/driving_definitions.rs, domains/coding/observe/definitions/phase-time.query.json, domains/coding/observe/definitions/m2-owner-wait.query.json, domains/coding/observe/definitions/m2-worker-time.query.json, domains/coding/observe/README.md, docs/platform/observe/spec.md, changelog.d/261218-1500-phase-time-from-work-item-phase-facts.md | 1 | draft |
| 2 | [The lead records when a phase starts](phase-02-lead-records-phase-start.md) | - | core/skills/fgos-lead/SKILL.md, .agents/skills/fgos-lead/**, plugins/fgOS/skills/fgos-lead/** | 1 | draft |
| 3 | [Integration: the combined tree passes the closing gate](phase-03-integration.md) | 1, 2 | packages/git/contracts/mutation-census.v1.json, plans/261218-1500-phase-time-from-work-item-phase-facts/reports/ | 2 | draft |

Phases 1 and 2 share no file and run at once. The mutation census, which a new Rust file may change, is regenerated
only in phase 3.

Split: three phases. The Rust and data change and the skill text change are independent, so they run in parallel
(Ship Faster); the integration phase proves the merge. A staged release is not needed: the new records are additive
and filtered out by every existing consumer, and one revert removes them.

### Overlap with other plans (refreshed on `f6e4ea1831`)

- `261218-1525-land-gate-failure-causes` (draft) declares `apps/fgos/src/**` and `apps/fgos/tests/**`; the files that
  actually meet are `apps/fgos/tests/driving_definitions.rs` (one of its write-then-run sites, phase 1 here) and, by
  glob only, `apps/fgos/src/wiring/observe_sources/**` and `metrics_sources.rs`. A text merge in a test file.
- `packages/git/contracts/mutation-census.v1.json` is regenerated by every plan's pre-land verification; phase 3
  regenerates it after the refresh, never by hand.
- No overlap with `261218-1529`, `261218-1502`, or the in-flight `261218-1217-iron-law-refusal-from-facts` and
  `261218-1049-merge-consent-plan-footprint`. This plan can run and land at any time.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land phase-time-from-work-item-phase-facts/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Two parallel phases and an integration phase, because the code and data change and the skill text share no file.

## Owner questions

None. The row's goal and its "no new record kind" constraint pick the approach. The measured facts above settle
everything else, and the one narrowing (no retroactive time, fact 5) is a fact about missing data, not a choice.

## Additions for the owner (not built; owner's choice)

- **Plan status from the work-item stream.** Problem: `plan-lead-time` and the watchers read plan status from the git
  history of renders, so a status set through the door shows at the next checkpoint's instant, not its own (fact 3).
  Evidence: `apps/fgos/src/wiring/observe_sources/plan_history.rs` header. Benefit: exact ready-to-done spans, and
  watchers wake when the fact changes. It changes the wake source of every plan watcher, so it gets its own plan.

## Risks and rollback

- **The source reads the whole work-item stream on every query.** It costs about as much as `fgos backlog show`
  (fold on read). Proof point for validating: time `fgos metrics query --def domains/coding/observe/definitions`
  before and after, on this checkout.
- **The span grammar.** `phase-time` uses `span` with `minSample: 2` over `to in [running, done]`, by
  `ref:plan, ref:phase`, the same shape as `plan-lead-time`. A phase that was run, parked and run again counts from its
  first `running` to its last `done`, which is wall time, not work time. That is stated in the definition's reason.
  Proof point: the definitions test in phase 1.
- **A consumer that does not filter `fgos.plan.change`.** Criterion 3 checks every one.
- Rollback: revert the plan's merge commit on `main`. The records are projected on read and nothing is stored, so
  nothing else needs undoing.

## Outstanding questions

None
