---
contract: plan-v1
title: Split machine-link out of message-bus, then give message-bus its message types
status: draft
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
  - packages/process/rust/src/spawn.rs
  - test/architecture.test.mjs
  - Cargo.toml
  - Cargo.lock
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/message_bus/**
  - changelog.d/261229-0955-message-types.md
  - apps/fgos/contracts/bus-subscriptions.v1.json
  - apps/fgos/tests/message_bus_notice.rs
  - apps/fgos/tests/message_bus_world/mod.rs
  - apps/fgos/tests/supervision_verbs.rs
  - docs/platform/supervision/spec.md
  - packages/land/contracts/bus-events.v1.json
  - packages/questions/contracts/bus-events.v1.json
  - packages/identity/contracts/bus-events.v1.json
  - packages/identity/contracts/bus-subscriptions.v1.json
  - plans/261229-0955-machine-link-and-message-types/**
  - plans/reports/live-proof-261229-1335-store-link-delay-fg-server2.md
  - plans/discussions/ds-j63lxb55ws-fleet-coordination/**
  - plans/backlog/p-wwrnes2bub-*.md
  - plans/backlog/p-wkfhqrhxk5-*.md
source:
  - p-jkyxkkojjl
  - p-wwrnes2bub
  - p-wkfhqrhxk5
created: 2026-12-29
---

# Outcome

The link between the owner's machines is the component `machine-link`, and `message-bus` is the protocol on top of it
(phase 1). `message-bus` also gets event, query and command as its default message types, a closed channel list and a
name filter for events (phase 2, row `p-wwrnes2bub`).

# Acceptance criteria

1. [core] `machine-link` is a declared component with owns, mustNotOwn and spec: `fgos coding authority model`.
2. [core] message-bus depends on machine-link and never the reverse: `fgos coding authority check --diff 7d1ac39126`.
3. [core] The frame limits are in `packages/machine-link/contracts/link.v1.json`: `cargo test -p fgos-machine-link`.
4. [core] `machine link` and `machine bridge` are no other names of message-bus: `fgos coding authority model`.
5. [core] Behaviour is unchanged and fgosd keeps one process: `cargo test -p fgos-message-bus-program`.

6. [core] An event reaches every subscriber and one failure does not stop the others: `cargo test -p fgos-message-bus --test fanout`.
7. [core] A query and a command have one receiver and one reply in parts, which can be cancelled, survives a short link
   loss, ends on a long one, and is answered at once for an older machine: `cargo test -p fgos-message-bus --test decide`,
   `cargo test -p fgos-message-bus-program --test program`.
8. [core] Events share the one channel `broadcast`; the `mail` and `store-sync` channels are unchanged, and a machine on an
   older release is sent no event and still gets mail and Store events: `cargo test -p fgos-message-bus --test decide`.
9. [core] A subscriber gets the event names it declared and nameless items; queued events merge by machine, project and
   name: `cargo test -p fgos-message-bus --test fanout`, `--test decide`.
10. [core] An undeclared name is refused at the send door: `cargo test -p fgos-message-bus --test outbox`.
11. [core] A read-only verb shows the declared map and live counts per name: `cargo test -p fgos message_bus`.

# Non-goals

Two protocols on one listener; resumable streams; a receiver of queries or commands (`fleet-coordination`); the `store-sync` rename (another plan, on main).

# Authority map

| New thing | Model row | Note |
|---|---|---|
| component machine-link | machine-link | at: packages/machine-link/rust/src/lib.rs; stack=T0-native, hexagon=infra, orchestration-ring=none |
| contract machine-link/link.v1 | machine-link/link.v1 | |

# Phases

| id | title | dependsOn | footprint | status |
|---|---|---|---|---|
| 1 | Split the link into `machine-link` (`p-jkyxkkojjl`) | - | `packages/machine-link/**`, `packages/message-bus/**`, `packages/component-authority/model/**`, `docs/**`, `test/architecture.test.mjs`, `Cargo.toml`, `Cargo.lock` | done |
| 2 | Message types (`p-wwrnes2bub`) | 1 | `packages/message-bus/**`, `apps/fgos/src/wiring/message_bus/**`, `docs/platform/message-bus/**` | running |

The component `machine-link` was approved by the owner (`q-ekswydjuk5`) and declared through the authority door.

# Unattended run

## Host steps
`fgos coding verify --base main --worktree <worktree>`, run by the lead after phase 2.

## Cleanup
The fixed cleanup.

## Beyond the rule
A new component (`machine-link`): approved, `q-ekswydjuk5`.

## Split
One plan, two phases in order: the row `p-wwrnes2bub` depends on `p-jkyxkkojjl`.

# Owner questions

- `q-ekswydjuk5` Approve the new component machine-link? Answered: approve.

# Risks and rollback

A wire or behaviour change by mistake would cut two machines apart: the program tests prove the link and the services
together. Rollback: revert the branch before it lands; no state, config or release is touched.
