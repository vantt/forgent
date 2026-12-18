---
contract: plan-v1
title: "Orchestration skeleton, players: records read port, tool players, the general plan contract and one harness for leads"
status: draft
priority: P1
blockedBy:
  - 261122-0056-orchestration-skeleton
base: a47fadb46fd6acf506434e7136436da40b3a6404
footprint:
  - plans/261125-1125-orchestration-skeleton-players/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/workflow_verbs.rs
  - apps/fgos-gateway/src/gateway.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/portfolio_verdict.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/contracts/plan-vocabulary.v1.json
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml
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
**Phase 2 moved out on 2026-12-18** (owner, chat: "làm tiếp phase 14 và 15"): the signal entry (wake reasons, the
signed webhook route, the inbound answer adapter) goes to the gateway-cluster work as backlog row `p-jctgbaw444`,
which depends on `p-i33nf2avje` and carries the five changes of
`plans/reports/research-261218-1003-gateway-crossmachine-vs-osp-signals.md` §5. No remaining phase relies on it
(phase 8 landed without it; 14 and 15 never used `wake --trigger/--ref` or the `signal` kind).
Choices cite these decisions of discussion `ds-yb4uz2p6hz-orchestration-skeleton` §4, owner-settled 2026-11-21;
no locked decision is reopened:

- OS-D8 (now built by row `p-jctgbaw444`, not here): every outside entry goes through the one raise door and becomes
  an event first; the gateway has one signed webhook route that only calls the raise door.
- OS-D15: a tool that declares a job invocation is a player through `fgos run` itself; no second job door.
- OS-D16 (its outside-answer path moved with OS-D8 to `p-jctgbaw444`): one door for asking any person.
- OS-D20: the outside-UI ports in order: wake door (port 1, moved to `p-jctgbaw444`), portfolio read of scheduling records (port 2), command
  port over existing verbs (port 3), session placement (port 4, later).
- OS-D21: a plan follows only the general contract; mapping into guides and patterns happens at execution, approved
  once as a frame; the lead is the case's judge and runs no phase outside a case (one harness).

## Outcome

fgOS runs every player through the keeper and its existing doors, with no person watching (product priority 2):

- Scheduling records, with the keeper's latest decision on each, are readable as JSON from the CLI and the gateway
  (OS-D20 ports 2 and 3).
- A tool that declares a job invocation is a player through `fgos run` itself (OS-D15).
- A plan, whoever wrote it, needs only the general contract, and `wave` becomes optional: the resource referee
  already computes the layers. fgOS checks a foreign plan's contract when `fgos workflow propose` takes it over and
  names the broken rule (`p-f367pplkhu`). The proposal carries the plan's intended outcome and non-goals, and a lead
  can no longer run a writing phase outside a case: one harness (OS-D21).

## Acceptance criteria

Each criterion names the owning proof given in its phase file.

1. [debt-ok] Moved out on 2026-12-18 to backlog row `p-jctgbaw444` (signed signal entry and wake reasons, with
   phase 2): this plan no longer proves it; that row's doneWhen carries the criterion and its proofs.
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
- The signal entry: wake reasons, the signed webhook route and the inbound answer adapter (OS-D8, OS-D16, OS-D20
  port 1), moved on 2026-12-18 to backlog row `p-jctgbaw444` under the gateway-cluster work (`p-i33nf2avje`).
- Merging Questions with the Workflow gate and `fgos ask` in code (belongs to `component-authority`, OS-D16).
- Retiring `scripts/plan-contract-check.mjs` (plan `261217-2109-plan-contract-node-check-retired`); this plan never
  edits it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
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
| Where a lead's run outside a case is refused | In the head relay's `run` (`packages/run-supervisor/rust/src/head_relay.rs`), where the caller persona comes from the envelope, not in `run_request`. | A lead is a confined head and every run it makes goes through the relay; the relay already refuses by persona (`role-mismatch`). |
| Where the records verb lives | `apps/fgos/src/wiring/supervision.rs`, beside `collect_records`, its only caller; no new `scheduling.rs`. | KISS; the old plan's new file and `command-route-annotations.json` (deleted) are not needed. |
| Phase 2 leaves the plan (owner, 2026-12-18) | Moved to backlog row `p-jctgbaw444`, depending on the gateway-cluster row `p-i33nf2avje`; its phase file is deleted; its refreshed text stays in git history and its five changes in the row's notes. | The route belongs to the gateway child of `fgosd` and its adapter to the event bus's wake; building it with the cluster avoids rework. |

## Prior art (reused, and what was missing)

- Reused: the gateway's verb runner; `sources::collect_records` and the keeper history; `fgos workflow records`;
  `kind: tool` executors and `tools.rs`; the graph's layers under exclusions and the referee's
  `declared-layers-valid`; `backlog_host::plan_check` and `pack_exec::ask_plan_check`; `PLAN_SECTIONS` of the coding
  plan reader; `fgos workflow propose` and its refusals; the head relay's persona checks.
- Dropped: the branch `orchestration-skeleton/p12` (`66c320a1d`) is gone and targeted the Node script.
- Missing: a records read port; tool job invocations; wave-less plans; the plan check at
  takeover; proposal intent; the relay refusal and the lead's workflow rows.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 8 | [Scheduling records read port and command port](phase-08-records-read-port.md) | - | apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, apps/fgos-gateway/src/gateway.rs, docs/platform/herdr-web-dashboard/contracts/fgos-gateway-api-v1.yaml | 1 | ready |
| 11 | [Tool as a player through fgos run](phase-11-tool-player.md) | - | packages/execution/rust/src/tools.rs, packages/execution/rust/src/bind.rs, packages/execution/rust/src/executor_model.rs, packages/execution/rust/src/capability_resolve.rs, packages/execution/rust/tests/golden_bind.rs, packages/execution/contracts/executor-model.v1.json, packages/execution/contracts/bind.v1.json, packages/execution/engine/src/unit_run/, packages/execution/engine/src/transport/, packages/execution/engine/tests/unit_run.rs, core/config-schema/runner.schema.yaml | 1 | ready |
| 12 | [General plan contract, wave optional](phase-12-plan-contract-wave.md) | - | domains/coding/rust/src/plan/rules.rs, domains/coding/rust/src/plan/read.rs, domains/coding/rust/tests/plan_check.rs, packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/portfolio_verdict.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/contracts/plan-vocabulary.v1.json, core/skills/_shared/plan-contract.md | 1 | ready |
| 13 | [Contract check at takeover; proposal intent](phase-13-takeover-check-frame-intent.md) | 12 | apps/fgos/src/wiring/workflow.rs, apps/fgos/tests/workflow_verbs.rs, packages/workflow/rust/src/propose/, packages/workflow/rust/tests/propose.rs, domains/coding/rust/src/plan/mod.rs, domains/coding/rust/tests/plan_check.rs, core/skills/fgos-cook/references/propose.md | 2 | ready |
| 14 | [Lead runs phases inside cases; one harness](phase-14-lead-in-case.md) | 13 | packages/run-supervisor/rust/src/head_relay.rs, packages/run-supervisor/rust/tests/head_relay.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/contracts/head-request-refusals.v1.json, packages/session-host/contracts/head-permissions.v1.json, core/skills/fgos-lead/SKILL.md | 3 | draft |
| 15 | [Integration](phase-15-integration.md) | 8, 11, 12, 13, 14 | docs/platform/supervision/spec.md, docs/platform/workflow/spec.md, docs/platform/runner/spec.md, docs/platform/run-supervisor/spec.md, changelog.d/, plans/261125-1125-orchestration-skeleton-players/ | 4 | draft |

Waves: wave 1 runs 8, 11 and 12 in parallel worktrees (disjoint footprints). Wave 2 is 13 (after 12: both write the
coding plan reader and `plan_check.rs`). Wave 3 is 14 (after 13: the lead's harness calls the propose that checks the
plan). Wave 4 is the integration. Phase 2 moved out of the plan on 2026-12-18 (row `p-jctgbaw444`). Phase 14 is
`draft` until the owner's grant is recorded on `q-x6m4ptz4po`; 8, 11, 12 and 13 do not wait on it. Generated skill
surfaces and component views are rebuilt by the land's `verify.regenerate`, so no phase lists them. Specs and the
changelog fragment are written only in phase 15.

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
| New grant: the lead persona gets `workflow propose`, `workflow status` (read) and `workflow start`, `workflow gate` (through the head relay) (phase 14) | q-x6m4ptz4po: answered A by owner in chat 2026-12-18; recorded by the owner on q-x6m4ptz4po |

### Split
Parallel phases by file boundary in four waves, each phase one reversible commit on the plan branch; no staged
compatibility releases, because every change is additive except phase 14's refusal, which lands together with the lead
skill that avoids it.

## Owner questions

One question, filed as `q-x6m4ptz4po` (boundary `grant`, ref `plan:261125-1125-orchestration-skeleton-players`);
only phase 14 (and so phase 15) waits on its recorded answer. The owner approved A in chat on 2026-12-18 ("làm tiếp
phase 14 và 15"); the answer is recorded by the owner on the question, never by an agent.

- **What is happening.** Phase 14 makes a confined lead run its writing phases inside workflow cases (OS-D21, one
  harness); a lead's writing run with no case is refused `lead-run-outside-case`. Phase 2 (the signal route) left this
  plan for row `p-jctgbaw444`, so only the lead grant is asked.
- **Cause.** `head-permissions.v1.json` gives the lead `run`, `land`, `worktree create`, ...; no `workflow` row, so
  each propose, start or gate call would ask the owner. Widening a persona's grant is beyond the unattended-run rule.
- **Options.** A (recommended): grant `workflow propose` and `workflow status` as read rows and `workflow start` and
  `workflow gate` as relay verbs limited to the lead's own plan worktree. Cost: one more reviewed persona surface.
  B: no grant; drop phase 14's refusal and leads keep running bare `fgos run`. Cost: OS-D21's one harness is not met;
  `fgos-cook` stays the only conductor in cases. C: hold phase 14. Cost: OS-D21 stays unbuilt and phase 15 waits.
- **Recommendation.** A: settled in the discussion and approved in chat; the question only records the grant.
- **Scope and default.** Answers phase 14's lead rows and refusal only; no other persona and not the signal route.
  No default applies (trust-boundary grant): phases 14 and 15 stay `draft` until the answer is recorded.

## Ideas for the owner

None. Nothing beyond the plan's intent was found to be needed.

## Risks and rollback

- A lead's writing run outside a case is refused (phase 14): a lead on an old release keeps the old skill and is then
  refused. The refusal names the door to use, and the skill and the refusal land in one commit.
- `core/skills/_shared/plan-contract.md` is also in the footprint of draft plan `261217-2109`; whichever lands second
  merges at land (overlap is advice, not a block).
- Rollback: each phase is one commit on the plan branch; revert it. The plan as a whole reverts by reverting its phase
  commits in reverse wave order; no data migration is involved, and no shipped config declares a `job` invocation.
