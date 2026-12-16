# Agent Coordination Spec

```txt
Document type: Spec
Audience: Human reviewer, maintainer and implementation agent
Purpose: Route current execution to its code and runner-spec owners, retaining verified boundaries
Design status: Accepted at atomic cutover
Implementation: Current execution is owned by CollaborationPattern and the Workflow runner
Provenance: Whole-area reframe recorded conservation authority; complete classified input preserved in history/retired-engine (one snapshot per retired document)
Writer type: Human + agent coauthor
Canonical for: Current-owner navigation and verified boundaries; not a second runtime specification
Use this when: Locating current execution owners or auditing historical claims
Do not use this for: Reinstating the retired coordination engine as current implementation
Last reviewed: No current review date recorded; retained source dates are historical
Related:
- docs/platform/agent-coordination/README.md
- docs/platform/runner/spec.md
- docs/platform/agent-coordination/history/retired-engine/spec.md
Supersedes: Stale current-state framing only; all old claims are preserved verbatim
Superseded by: Runtime ownership in docs/platform/runner/spec.md#spec-runner-vòng-tự-hành
Carriage note: Retirement framing and current-owner navigation
```

The coordination engine was retired in `2180b4e72701bb090288af8fe8021008d9d42079`. This page routes current execution to [the runner spec](../runner/spec.md) and preserves verified boundaries; the [complete former spec](history/retired-engine/spec.md#literal-snapshot) is non-authority history.

## Current Summary

Current Unit collaboration is selected by CollaborationPattern; executable
Workflow nodes call the Unit execution core. This is a current-owner map,
not an assertion that the retired coordination engine is a current prerequisite or entity.
Evidence: src/runner/execution/loops/index.mjs (retired; last at `85760c6f2`):34-46; src/workflow/runner.mjs:419-428.

Current execution owners are:

- CollaborationPattern for Unit runs: `src/runner/execution/loops/index.mjs`. (retired; last at `85760c6f2`)
- The Workflow runner: `src/workflow/runner.mjs` (retired; last at `3fda0e6433`).
- Their current contract: [docs/platform/runner/spec.md](../runner/spec.md#spec-runner-vòng-tự-hành), not the retired CoordinationSession engine.
- Assignment/Run dispatch: `src/runner/dispatch/assignment.mjs`, `plan.mjs`, `assignment-runner.mjs` and `run-result.mjs`; the current [dispatch contract](contracts/assignment-run-runresult.md) and [control-plane owner](architecture/dispatch-control-plane.md) retain that boundary. (retired; last at `85760c6f2`)

## Scope

For current execution ownership read [the runner spec](../runner/spec.md). The complete former scope is preserved in the [retired-engine snapshot](history/retired-engine/spec.md#literal-snapshot); it is not an ownership claim for a current engine.

## Non-Scope

This area does not own:

- Work lifecycle authority, state transitions, merge, or branch lifecycle;
- host command/provider process routing, owned by
  [host-invocation-routing](../host-invocation-routing/README.md);
- installation, activation, release manifest, setup/doctor, or runtime identity,
  owned by [packaging-distribution](../packaging-distribution/README.md);
- project-local account inventory for provider capacity;
- proposal approval by path rename alone.

## Actors And Surfaces

| Surface | Current owner |
|---|---|
| Unit execution | `packages/execution/engine/src/unit_run/run.rs` and `src/runner/execution/loops/index.mjs` (retired; last at `85760c6f2`) |
| Workflow execution | `src/workflow/runner.mjs` (retired; last at `3fda0e6433`) |
| Assignment/Run dispatch and normalization | `src/runner/dispatch/assignment.mjs`, `plan.mjs`, `assignment-runner.mjs`, `run-result.mjs` (retired; last at `85760c6f2`) |
| Retired coordination CLI | [Historical snapshot](history/retired-engine/spec.md#literal-snapshot), not a current public door |

## Core Entities

Current entities include `src/runner/execution/unit.mjs`, `src/runner/execution/loops/index.mjs`, Workflow definitions/runs, Assignment, Run, RunResult and the compiled DispatchPlan. Unit/Workflow execution uses the pattern/Workflow runners; Assignment construction, plan compilation, attempt admission and result normalization retain their dispatch-module owners listed above. This is not an exclusive three-entity list. The retired engine schemas are preserved verbatim in the linked historical snapshot, not current runtime prerequisites. (retired; last at `85760c6f2`)

## Operations And Flows

Current sequencing and collaboration belong to the Workflow proposer (`packages/workflow/rust/src/proposer.rs`) and `src/runner/execution/loops/index.mjs`. The former engine flow/status table is [preserved history](history/retired-engine/spec.md#literal-snapshot), not evidence that those flows are shipped. (retired; last at `85760c6f2`)

## Contracts Owned

Unit/Workflow execution ownership is described by [docs/platform/runner/spec.md](../runner/spec.md#spec-runner-vòng-tự-hành). The surviving Assignment/Run dispatch contract is retained in this area's current contract and architecture documents; the runner spec does not supersede their complete recovery/control details.

| Contract reading | Owner |
|---|---|
| Current execution | [Runner spec](../runner/spec.md) and its executable owners |
| Assignment, Run, RunResult and recovery/control boundaries | [Assignment contract](contracts/assignment-run-runresult.md), [dispatch architecture](architecture/dispatch-control-plane.md), [recovery](architecture/runtime-recovery-design.md), [run control](architecture/run-handle.md) |
| Former coordination engine | [Verbatim historical spec](history/retired-engine/spec.md#literal-snapshot); not current schema authority |

## Contracts Consumed

| Contract area | Owner | Agent Coordination use |
|---|---|---|
| Work lifecycle and state | Work-state / runner specs | Optional Work integration; Work remains lifecycle authority. |
| Host invocation and provider routing | [host-invocation-routing](../host-invocation-routing/README.md) | Adjacent process-routing authority; this page does not claim that every Node dispatch path consumes that component. |
| Packaging/distribution | [packaging-distribution](../packaging-distribution/README.md) | Runtime identity, activation, setup/doctor, and release packaging are link-only external authority. |
| Confinement Authority | [confinement-authority spec](../agent-confinement/spec.md) | Execution confinement evidence and attestation may be consumed by dispatch paths. |

## Implementation Status

The coordination CLI/engine was removed in `2180b4e72701bb090288af8fe8021008d9d42079`. Current execution is inspected through the Rust Execution crates (`packages/execution/engine/`, `packages/execution/rust/`), `src/workflow/` and the Node that remains under `src/runner/execution/` and `src/runner/dispatch/`. `CoordinationSession` survives only as an ownership label that dispatch refuses to act on: `packages/execution/engine/src/planning/reconciliation.rs` (reconcile) and `apps/fgos/src/wiring/dispatch_subs/recover.rs` (recover) name the session's own recovery door instead of linking or adopting the run. Their presence does not restore the retired CLI/engine. The dated implementation/status table is [preserved verbatim](history/retired-engine/spec.md#literal-snapshot).

The former claim-by-claim evidence table is [retained history](history/retired-engine/verification/implementation-alignment.md#literal-snapshot), not proof of current implementation.

## Known Gaps

The former gap/status list is [retained verbatim](history/retired-engine/spec.md#literal-snapshot). It is not a current implementation backlog; use [the current owner](../runner/spec.md) when assessing present execution.

## Related Files

| Relationship | File |
|---|---|
| area portal | [README.md](README.md) |
| current owner | [runner spec](../runner/spec.md) |
| complete former spec | [retired-engine snapshot](history/retired-engine/spec.md#literal-snapshot) |
| former implementation alignment | [historical snapshot](history/retired-engine/verification/implementation-alignment.md#literal-snapshot) |

## Decision history — retired vocabulary qualifications

The exact former qualifications below retain their original meaning. They name
retired schemas, not live prerequisites; no historical symbol is renamed.

Do not use this for: Reinstating CoordinationSession, CoordinationProtocol or FlowDefinition as current implementation

not an assertion that CoordinationProtocol is a current prerequisite or entity.

CoordinationSession and FlowDefinition remain verbatim [history](history/retired-engine/spec.md#literal-snapshot), not current runtime prerequisites.
