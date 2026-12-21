---
contract: plan-v1
title: "Startup-token measure: each Claude Code session's first-turn input tokens, per persona, as an Observe projection"
status: draft
blockedBy: []
base: 1c1650b6bddc460c871d32f00dfc5a5067c37527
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
  - docs/platform/agent-start-context/spec.md
  - packages/observe/rust/src/sources/claude_transcripts.rs
  - packages/observe/rust/src/sources/transcript_records.rs
  - packages/observe/rust/src/sources/first_turn.rs
  - packages/observe/rust/src/sources/mod.rs
  - packages/observe/rust/transcript-kinds.json
  - packages/observe/rust/tests/transcript_records_test.rs
  - packages/observe/rust/tests/fixtures/**
  - docs/platform/observe/spec.md
  - apps/fgos/src/wiring/observe_query.rs
  - apps/fgos/src/wiring/metrics_sources.rs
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
answer splits uncached, cache-read and cache-write tokens and gives their total, and it is grouped by persona and agent
CLI. It is a query-time projection over the transcripts already on disk (ST-D1). No hook and no writer at session
start are added. Each record also carries the bytes fgOS composed for that start, when one start record can be
matched to it, which gives the estimated fgOS part (ST-D4). A versioned definition, `startup-tokens.v1`, groups the
records per persona. Run once over history, it gives the baseline that later steps of the goal re-measure against
(ST-D5), and it covers historical starts too.

### What the planner verified (2026-12-21, on fg-server, read-only)

Criterion 2 asked first whether the `fgos.start.context` record names the started session. **For a head it does
not.** The record's subject is `resolve_current()` at compose time (`apps/fgos/src/wiring/start_context.rs:436-439`),
and `fgos session start` composes a head's opening in the supervisor's process before the launch
(`apps/fgos/src/wiring/head_session/start.rs:528`). So the plan fixes the join. These facts were measured with
throw-away scripts over the run directories and `.fgos/observe/records/`:

| # | Fact | Evidence |
|---|---|---|
| F1 | Head and worker transcripts are not in `~/.claude/projects`. They are kept at `.fgos/assignments/<assignment>/runs/<NN>/protected/session/<encoded project>/<uuid>.jsonl` (`fgos_execution::seat_session::TRANSCRIPT_DIR`). | 208 kept transcripts. Today's scan reads only the caller's own config directory (`claude_transcripts.rs` `scan_with_activity`), so it sees none of them. |
| F2 | A head run's `envelope.json` names `session.persona`. A unit run's assignment is nested (`unit-run-…/producer/1/runs/01`) and its run has no `session.persona`. | Read on `head-planner-p-i3g5mef3w7-1` and `unit-run-1797750770324-b1bae4a4`. |
| F3 | The envelope's `createdAt` is a boot-time stamp, not wall time. The wall-clock launch instant is `agent-binding.json` `at`. | Same runs. |
| F4 | No transcript starts with copied history: 205 of 205 kept transcripts that have a usage line start fresh. A head resumed into a new generation carries a **copy of the same file** into the new run directory, so one session can sit in several run directories. | 1 session found in 3 run directories (`head-lead-forgent-261213-0816-fast-l-09347-1..3`). |
| F5 | Historical head start records can be matched by persona and time. For each head run, the nearest preceding `fgos.start.context` record with `sessionType: head` and the same persona lies within 36 s of `agent-binding.json` `at` (median 2.3 s). No run had a second candidate within 5 s. | 121 of 122 head runs matched, 1 had no candidate. 165 head start records in the store. |
| F6 | A hand-opened start record's subject is already the transcript session id: `FGOS_SESSION_ID` is unset there, so Identity takes `CLAUDE_CODE_SESSION_ID` (`packages/identity/rust/src/resolve.rs` `ENV_ORDER`). The SessionStart hook runs on `startup\|resume\|clear\|compact`, so one session holds many start records. | 222 hand-opened records over 104 subjects, all UUIDs; 28 subjects have more than one record, up to 42. |
| F7 | No path writes a start record for a worker. Only heads (`opening`), hand-opened sessions (`hook-context`) and setup (`agent-file`) do. | `rg '"sessionType"'` over Rust and Node; store counts 165 / 222 / 838. |
| F8 | Claude Code keeps few owner transcripts. `~/.claude/projects` holds 13 transcripts for this project; 2 of the 104 hand-opened subjects still have one. | The `plain` sample of the baseline will be small, and the report says so. |

**The design that follows from them, decided here:**

- **No query-time join.** A query join sums the joined measure over every matched record (`query/model.rs` `Join`),
  and F6 shows up to 42 start records per session. So the transcript source attaches the composed bytes itself as
  a measure on the first-turn record, taken from **one** chosen start record, and names how it was chosen in attr
  `fgos.session.first_turn.composed_match`. The rules, in this order:
  1. `ref`: a start record whose ref `start:<assignment id>` equals the run's assignment id, the earliest one
     (start records written after phase 01).
  2. `session`: for a transcript outside a run directory, the earliest hand-opened start record whose subject id
     equals the transcript session id (F6).
  3. `nearest`: for a head run with no `ref` match, the nearest head start record of the same persona at or before
     the run's `agent-binding.json` `at` and at most 60 s before it. There is no match when a second candidate lies
     within 5 s of the nearest (F5).
  4. `none`: no composed bytes are written. That covers workers (F7) and anything unmatched. Absent means unknown,
     never zero.
- **Persona** is an attribute of the record: the run's `session.persona` (F2); else, for a transcript outside a run
  directory, the persona fact of the start record chosen by rule 2; else `worker` for a run without a session
  persona; else `plain`.
- **One record per session id.** When F4's copies put a session in several run directories, the record comes from the
  run whose `agent-binding.json` `at` is earliest.
- **The `start` ref on the start record (phase 01)** is written only for a head start, with the head key
  `head-<persona>-<name>-<gen>` (`apps/fgos/src/wiring/head_session/mod.rs:70`), which is the run's assignment id.
  This turns rule 3's time match into rule 1's exact match for every head started after the release. Hand-opened
  sessions need no change (F6), and workers have no start record (F7).
- **Run directories** are listed by the existing door `fgos_run_supervisor::assignment_layout::list_assignment_runs`,
  and the kept folder is found with `fgos_execution::seat_session::transcript_path_of`. Observe defines a port for
  these roots, and the composition root fills it. Observe reads the start records from its own store.

## Acceptance criteria

1. [core] Observe declares kind `fgos.session.first_turn`, and the Claude transcript source returns one record per
   session id. Each record carries:
   - attr `gen_ai.request.model`;
   - measures `gen_ai.usage.input_tokens`, `gen_ai.usage.cache_read.input_tokens` and
     `gen_ai.usage.cache_creation.input_tokens`;
   - their sum `fgos.session.first_turn.total_tokens`, and `fgos.session.first_turn.first_user_bytes`;
   - `ts` = the first model call: the earliest non-sidechain usage message of the session's file, never the earliest
     inside the query window. Records are read from the caller's config directories (granted dirs, else its own, as
     `citation_config_dirs` chooses) and from the run directories.

   The owning test is `packages/observe/rust/tests/transcript_records_test.rs`. It covers:
   - a plain session, and a sidechain line before the main call;
   - a window that starts after the first call (no record) and one that covers it;
   - a run-directory root, and the same session copied into two run roots (one record, from the earliest run).

   Run it with `cargo test -p fgos-observe --test transcript_records_test first_turn`.
2. [core] Each record carries `fgos.session.persona`, `fgos.session.agent_cli` = `claude-code`, and, when matched,
   `fgos.session.first_turn.composed_bytes` with `fgos.session.first_turn.composed_match` (`ref` | `session` |
   `nearest` | `none`), by the rules in Outcome. A head start record carries ref `start:<head key>`.

   Owning proofs:
   - the matcher's unit tests in `packages/observe/rust/src/sources/first_turn.rs`: each rule, rule 2 taking the
     earliest of many records, rule 3's 60 s and 5 s bounds, and absent for `none`;
   - the transcript test above, for persona from a fixture envelope, `worker` and `plain`;
   - the agent-start-context test, for a request's `launch` becoming the ref;
   - the head-start test in `apps/fgos`, for the head key reaching the compose request.
3. [core] `core/coach/observe/definitions/startup-tokens.v1.query.json` (`name: startup-tokens.v1`) groups
   `fgos.session.first_turn` by `fgos.session.persona`, `fgos.session.agent_cli` and
   `fgos.session.first_turn.composed_match`. It reports:
   - the count, and the avg, p50 and p90 total;
   - the avg of each of the three token parts;
   - the avg composed bytes.

   `packages/observe/rust/tests/coach_views.rs` holds its name, columns and answer on the fixture store. Two figures
   are derived in the baseline report from those columns, per group of records that share a match kind, because the
   query grammar has no arithmetic: the estimated fgOS part (composed bytes ÷ 4, marked *estimated*, ST-D4) and the
   unattributed remainder (total − estimate).
4. [core][live-proof: supervisor] `plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md`
   holds the output of `fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json`
   on fg-server. The run covers every transcript on disk, after a release that carries this plan is active. The
   report lists every persona seen with its sample size, the cached/uncached split, the composed estimate and the
   remainder, and how many records matched by each rule. Only the activated release can prove it, for three reasons:
   - the kind is embedded in the host binary;
   - only the supervisor persona may run `metrics query` (`fgos can-i`: lead and coach answer `ask`);
   - a head's cage sees neither `~/.claude/projects` nor the main checkout's `.fgos/assignments` before land.
5. [core] `docs/platform/observe/spec.md` names the kind, the root, persona and match rules, and the definition as
   the measure that goal `p-y7lompzyli` re-runs at each later step. That is the spec branch of the hand-off's
   "goal row's note or the Observe spec". `docs/platform/agent-start-context/spec.md` names the `start` ref on a head
   start record.

## Non-goals

- Readers for Codex, omp, pi and agy (row `p-by7livlrl6`, ST-D3).
- Any cut to startup tokens (goal Done-when 2 to 4). A per-persona budget.
- An exact split of the CLI's own system prompt, tool or MCP schemas or skill catalog, and a count-tokens call
  (ST-D4).
- A writer or hook at session start, or any hook config change (ST-D1). The SessionStart hook is not touched (F6).
- A start record for workers (F7): their composed part stays unknown in this measure.
- Staging live head starts for the baseline (ST-D5).
- Advised row `p-32aibvgmma` (unrelated Git provenance; discussion §3 S7).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Kind `fgos.session.first_turn`, its projection, the first-turn pass of the transcript scan, and the start-record matcher | observe | extends `ClaudeTranscriptsSource`; the matcher is a pure module `packages/observe/rust/src/sources/first_turn.rs`; start records are read from Observe's own store; no second scanner (design principle 1) |
| Port for extra transcript roots (session folder, assignment id, persona, wall-clock launch instant) given to the transcript source | observe | Observe defines it; it never reads the `.fgos/assignments` layout or envelopes itself |
| Filling that port from the run directories | host-surface | at: apps/fgos/src/wiring/observe_query.rs; uses: packages/run-supervisor/rust/src/assignment_layout.rs, packages/execution/rust/src/seat_session.rs; survivor: `list_assignment_runs` and `seat_session::transcript_path_of`, the existing doors; the config-dir choice reuses `citation_config_dirs` |
| `start` ref on a head's `fgos.start.context` record and an optional `launch` in the compose request | agent-start-context | additive to `packages/agent-start-context/contracts/start-request.v1.json`; only the head start passes it |
| Definition `startup-tokens.v1` | observe | under `core/coach/observe/definitions/`, the versioned-view home with its contract test `coach_views.rs`; reuses that place rather than opening a new folder |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 01 | [Head start record names its launch](phase-01-start-record-launch-ref.md) | - | packages/agent-start-context/contracts/start-request.v1.json, packages/agent-start-context/rust/src/**, packages/agent-start-context/rust/tests/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/src/wiring/head_session/start.rs, docs/platform/agent-start-context/spec.md | 1 | draft |
| 02 | [First-turn projection and matcher in Observe](phase-02-first-turn-projection.md) | - | packages/observe/rust/src/sources/claude_transcripts.rs, packages/observe/rust/src/sources/transcript_records.rs, packages/observe/rust/src/sources/first_turn.rs, packages/observe/rust/src/sources/mod.rs, packages/observe/rust/transcript-kinds.json, packages/observe/rust/tests/transcript_records_test.rs, packages/observe/rust/tests/fixtures/**, docs/platform/observe/spec.md | 1 | draft |
| 03 | [Run-directory roots in the composition root](phase-03-run-roots-wiring.md) | 02 | apps/fgos/src/wiring/observe_query.rs, apps/fgos/src/wiring/metrics_sources.rs | 2 | draft |
| 04 | [Definition, docs and changelog](phase-04-definition-and-docs.md) | 02 | core/coach/observe/definitions/startup-tokens.v1.query.json, packages/observe/rust/tests/coach_views.rs, core/skills/fgos-coach/references/views.md, .agents/skills/fgos-coach/references/views.md, plugins/fgOS/skills/fgos-coach/references/views.md, changelog.d/261221-1732-startup-tokens-first-turn.md | 2 | draft |
| 05 | [Integration and closing gate](phase-05-integration.md) | 01, 03, 04 | plans/261221-1732-startup-tokens-first-turn-metric/reports/closing-report.md | 3 | draft |

Phases 01 and 02 run in parallel. They share only the ref name `start` and its id (the head key), which this plan
fixes. Phases 03 and 04 run in parallel after 02: 03 needs the port, and 04 needs the kind and its measures. Phase 05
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
None. No new component: the work extends `observe`, `agent-start-context` and the composition root. No trust
boundary is widened: the run directories are read on the host by the composition root, as `fgos metrics query`
already reads the project's state, and no grant or persona row changes. No locked law changes, and every step can be
reversed by a revert.

### Split
Split by owning component and by layer: the start record (agent-start-context) and the Observe projection run in
parallel, then the composition-root wiring and the definition, then integration. Each step reverts on its own, so one
land at the end is enough.

## Owner questions

None.

## Risks and rollback

- **Rule 3 is a time match.** It is right for 121 of 122 historical head runs measured (F5). Its bounds (60 s,
  5 s) are tested, and its records are labelled `nearest`, so the baseline can show or drop them. Heads started
  after the release match by `ref`.
- **The `plain` sample is small** (F8): Claude Code keeps few old transcripts. The baseline states the sample size
  of each persona and does not extrapolate.
- **The baseline's environment.** The supervisor's `metrics query` runs from the run supervisor on the host (a
  `forward` row). If that process names a private `CLAUDE_CONFIG_DIR`, the `plain` row shows 0 sessions. The
  follow-up says: if `plain` is 0 while `~/.claude/projects` holds transcripts, the owner runs the same argv once
  with `! fgos metrics query --def … --json`.
- **Scan cost over all history.** The first-turn pass reads each file only up to its first non-sidechain usage line,
  as a separate pass beside the existing usage scan, and keeps the mtime pre-filter for files older than the window.
- Rollback: revert the plan's land commit. Nothing outside the repository is written, and the start record's new ref
  is additive.
