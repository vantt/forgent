---
contract: plan-v1
title: "Orchestration skeleton, players: signal entry, records read port, tool players, the general plan contract and one harness for leads"
status: draft
priority: P1
blockedBy:
  - 261122-0056-orchestration-skeleton
base: a47fadb46fd6acf506434e7136436da40b3a6404
footprint:
  - plans/261125-1125-orchestration-skeleton-players/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/workflow_verbs.rs
  - apps/fgos-gateway/src/gateway.rs
  - apps/fgos-gateway/src/webhook.rs
  - apps/fgos-gateway/src/lib.rs
  - packages/supervision/rust/src/queue.rs
  - packages/supervision/rust/tests/queue.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/portfolio_verdict.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/distribution/contracts/doctor-registry.v1.json
  - docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml
  - core/config-standard/gateway.yaml
  - core/config-schema/gateway.schema.yaml
  - core/config-schema/runner.schema.yaml
  - packages/execution/rust/src/tools.rs
  - packages/execution/rust/src/bind.rs
  - packages/execution/rust/src/executor_model.rs
  - packages/execution/rust/src/capability_resolve.rs
  - packages/execution/rust/tests/golden_bind.rs
  - packages/execution/contracts/executor-model.v1.json
  - packages/execution/contracts/bind.v1.json
  - packages/execution/engine/src/unit_run/**
  - packages/execution/engine/src/transport/**
  - packages/execution/engine/tests/unit_run.rs
  - domains/coding/rust/src/plan/**
  - domains/coding/rust/tests/plan_check.rs
  - core/skills/_shared/plan-contract.md
  - packages/workflow/rust/src/propose/**
  - packages/workflow/rust/tests/propose.rs
  - core/skills/fgos-cook/references/propose.md
  - packages/run-supervisor/rust/src/head_relay.rs
  - packages/run-supervisor/rust/tests/head_relay.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/contracts/head-request-refusals.v1.json
  - packages/session-host/contracts/head-permissions.v1.json
  - core/skills/fgos-lead/SKILL.md
  - docs/platform/supervision/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/workflow/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/run-supervisor/spec.md
  - changelog.d/
source:
  - plans/discussions/ds-yb4uz2p6hz-orchestration-skeleton/DISCUSSION.md
  - plans/discussions/ds-6psli4i4xl-workspace-ownership-survey-for-sleeping-leads/DISCUSSION.md
  - p-7pjiqfoj7v
  - p-f367pplkhu
created: 2026-11-25
---

# Orchestration skeleton: the players

Split on 2026-11-25 from plan [`261122-0056-orchestration-skeleton`](../261122-0056-orchestration-skeleton/plan.md)
(the keeper plan, `done`). Phase ids keep the discussion's task numbers, so the table has gaps. Phases 6, 7 and 17
moved on 2026-11-29 to plan [`261129-0719-stop-wake-never-fire`](../261129-0719-stop-wake-never-fire/plan.md)
(`done`), which delivered the keeper's sleep and wake, handoff records and wake resume.

**Refreshed 2026-12-18 against `a47fadb46f`.** Every phase was re-read against current code; none was delivered or
made obsolete, but most of the code it named had moved (the Node workflow and portfolio modules are retired, the
plan contract check is the coding-pack verb `fgos coding plan check`, a confined lead runs through the head relay).
What changed per phase and why: [reports/planner-261218-0057-refresh-facts.md](reports/planner-261218-0057-refresh-facts.md).
Choices cite these decisions of discussion `ds-yb4uz2p6hz-orchestration-skeleton` §4, owner-settled 2026-11-21;
no locked decision is reopened:

- OS-D8: every outside entry (timer, signed webhook, CLI wake, outside answer) goes through the one raise door and
  becomes an event first; a wake carries a trigger and a ref; the gateway has one signed webhook route that only
  calls the raise door; the payload is untrusted; the first real source is chosen later.
- OS-D15: a tool that declares a job invocation is a player through `fgos run` itself; no second job door.
- OS-D16: one door for asking any person; an outside party's answer enters through the raise door.
- OS-D20: the outside-UI ports in order: wake door (port 1), portfolio read of scheduling records (port 2), command
  port over existing verbs (port 3), session placement (port 4, later).
- OS-D21: a plan follows only the general contract; mapping into guides and patterns happens at execution, approved
  once as a frame; the lead is the case's judge and runs no phase outside a case (one harness).

## Outcome

fgOS runs every player through the keeper and its existing doors, with no person watching (product priority 2):

- Every outside entry goes through the one raise door and becomes an event first (OS-D8): a CLI wake carries a
  trigger and a ref, and a signed webhook route takes deliveries and outside parties' answers. Unsigned or replayed
  deliveries raise nothing.
- Scheduling records, with the keeper's latest decision on each, are readable as JSON from the CLI and the gateway
  (OS-D20 ports 2 and 3).
- A tool that declares a job invocation is a player through `fgos run` itself (OS-D15).
- A plan, whoever wrote it, needs only the general contract, and `wave` becomes optional: the resource referee
  already computes the layers. fgOS checks a foreign plan's contract when `fgos workflow propose` takes it over and
  names the broken rule (`p-f367pplkhu`). The proposal carries the plan's intended outcome and non-goals, and a lead
  can no longer run a writing phase outside a case: one harness (OS-D21).

## Acceptance criteria

Each criterion names the owning proof given in its phase file.

1. [core] A signed delivery raises exactly one event, even when sent twice; a bad signature raises nothing and returns
   401; an unconfigured source returns 404. A signed answer from the asked party becomes `questions.answered`, and one
   from another party is refused. `fgos supervisor wake --trigger x --ref y` records both on the wake:
   `cargo test -p fgos-gateway webhook`, `cargo test -p fgos-supervision --test all queue`,
   `cargo test -p fgos --test supervision_verbs wake` (phase 2).
2. [core] `fgos supervisor records --json` lists the records of every registered source with the keeper's latest
   decision on each, and `GET /v1/scheduling-records` returns the same document through the host verb:
   `cargo test -p fgos --test supervision_verbs records`, `cargo test -p fgos-gateway scheduling_records` (phase 8).
3. [core] A Unit whose capability binds to a tool with a `job` invocation runs and settles through `fgos run`
   (exit code, `writes` committed, `job-timeout`); a lookup-only tool is still never bound as a player:
   `cargo test -p fgos-execution-engine --test unit_run tool_job`, `cargo test -p fgos-execution --test all golden_bind`
   (phase 11).
4. [core] A phase table whose wave cells are all empty passes `fgos coding plan check`, and `fgos resource-check --plan`
   reports its computed waves; a written wave that breaks a dependency still fails; a table that mixes written and
   empty waves fails by name: `cargo test -p fgos-coding --test all plan_check`,
   `cargo test -p fgos-supervision --test portfolio` (phase 12).
5. [core] `fgos workflow propose --plan` on a plan that breaks the contract is refused `plan-contract-broken` naming the
   broken rule, and a valid plan's proposal carries `intent: { outcome, nonGoals }` read from its sections and shows it
   in the owner's question: `cargo test -p fgos-workflow --test propose`, `cargo test -p fgos --test all workflow_verbs`
   (phase 13).
6. [core] A lead's writing `run` request without a case is refused `lead-run-outside-case` by the head relay, naming
   `fgos workflow propose` and `--case`; the same request with `case` and `activity` passes; the secretary's and the
   supervisor's runs are unchanged: `cargo test -p fgos-run-supervisor --test head_relay` (phase 14).
7. [core] The closing gate `fgos release check --worktree <plan worktree>` shows no new red against the branch point
   on the combined tree (phase 15).

## Non-goals

- Everything in the keeper plan and in plan `261129-0719-stop-wake-never-fire` (admission, keeper core, record
  sources, question recipients, resource claims, sleep and wake, handoff records, wake resume).
- Session placement port for an outside UI (OS-D20 port 4).
- The adapter of any specific webhook source or outbound channel (GitHub, Multica, email, portal); the first source is
  chosen later (OS-D8). This plan ships the signed route only.
- Merging Questions with the Workflow gate and `fgos ask` in code (belongs to `component-authority`, OS-D16).
- Retiring `scripts/plan-contract-check.mjs` (plan `261217-2109-plan-contract-node-check-retired`); this plan never
  edits it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Signed webhook route that only calls the raise door | `fgos-gateway` | OS-D8; the gateway carries, Supervision raises. |
| Event kind `signal` with its delivery id, raised through `supervisor raise` | `supervision` | No second raise door; heads' rows never allow the kind. |
| Wake trigger and ref from the CLI | `supervision` | The wiring stops hardcoding `"manual"`. |
| Inbound adapter: a `signal` naming a question answer calls `answer_external` | `questions` | OS-D16; the use case exists, only the adapter is new. |
| `fgos supervisor records --json`, `GET /v1/scheduling-records` | `supervision`, `fgos-gateway`, `host-surface` | OS-D20 port 2; host routes go through the command manifest. |
| Tool invocation `via: job` and its run | `executor-model`, `execution-core` | OS-D15; no second execution door. |
| `wave` optional in the plan contract | `coding-pack`, `supervision`, `resource-referee` | The referee already computes layers; the readers stop requiring the cell. |
| Plan contract check at takeover; proposal intent `{ outcome, nonGoals }` | `workflow`, `coding-pack` | `propose` asks the covering pack's plan check (`backlog_host::plan_check`). |
| Refusal of a lead's writing run outside a case | `run-supervisor`, `session-host` | The head relay refuses; the lead's workflow rows are head permissions. |

## Decided here

The first two rows were decided by the planner on 2026-11-22/23; the rest on the 2026-12-18 refresh, from the
evidence in the facts report.

| Point | Decision | Why |
|---|---|---|
| `wave` in plan-v1 (OS-D21) | Optional, all or none per table. A table with every wave cell empty is judged on the layers `fgos resource-check --plan` computes (dependencies, then a footprint overlap pushes a phase to the next layer); a written wave is checked as today; a mix is refused by the referee's existing `layer-missing` finding. | The graph already computes layers under footprint exclusions (`packages/graph/rust/src/analysis.rs`, `layers_under_exclusions`) and `declared-layers-valid` is vacuous without layers; only the two readers that demand the cell change (RUL104 (audit changes make what exists better, never bigger)). |
| Frame lacks intended outcome and non-goals (OS-D21, workflow spec §2.2) | The proposal carries `intent: { outcome, nonGoals }`, read from the plan's Outcome and Non-goals sections by the covering pack's plan check, and the owner's question shows it. | The approved frame is defined to hold them (§2.2); one plan reader (the coding pack), no new digest. |
| How the gateway raises a signal | Through the host verb `fgos supervisor raise --kind signal --ref <source> --delivery <id>`, argv only; the event id is `event_id("signal", source, delivery)` so a replay is a `Duplicate`. | The gateway already runs every route through a host verb (`run_verb_blocking`); the queue already deduplicates by id. |
| Where a lead's run outside a case is refused | In the head relay's `run` (`packages/run-supervisor/rust/src/head_relay.rs`), where the caller persona comes from the envelope, not in `run_request`. | A lead is a confined head and every run it makes goes through the relay; the relay already refuses by persona (`role-mismatch`). |
| Where the records verb lives | `apps/fgos/src/wiring/supervision.rs`, beside `collect_records`, its only caller; no new `scheduling.rs`. | KISS; the old plan's new file and `command-route-annotations.json` (deleted) are not needed. |
| Phase 8 runs before phase 2 | Swapped order: 8 is wave 1, 2 is wave 2. | They share files; 2 waits on the owner question, 8 does not. |

## Prior art (reused, and what was missing)

- Reused: the raise door and its dedupe by id (`packages/supervision/rust/src/queue.rs`); `run_wake` and
  `wake::Trigger`, which already take a trigger and a subject; `answer_external` and its refusals; the gateway's
  verb runner and token-file loader; `sources::collect_records` and the keeper history; `fgos workflow records`;
  `kind: tool` executors and `tools.rs`; the graph's layers under exclusions and the referee's
  `declared-layers-valid`; `backlog_host::plan_check` and `pack_exec::ask_plan_check`; `PLAN_SECTIONS` of the coding
  plan reader; `fgos workflow propose` and its refusals; the head relay's persona checks.
- Dropped: the branch `orchestration-skeleton/p12` (`66c320a1d`) is gone and targeted the Node script.
- Missing: wake flags; a signal route; a records read port; tool job invocations; wave-less plans; the plan check at
  takeover; proposal intent; the relay refusal and the lead's workflow rows.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 8 | [Scheduling records read port and command port](phase-08-records-read-port.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, apps/fgos-gateway/src/gateway.rs, docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml | 1 | ready |
| 11 | [Tool as a player through fgos run](phase-11-tool-player.md) | - | packages/execution/rust/src/tools.rs, packages/execution/rust/src/bind.rs, packages/execution/rust/src/executor_model.rs, packages/execution/rust/src/capability_resolve.rs, packages/execution/rust/tests/golden_bind.rs, packages/execution/contracts/executor-model.v1.json, packages/execution/contracts/bind.v1.json, packages/execution/engine/src/unit_run/, packages/execution/engine/src/transport/, packages/execution/engine/tests/unit_run.rs, core/config-schema/runner.schema.yaml | 1 | ready |
| 12 | [General plan contract, wave optional](phase-12-plan-contract-wave.md) | - | domains/coding/rust/src/plan/rules.rs, domains/coding/rust/src/plan/read.rs, domains/coding/rust/tests/plan_check.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/portfolio_verdict.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/contracts/plan-vocabulary.v1.json, core/skills/_shared/plan-contract.md | 1 | ready |
| 2 | [Signal entry: wake reasons and the signed webhook route](phase-02-signal-entry.md) | 8 | apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/tests/supervision_verbs.rs, packages/supervision/rust/src/queue.rs, packages/supervision/rust/tests/queue.rs, apps/fgos-gateway/src/gateway.rs, apps/fgos-gateway/src/webhook.rs, apps/fgos-gateway/src/lib.rs, core/config-standard/gateway.yaml, core/config-schema/gateway.schema.yaml, packages/distribution/contracts/doctor-registry.v1.json, packages/host-runtime/contracts/command-manifest.json, docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml | 2 | draft |
| 13 | [Contract check at takeover; proposal intent](phase-13-takeover-check-frame-intent.md) | 12 | apps/fgos/src/wiring/workflow.rs, apps/fgos/tests/workflow_verbs.rs, packages/workflow/rust/src/propose/, packages/workflow/rust/tests/propose.rs, domains/coding/rust/src/plan/mod.rs, domains/coding/rust/tests/plan_check.rs, core/skills/fgos-cook/references/propose.md | 2 | ready |
| 14 | [Lead runs phases inside cases; one harness](phase-14-lead-in-case.md) | 13 | packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/contracts/head-request-refusals.v1.json, packages/session-host/contracts/head-permissions.v1.json, core/skills/fgos-lead/SKILL.md | 3 | draft |
| 15 | [Integration](phase-15-integration.md) | 2, 8, 11, 12, 13, 14 | docs/platform/supervision/spec.md, docs/platform/questions/spec.md, docs/platform/workflow/spec.md, docs/platform/runner/spec.md, docs/platform/run-supervisor/spec.md, changelog.d/, plans/261125-1125-orchestration-skeleton-players/ | 4 | draft |

Waves: wave 1 runs 8, 11 and 12 in parallel worktrees (disjoint footprints). Wave 2 runs 2 (after 8: both write
`supervision.rs`, `supervision_verbs.rs`, the command manifest, `gateway.rs` and the gateway API contract) and 13
(after 12: both write the coding plan reader and `plan_check.rs`) in parallel. Wave 3 is 14 (after 13: the lead's
harness calls the propose that checks the plan). Wave 4 is the integration. Phases 2 and 14 are `draft` until the
owner question below is answered; 8, 11, 12 and 13 do not wait on it. Generated skill surfaces and component views are
rebuilt by the land's `verify.regenerate`, so no phase lists them. Specs and the changelog fragment are written only
in phase 15.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| New outside entry: the signed webhook route `POST /v1/signals/<source>` (phase 2), closed until a source is configured | to be filed (see Owner questions, part a) |
| New grant: the lead persona gets `workflow propose`, `workflow status` (read) and `workflow start`, `workflow gate` (through the head relay) (phase 14) | to be filed (see Owner questions, part b) |

### Split
Parallel phases by file boundary in four waves, each phase one reversible commit on the plan branch; no staged
compatibility releases, because every change is additive except phase 14's refusal, which lands together with the lead
skill that avoids it.

## Owner questions

One batched question, to be filed with `fgos questions ask` before the plan goes `ready`; only phases 2 and 14 wait.

- **What is happening.** The players plan is refreshed and can be built; two of its phases widen a trust boundary,
  which the unattended-run rule asks the owner to confirm before `ready`.
- **Cause.** (a) Phase 2 opens the first outside HTTP entry that is not behind the gateway token: a per-source HMAC
  signature is its authentication (decided in OS-D8, round 17, but never recorded as a question). (b) Phase 14 makes
  a confined lead run phases inside cases, so the lead needs the workflow verbs it does not hold today
  (`head-permissions.v1.json` gives it `run`, `land`, `worktree create`, ...; no `workflow` row, so each call would
  ask the owner).
- **Options.** A (recommended): confirm both; the route stays closed until a source is configured, and the lead's
  workflow rows are limited to its own plan's worktree through the relay. Cost: two more reviewed surfaces.
  B: confirm (a) only and drop phase 14's refusal; leads keep running bare `fgos run`. Cost: OS-D21's one harness is
  not met; `fgos-cook` stays the only conductor in cases. C: hold both. Cost: OS-D8 and OS-D21 stay unbuilt.
- **Recommendation.** A: both were settled in the discussion; this only records the grant.
- **Scope and default.** Answers phases 2 and 14 only. Without an answer, phases 8, 11, 12 and 13 run and land, and
  phases 2 and 14 stay `draft`.

## Ideas for the owner

None. Nothing beyond the plan's intent was found to be needed.

## Risks and rollback

- The webhook route is an outside entry: unsigned or replayed deliveries must not raise. Phase 2's owning test sends a
  bad signature and a replayed delivery id and gets refusals; the body is carried as untrusted data and never used as a
  command, a path or a shell word.
- A lead's writing run outside a case is refused (phase 14): a lead on an old release keeps the old skill and is then
  refused. The refusal names the door to use, and the skill and the refusal land in one commit.
- `core/skills/_shared/plan-contract.md` is also in the footprint of draft plan `261217-2109`; whichever lands second
  merges at land (overlap is advice, not a block).
- Rollback: each phase is one commit on the plan branch; revert it. The plan as a whole reverts by reverting its phase
  commits in reverse wave order; no data migration is involved, and no shipped config declares a signal source or a
  `job` invocation.
