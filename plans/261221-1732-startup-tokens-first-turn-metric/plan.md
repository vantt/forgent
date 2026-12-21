---
contract: plan-v1
title: "Startup-token measure: each Claude Code session's first-turn input tokens, per persona, as an Observe projection"
status: draft
blockedBy: []
base: a927112c34d39ce658a9b360cf9e7e7e777af1a4
source:
  - plans/discussions/ds-43hlqp2ymv-startup-tokens-first-turn-metric/DISCUSSION.md
  - p-r6jn7tmawe
footprint:
  - plans/261221-1732-startup-tokens-first-turn-metric/**
  - packages/agent-start-context/contracts/start-request.v1.json
  - packages/agent-start-context/rust/src/**
  - packages/agent-start-context/rust/tests/**
  - apps/fgos/src/wiring/start_context.rs
  - apps/fgos/src/wiring/head_session/start.rs
  - apps/fgos/src/wiring/session_rotation_hook.rs
  - docs/platform/agent-start-context/spec.md
  - packages/observe/rust/src/sources/claude_transcripts.rs
  - packages/observe/rust/src/sources/transcript_records.rs
  - packages/observe/rust/transcript-kinds.json
  - packages/observe/rust/tests/transcript_records_test.rs
  - packages/observe/rust/tests/fixtures/**
  - apps/fgos/src/wiring/observe_query.rs
  - apps/fgos/src/wiring/metrics_sources.rs
  - docs/platform/observe/spec.md
  - core/coach/observe/definitions/startup-tokens.v1.query.json
  - packages/observe/rust/tests/coach_views.rs
  - core/skills/fgos-coach/references/views.md
  - .agents/skills/fgos-coach/references/views.md
  - plugins/fgOS/skills/fgos-coach/references/views.md
  - changelog.d/261221-1732-startup-tokens-first-turn.md
created: 2026-12-21
---

# Startup-token measure: each Claude Code session's first-turn input tokens, per persona

Mode: standard. The plan answers the settled discussion `ds-43hlqp2ymv` (decisions ST-D1 to ST-D5) and row
`p-r6jn7tmawe`, which is step 1 of goal `p-y7lompzyli`.

## Outcome

`fgos metrics query` can answer how many input tokens each Claude Code session held at its first model call. The
answer splits uncached, cache-read and cache-write tokens and gives their total, and it is grouped by persona and
agent CLI. It is a query-time projection over the transcripts already on disk (ST-D1). No hook and no writer at
session start are added. A versioned definition, `startup-tokens.v1`, groups the projection per persona and adds the
bytes fgOS composed for the start, which give the estimated fgOS part (ST-D4). Run once over history, it gives the
baseline that later steps of the goal re-measure against (ST-D5).

### What the planner verified (criterion 2's first step)

The `fgos.start.context` record does **not** name the started session. Its subject is `resolve_current()` at compose
time (`apps/fgos/src/wiring/start_context.rs:436-439`). For a head, `fgos session start` composes the opening in the
*supervisor's* process (`apps/fgos/src/wiring/head_session/start.rs:528` calls `start_context::run` before the
launch), so the subject is the supervisor's identity and not the head's. The plan fixes the join, as criterion 2
allows. The facts it rests on:

- **Head and worker transcripts are not in `~/.claude/projects`.** A head runs with a confined private home
  (`CLAUDE_CONFIG_DIR=/tmp/fgos-confinement/<launch>/home`) that is removed at close. The copy that survives sits in the
  run directory, at `.fgos/assignments/<unitRunId>/runs/<NN>/protected/session/<encoded project>/<uuid>.jsonl`
  (`fgos_execution::seat_session::TRANSCRIPT_DIR`, `seat_session_dir`). On this machine 353 such files exist: lead 72,
  planner 37, supervisor 19, shaper 12, secretary 5 and unit runs 98. Today's Observe scan reads only the caller's own
  config directory (`claude_transcripts.rs` `scan_with_activity`), so without this plan the baseline would show no
  persona at all.
- **The run envelope names the persona.** `runs/<NN>/envelope.json` carries `session.persona`, `session.role` and
  `session.gen` for a head. A unit run has no `session.persona`.
- **A head's assignment id is known when its opening is composed.** It is `head_key(persona, name, gen)` =
  `head-<persona>-<name>-<gen>` (`apps/fgos/src/wiring/head_session/mod.rs:70`), which is the run's `unitRunId`.
- **A hand-opened session composes in its own process tree** (SessionStart hook, `session_rotation_hook.rs:388`,
  `delivery: hook-context`, persona from `startContext.entryPersona`). For it, the CLI session id is the join key.
- The run directories are listed by one existing door, `fgos_run_supervisor::assignment_layout::list_assignment_runs`.

**The join, decided here.** Both records carry one ref of kind `start`. On the start record, its id is the
assignment id when fgOS composes for a launch it places (a head, and a worker when the compose request knows its unit
run), and otherwise the CLI session id (a hand-opened session). On the first-turn record, its id is the assignment id
when the transcript was read from a run directory, and otherwise the transcript's session id. Persona is an attribute
of the first-turn record itself, because the query grammar groups by a record's own attributes and joins bring only
measures (`packages/observe/rust/src/query/model.rs` `Join`). It comes from the run envelope's `session.persona`; else
from the persona fact of the hand-opened start record with the same `start` ref; else `worker` for a unit run; else
`plain`.

## Acceptance criteria

1. [core] Observe declares kind `fgos.session.first_turn` and the Claude transcript source returns one record per
   session. The record carries attr `gen_ai.request.model`; the measures `gen_ai.usage.input_tokens`,
   `gen_ai.usage.cache_read.input_tokens`, `gen_ai.usage.cache_creation.input_tokens`, their sum
   `fgos.session.first_turn.total_tokens` and `fgos.session.first_turn.first_user_bytes`; and `ts` = the first model
   call. That call is the session's earliest non-sidechain usage message in its file, never the earliest inside the
   query window. Owning test: `packages/observe/rust/tests/transcript_records_test.rs`, which reads fixture transcripts
   and covers a plain session, a kept head run, a sidechain line before the main call and a window that starts after
   the first call. Run it with `cargo test -p fgos-observe --test transcript_records_test first_turn`.
2. [core] Each first-turn record carries `fgos.session.persona` and `fgos.session.agent_cli` = `claude-code`, and a
   `start` ref, by the rule in Outcome. The `fgos.start.context` record carries the same `start` ref, for a head start
   (assignment id) and a hand-opened start (CLI session id). Owning proofs: the agent-start-context record test
   (the request's launch id becomes the ref) and the transcript test above (persona from a fixture envelope, `plain`
   with none). The head-start wiring test in `apps/fgos` asserts that the head key reaches the compose request.
3. [core] `core/coach/observe/definitions/startup-tokens.v1.query.json` (`name: startup-tokens.v1`) groups
   `fgos.session.first_turn` by `fgos.session.persona` and `fgos.session.agent_cli`. It reports the count, the
   avg/p50/p90 total, the avg of each of the three token parts, and the avg composed bytes joined from
   `fgos.start.context` on `start`. `packages/observe/rust/tests/coach_views.rs` holds its name, columns and answer on
   the fixture store. The estimated fgOS part (composed bytes ÷ 4, marked *estimated*) and the unattributed remainder
   (total − estimate) are derived from those columns in the baseline report. The query grammar has no arithmetic,
   and ST-D4 marks that split as estimated.
4. [core][live-proof: supervisor] `plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md`
   holds the output of `fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json`
   on fg-server, run over every transcript on disk after a release that carries this plan is active. It lists every
   persona seen with its sample size, the cached/uncached split, the composed estimate and the remainder. It can be
   proved only on the activated release, for three reasons: the kind is embedded in the host binary; only the
   supervisor persona may run `metrics query` (checked with `fgos can-i`: lead and coach answer `ask`); and a
   head's cage cannot see `~/.claude/projects` or the main checkout's `.fgos/assignments` before land.
5. [core] `docs/platform/observe/spec.md` names the kind, the `start` ref rule and the definition as the measure
   goal `p-y7lompzyli` re-runs at each later step. That is the spec branch of the hand-off's "goal row's note or
   the Observe spec". `docs/platform/agent-start-context/spec.md` names the `start` ref of the start record.

## Non-goals

- Readers for Codex, omp, pi and agy (row `p-by7livlrl6`, ST-D3).
- Any cut to startup tokens (goal Done-when 2 to 4). A per-persona budget.
- An exact split of the CLI's own system prompt, tool or MCP schemas or skill catalog, and a count-tokens call
  (ST-D4).
- A writer or hook at session start, or any hook config change (ST-D1).
- Staging live head starts for the baseline (ST-D5).
- Advised row `p-32aibvgmma` (unrelated Git provenance; discussion §3 S7).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Kind `fgos.session.first_turn`, its projection, and the first-turn fields of the transcript scan (first user message bytes, sidechain skip) | observe | extends `ClaudeTranscriptsSource` in `packages/observe/rust/src/sources/`; no second scanner (design principle 1) |
| Port for extra transcript roots (run-directory transcripts with their assignment id) and session labels (persona) given to the transcript source | observe | Observe defines the port; it never reads `.fgos/assignments` layout or envelopes itself |
| Filling that port from the run directories and the start records | host-surface | at: apps/fgos/src/wiring/observe_query.rs; uses: packages/run-supervisor/rust/src/assignment_layout.rs, packages/execution/rust/src/seat_session.rs; survivor: `list_assignment_runs` and `seat_session::transcript_path_of`, the existing doors; the config-dir choice reuses `citation_config_dirs` |
| `start` ref on the `fgos.start.context` record and an optional launch id in the compose request | agent-start-context | extends `packages/agent-start-context/contracts/start-request.v1.json` additively; the head start and the hand-opened hook pass it |
| Definition `startup-tokens.v1` | observe | file under `core/coach/observe/definitions/`, the versioned-view home with its contract test `coach_views.rs`; reuses that place rather than opening a new folder |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 01 | [Start record names its launch](phase-01-start-record-launch-ref.md) | - | packages/agent-start-context/contracts/start-request.v1.json, packages/agent-start-context/rust/src/**, packages/agent-start-context/rust/tests/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/src/wiring/head_session/start.rs, apps/fgos/src/wiring/session_rotation_hook.rs, docs/platform/agent-start-context/spec.md | 1 | draft |
| 02 | [First-turn projection in the transcript source](phase-02-first-turn-projection.md) | - | packages/observe/rust/src/sources/claude_transcripts.rs, packages/observe/rust/src/sources/transcript_records.rs, packages/observe/rust/transcript-kinds.json, packages/observe/rust/tests/transcript_records_test.rs, packages/observe/rust/tests/fixtures/**, apps/fgos/src/wiring/observe_query.rs, apps/fgos/src/wiring/metrics_sources.rs, docs/platform/observe/spec.md | 1 | draft |
| 03 | [Definition, docs and changelog](phase-03-definition-and-docs.md) | 01, 02 | core/coach/observe/definitions/startup-tokens.v1.query.json, packages/observe/rust/tests/coach_views.rs, core/skills/fgos-coach/references/views.md, .agents/skills/fgos-coach/references/views.md, plugins/fgOS/skills/fgos-coach/references/views.md, changelog.d/261221-1732-startup-tokens-first-turn.md | 2 | draft |
| 04 | [Integration and closing gate](phase-04-integration.md) | 03 | plans/261221-1732-startup-tokens-first-turn-metric/reports/closing-report.md | 3 | draft |

Phases 01 and 02 run in parallel. Their files are disjoint, and they share only the `start` ref name and rule, which
this plan fixes. Phase 03 needs the kind (02) and the ref on the start record (01) for its fixture store. Phase 04
re-runs the closing gate on the merged tree.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land startup-tokens-first-turn-metric/plan | lead |
| baseline over history, after a release carrying this plan is active (criterion 4, live proof) | fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json | supervisor |

The lead records the baseline step in its closing report as the one named live-proof follow-up, owner supervisor,
and asks the secretary to open its row. It does not hold the plan.

### Cleanup
Standing rule.

### Beyond the rule
None. No new component: the work extends `observe` and `agent-start-context` and the composition root. No trust
boundary is widened: Observe reads run directories through the composition root on the host, as `fgos metrics query`
already reads the project's state, and no grant or persona row changes. No locked law changes, and every step can be
reversed by a revert.

### Split
Split by owning component: the start record (agent-start-context) and the projection (observe plus its wiring) run in
parallel, then the definition that needs both, then integration. Each step reverts on its own, so one land at the end
is enough.

## Owner questions

None.

## Risks and rollback

- **Resumed or forked transcripts.** A resumed head's file may start with history copied from the old session, so
  its first usage would be large and would not be a start. Proof point for validation: inspect one kept resumed head
  transcript (a head woken with mode `resume`). If history is copied in, phase 02 adds attr
  `fgos.session.start.mode` (`fresh` | `resumed`; `resumed` when an assistant entry or another session's line comes
  before the first usage message), and the definition keeps `fresh` only.
- **Scan cost over all history.** The first turn needs each file's earliest usage line whatever the window, so the
  source reads each transcript only up to its first usage message and keeps the mtime pre-filter for files older than
  the window.
- **Hand-opened start record subject.** The CLI session id for the `start` ref comes from Identity
  (`ids.cliSession`) in the hook's process. If Identity cannot resolve it, no ref is written and that session
  joins no composed bytes. It still has its tokens and is counted `plain`, never guessed.
- **History before this plan has no `start` ref on start records.** Persona for kept runs comes from the envelope,
  so it does not depend on the ref. Only the composed-bytes column is empty for older starts. The baseline report
  says how many records joined.
- Rollback: revert the plan's land commit. Nothing outside the repository is written, and the start record's new ref
  is additive.
