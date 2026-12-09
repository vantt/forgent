# Phase 2 mismatches (report mode, measured before the problems were turned on)

Run: `fgos authority check --all --json` on the phase branch with the two rules active over the unchanged model.
Violation counts at that run: 588 (hexagon order-downward 156, port-wiring 424, orchestration-ring 8, stack 0,
domain-scope 0); unchanged after the model fixes (no layering value was touched).

## Status (2)

| row | model said | code | fix |
|---|---|---|---|
| graph | designed | `packages/graph/rust` crate with tests, depended on by apps/fgos, supervision, node-addon | status live |
| resource-referee | designed | `packages/resource-referee/rust` crate with tests, depended on by apps/fgos, supervision | status live |

## Consumers with no edge (26 pairs), all removed from `contracts.yaml`

No import, crate dependency or contract-path text from the consumer's paths into the provider.

| contract | consumers removed |
|---|---|
| CTR001 | execution-core |
| CTR002 | workflow (wrong: `src/workflow/*` states "MUST NOT import src/state/**", its `store.mjs` is its own ledger) |
| CTR004 | questions |
| CTR011 | dispatch-transport |
| CTR012 | execution-core, coding-domain, domain-components, group-thinking |
| CTR013 | dispatch-transport, coding-domain |
| docs.runner/unit-run-result | observe, work-state, group-thinking |
| observe/observe-names, observe.eval.v1, observe.friction.v1, observe.observation.v1, observe.record.v2 | runner (each) |
| run-result/run-result.read.v1 | runner, work-state, group-thinking |
| run-result/unit-summary.read.v3 | work-state, group-thinking |
| agent-context-engine/effective-rules.v1 | packaging-distribution |
| agent-start-context/start-request.v1 | packaging-distribution |
| agent-start-context/start-context.v1 | packaging-distribution |

No contract was left with zero consumers.

## Likely hidden dependencies (real consumption the readers cannot see)

- packaging-distribution -> agent-context-engine / agent-start-context: `src/setup/instruction-projections.mjs` reads
  `effective-rules.v1` and calls `fgos internal start-context compose` (a process exec).
- questions -> work-state (CTR004): `fgos questions` reads Work gates through the doctor bridge request `work-questions`
  (a request, not an import).
- runner -> observe contracts: records reach the observe store through events, not imports.
- domains/coding, domain-components, group-thinking -> CTR012 / CTR013: workflow definitions and skill text consume the
  stage-operation and run-result contracts as data and prose.
