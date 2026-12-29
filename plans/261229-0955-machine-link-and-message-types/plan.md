---
contract: plan-v1
title: Split machine-link out of message-bus, then give message-bus its message types
status: running
blockedBy: []
footprint:
  - packages/machine-link/**
  - packages/message-bus/**
  - packages/component-authority/model/**
  - docs/platform/machine-link/**
  - docs/platform/message-bus/**
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/reading-map.md
  - test/architecture.test.mjs
  - Cargo.toml
  - Cargo.lock
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/message_bus/**
  - plans/261229-0955-machine-link-and-message-types/**
base: 7d1ac39126303867a7d3d238ef81aec663d352e2
source:
  - p-jkyxkkojjl
  - p-wwrnes2bub
created: 2026-12-29
---

# Outcome

The link between the owner's machines is the component `machine-link`, and `message-bus` is the protocol on top of it
(phase 1). `message-bus` then gets event, query and command as its default message types (phase 2, row
`p-wwrnes2bub`, not started; its criteria are written before it starts).

# Acceptance criteria

1. [core] `machine-link` is a declared component with owns, mustNotOwn and spec: `fgos coding authority model`.
2. [core] message-bus depends on machine-link and never the reverse: `fgos coding authority check --diff 7d1ac39126`.
3. [core] The frame limits are in `packages/machine-link/contracts/link.v1.json`: `cargo test -p fgos-machine-link`.
4. [core] `machine link` and `machine bridge` are no other names of message-bus: `fgos coding authority model`.
5. [core] Behaviour is unchanged and fgosd keeps one process: `cargo test -p fgos-message-bus-program`.

# Non-goals

Two protocols on one listener; long, cancellable or resumable streams; a rename of the `events` channel.

# Authority map

| New thing | Model row | Note |
|---|---|---|
| component machine-link | declare: component machine-link | at: packages/machine-link/rust/src/lib.rs; stack=T0-native, hexagon=infra, orchestration-ring=none; row in `machine-link.component.json` |
| contract machine-link/link.v1 | declare: contract machine-link/link.v1 | row in `machine-link.contract.json` |

# Phases

| id | title | dependsOn | footprint | status |
|---|---|---|---|---|
| 1 | Split the link into `machine-link` (`p-jkyxkkojjl`) | - | `packages/machine-link/**`, `packages/message-bus/**`, `packages/component-authority/model/**`, `docs/**`, `test/architecture.test.mjs`, `Cargo.toml`, `Cargo.lock` | running |
| 2 | Message types (`p-wwrnes2bub`) | 1 | `packages/message-bus/**`, `apps/fgos/src/wiring/message_bus/**`, `docs/platform/message-bus/**` | ready |

Phase 1 is open on one step: the component declaration needs an approval the door accepts (an answered owner question
or a settled decision). None exists yet: `ds-tavwapf4xk#D2` decided one component. After it:

```bash
fgos coding authority declare --kind component --row plans/261229-0955-machine-link-and-message-types/machine-link.component.json --approved-by <q-id> --dir <worktree>
fgos coding authority declare --kind contract --row plans/261229-0955-machine-link-and-message-types/machine-link.contract.json --dir <worktree>
```

# Unattended run

## Host steps
`fgos coding verify --base main --worktree <worktree>`, run by the lead after phase 2.

## Cleanup
The fixed cleanup.

## Beyond the rule
A new component (`machine-link`): waits on the approval above.

## Split
One plan, two phases in order: the row `p-wwrnes2bub` depends on `p-jkyxkkojjl`.

# Owner questions

None asked. The approval the component declaration needs (phase 1 above) is open.

# Risks and rollback

A wire or behaviour change by mistake would cut two machines apart: the program tests prove the link and the services
together. Rollback: revert the branch before it lands; no state, config or release is touched.
