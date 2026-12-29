---
contract: plan-v1
title: "fleet-coordination: ask and order another of the owner's machines through one closed door"
status: draft
blockedBy: []
footprint:
  - plans/261229-1210-fleet-coordination/**
  - packages/fleet-coordination/**
  - packages/distribution/contracts/fleet-operations.v1.json
  - packages/session-host/contracts/fleet-operations.v1.json
  - packages/supervision/contracts/fleet-operations.v1.json
  - packages/message-bus/rust/service/**
  - packages/message-bus/contracts/channels.v1.json
  - packages/component-authority/model/**
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - core/config-standard/fleetCoordination.yaml
  - core/config-schema/fleetCoordination.schema.yaml
  - apps/fgos/Cargo.toml
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/fleet/**
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/store_host.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/fleet_query.rs
  - apps/fgos/tests/fleet_command.rs
  - Cargo.toml
  - Cargo.lock
  - test/architecture.test.mjs
  - core/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/fleet-coordination/**
  - docs/platform/message-bus/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/reading-map.md
  - changelog.d/261229-1210-fleet-coordination.md
source:
  - plans/discussions/ds-j63lxb55ws-fleet-coordination/DISCUSSION.md
  - p-npjpgarwkb
created: 2026-12-29
---

# fleet-coordination

Mode: high-risk. Flags: a new trust boundary (another machine starts and stops sessions here), permission rows, a new
stored event shape, a new component. "The discussion" is the source above; D1 to D27, its §6 design and its 13
acceptance criteria are not reopened. Approval: `q-s2bwwknloh` (option A, the design; it grants no code land, release or
switch). The approval is recorded on branch `discussion/ds-j63lxb55ws-fleet-coordination`. `impact-analysis`: not queried
by this plan; each code phase asks `fgos dispatch decide --for impact-analysis` first.

## Starting condition

This plan builds on `plans/261229-0955-machine-link-and-message-types`, which lives only on branch
`plan/machine-link-and-message-types` (read at `a0c62f8468`, status running, nothing of it on main). `blockedBy` cannot
name it until its directory is on main; when it lands, the planner adds it to `blockedBy` and re-reads the facts below.
No phase starts before that land.

Read from that branch (source only, no test was run):

| It provides | It does not provide (this plan builds it) |
|---|---|
| channels `fleet-query`, `fleet-command`, type query/command, receiver `fleet-coordination`, body 16384, reply part 32768, window 256, deadline 600 s | any receiver: `deliver` answers both channels `not-ready` |
| `outbox::submit`, `outbox::cancel`; one delivery per received call; reply lines `part`... then one final; cancel kills the receiver process; `unknown-channel` to an older bus | a sending verb; a waiting caller; a per-call deadline (`submit` always takes the channel's 600 s) |
| `unreachable` at once with no usable peer in the project, and after 15 s of lost link | at-most-once: the bus forgets taken calls on restart, so the receiver dedups by (machine, call id) |
| the reply comes back through the same `deliver --channel` door, body `{id, seq, answer, code, body}` | a marker telling a reply from a request: the only difference is the body shape |
| event names declared per producer, the send door refusing an undeclared one, `broadcast`, per-subscriber name filter, nameless to all | a guard that the command channel list is exactly the reviewed one |

So discussion criteria 3, 4, 5, 11, 12 and the channel half of 13 are that plan's criteria 6 to 11. This plan only
re-proves them on the combined tree and adds the missing guard (phase 1). One point of criterion 3 ("an undeclared
subscription breaks the build") is met there by a test that runs in the pre-land verify
(`every_declared_name_has_a_producer_and_a_subscriber...` in `declared.rs`), not by a compile error; this plan keeps that
as the build gate.

## Design choices of this plan

1. **Pure core, thin wiring.** `packages/fleet-coordination/rust` holds the declarations, the allow list, the ordered
   judgement of a request and the call record's fold; `apps/fgos/src/wiring/fleet/` holds the effects (D18).
2. **Reply or request.** A delivered body with an `answer` field is a reply. A request body is `{op, args, requestedBy}`
   with unknown fields refused, so it can never carry one. A reply is kept only when this checkout has a pending call of
   that id to the machine the item came from.
3. **A call never runs late (D9).** The bus gets a per-call lifetime (phase 2), 60 s for a command, and the sender
   cancels when it stops waiting.
4. **Commands always go detached.** The door records the call, writes a ticket, starts `fgos internal fleet run` and
   replies with the ticket id, so a cancel or a lost link that kills the delivery cannot kill the act half way. The
   ticket file format and `create`/`read`/`settle` of `fgos_run_supervisor::head_ticket` are reused (D7) under the role
   `head:fleet-<machine>`, which `ticket_dir` already accepts and no persona can claim. The `head-ticket` runner itself
   is not used: it admits argv by persona row and wakes a head, and a remote caller has neither.
5. **At most once.** Under a lock `fleet-command`: read the record for (machine, call id); accepted with no outcome and
   no live runner is `unknown`; an absent id is appended `command-accepted` before anything runs (D9, D10).
6. **The switch is the machine's own.** `fleetCoordination.commands.enabled`, default false, read from the machine's
   configuration layer only, because project configuration is tracked in git and would turn other machines on. It is
   added to `protectedConfigPaths`, so no head can set it with `config patch`.
7. **Record retention.** Ledger `project:fleet-coordination`: `durable: git-window`, `keep: 30`, `state: mergeable`,
   fold `fleetCalls` (D10: a snapshot plus recent events).
8. **Sender roles are permission rows only.** `fleet ask` and `fleet record` are read verbs, so every head may run them;
   `fleet start` and `fleet stop` get `deny` on persona `head` and `allow` on `supervisor` (the secretary inherits it).
   The receiving side judges no role.

Verbs: `fgos fleet ask <machine> <query>`, `fgos fleet start|stop <machine> --persona <p> --name <n> [--project <id>]`,
`fgos fleet record`; detached runner `fgos internal fleet run`.

Operations (D24), each declared by its owner and listed again in the door's allow list:

| name | kind | owner |
|---|---|---|
| `distribution.running-builds` | query | distribution |
| `session-host.sessions`, `session-host.ticket` | query | session-host |
| `supervision.room`, `supervision.open-plans` | query | supervision |
| `session-host.start`, `session-host.stop` | command | session-host |

## Outcome

An agent on one of the owner's machines asks another machine a listed question, and the secretary, the supervisor or the
owner starts and stops a head there, through one closed, recorded door that runs inside the receiving project's activated
release, with commands switched off by default.

## Acceptance criteria

1. [core] A query for `distribution.running-builds` is answered by a receiving project with no agent session: `fgosd`
   and `message-bus` installed versions, and each project's `artifactDigest`, `sourceRevision` and activation instant; no
   path; unreadable is `unknown`; an older shared project is skipped for the next one, and none left says `not-supported`
   (D16, D17, D19): `cargo test -p fgos --test fleet_query`.
2. [core] `fleet-coordination` is declared with D1/D23 ownership and `message-bus` depends on no producer or receiver:
   `fgos coding authority check --diff main`.
3. [core] The event part holds on the combined tree (discussion criteria 3, 4, 5, 11, 12):
   `cargo test -p fgos-message-bus --test fanout`, `--test decide`, `--test outbox`.
4. [core] A listed query is answered in parts and can be cancelled, and a name outside the list or a malformed field is
   refused, each with a test: `cargo test -p fgos-fleet-coordination`, `cargo test -p fgos --test fleet_query`.
5. [core] The remote list holds exactly the operations of the table above, none in `closedReads` or `cageReads`; a
   declared but unlisted operation is refused; the `command` channels are exactly `fleet-command`, with receiver and
   reason: `cargo test -p fgos-fleet-coordination`.
6. [core] One command id runs once, also after a redelivery; switch off refuses; every accept or refusal of a command and
   every refused query is one record event: `cargo test -p fgos --test fleet_command`.
7. [core] Only supervisor, secretary and the owner may start or stop; lead, planner, shaper, coach and `head` are denied;
   no flag sets the asker's role: `cargo test -p fgos-session-host --test permissions`.
8. [core] A remote lead start is refused when lead admission says no room or cannot be read, by the same function
   admission uses: `cargo test -p fgos --test fleet_command`.
9. [core] A command not delivered within its lifetime, or given up on, does not run later:
   `cargo test -p fgos-message-bus --test decide`, `cargo test -p fgos --test fleet_command`.
10. [core] An independent reader reviewed the command door and every finding has a disposition:
    `plans/261229-1210-fleet-coordination/reports/security-review.md`.
11. [core][live-proof: supervisor] Between fg-server and fg-server2 on the activated release, the build question is
    answered in under 5 s with no agent session on the far machine, and a head is started and stopped from the other.

## Non-goals

The link, message types, subscribers and fan-out (plan 0955); guaranteed delivery and heavy freight; a lead starting a
head remotely (D20); free text, typing into a session, approving, config, permissions, land, activation, forwarding to a
third machine; gateway or dashboard clients of this door; extending `remote_invocation.rs` (D8); moving a running plan's
claim between machines; a query from a confined dispatched worker (it has no request socket: it asks its lead).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| component fleet-coordination | declare: component fleet-coordination | crate packages/fleet-coordination/rust; stack T3-event, hexagon domain, orchestration ring none, domain scope core; approved by `q-s2bwwknloh`; no `at` key, the placement check refuses a component not yet declared |
| allow list and request shape | declare: contract fleet-remote-operations | contract fleet-coordination/remote-operations.v1 |
| call record events | declare: contract fleet-call-events | contract fleet-coordination/event-streams.v1 |
| build operation declaration | declare: contract distribution-fleet-operations | contract distribution/fleet-operations.v1, declared by its owner (D24) |
| session operation declarations | declare: contract session-host-fleet-operations | contract session-host/fleet-operations.v1 |
| room and open-plan declarations | declare: contract supervision-fleet-operations | contract supervision/fleet-operations.v1 |
| per-call lifetime on the sender door | message-bus | |
| ticket files for a remote caller | session-host | reuse of the head ticket format; no second mechanism |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Component, declarations and the pure judgement](phase-01-component.md) | - | packages/fleet-coordination/**, packages/distribution/contracts/fleet-operations.v1.json, packages/session-host/contracts/fleet-operations.v1.json, packages/supervision/contracts/fleet-operations.v1.json, packages/component-authority/model/**, Cargo.toml, Cargo.lock, test/architecture.test.mjs | 1 | draft |
| 2 | [A caller bounds a call's lifetime](phase-02-call-lifetime.md) | - | packages/message-bus/rust/service/**, packages/message-bus/contracts/channels.v1.json, docs/platform/message-bus/spec.md | 1 | draft |
| 3 | [Ask a machine what it runs](phase-03-first-query.md) | 1, 2 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/Cargo.toml, apps/fgos/tests/fleet_query.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json | 2 | draft |
| 4 | [The other listed questions](phase-04-other-queries.md) | 3 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/fleet_query.rs | 3 | draft |
| 5 | [The command door](phase-05-command-door.md) | 4 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/store_host.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/tests/fleet_command.rs, packages/fleet-coordination/**, packages/holder-lock/contracts/lock-registry.v1.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/config/contracts/fixtures/**, core/config-standard/fleetCoordination.yaml, core/config-schema/fleetCoordination.schema.yaml | 4 | draft |
| 6 | [Independent security review of the command door](phase-06-security-review.md) | 5 | plans/261229-1210-fleet-coordination/reports/security-review.md | 5 | draft |
| 7 | [Review fixes, docs, skills and integration](phase-07-integration.md) | 6 | docs/**, core/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, changelog.d/261229-1210-fleet-coordination.md, apps/fgos/**, packages/fleet-coordination/**, plans/261229-1210-fleet-coordination/** | 6 | draft |

The first query is usable and could land after phase 3. Phases 3 to 5 share the wiring directory and stay serial.
Estimated size about 3000 lines with tests, the figure the approval question gave.

## Overlap with other plans

`fgos supervisor footprint` on 2026-12-29:

- `261226-1826-allocator-ledger-and-board` (running): `apps/fgos/src/wiring/**`, `apps/fgos/src/{routing,cli_projector}.rs`,
  `apps/fgos/Cargo.toml`, `Cargo.lock`, `head-permissions.v1.json` and its test, both command contracts, the config
  fixtures, `lock-registry.v1.json`, `packages/supervision/**`, `component-authority/model/contracts.yaml`,
  `core/skills/**`, `docs/platform/**`. Its phase 9 ("machines start only their own list") and hold and release change
  what "may this machine take a lead" means. **Phase 5 starts after that plan is done** (parked with
  `lifts: plans/261226-1826-allocator-ledger-and-board`) and calls the admission it leaves; phases 1 to 4 run beside it
  and merge main often.
- `261228-2356-shaper-self-serve-and-intent-router` (running): `apps/fgos/src/wiring/**`, `apps/fgos/tests/**`,
  `routing.rs`, `cli_projector.rs`, `head-permissions.v1.json` and its test, both command contracts, `core/skills/**`,
  skill copies, `docs/platform/**`, `packages/session-host/**` rows. No ordering: rows are added, not rewritten;
  conflicts are met at land.
- `261229-0955-machine-link-and-message-types`: `message-bus/**`, `wiring/message_bus*`: a real ordering (Starting
  condition).

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan worktree> | lead |

The live proof is not a host step: the closing report names it as one follow-up row for the supervisor, which needs the
release activated and the switch turned on by the owner on the receiving machine.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| new component `fleet-coordination` | `q-s2bwwknloh` |
| new trust boundary: a confirmed machine starts and stops heads here (switch off by default), with new permission rows | `q-s2bwwknloh` |
| new `protectedConfigPaths` key for the switch | in the plan approval question, not asked yet |

### Split

One plan in serial layers, queries before commands, because both ends ship together and no old path has to stay; the
reverse path is the branch revert before the land and the switch (off) after it.

## Owner questions

- The plan approval (`approve-end-state`), not asked yet: the plan, the `protectedConfigPaths` key, and the run frame
  `Run frame: dispatches=28, mutatingDispatches=12, rigorFloor=standard`.
- Turning the switch on, on each machine, stays the owner's own act at the live proof.

## Reality check

Reader: not read yet; a reader that did not write the plan is required before `ready`.
Worst case: a forged or replayed item starts or stops heads on a machine; bounded by the confirmed-machine key, the
closed list, the switch and the record.
Not checked: everything, until the reader has run.

None.

## Risks and rollback

| risk | handling |
|---|---|
| a local unconfined agent writes a command into the outbox and skips the sender's permission rows | the design trusts the machine; confined agents cannot write `.fgos/runtime`; in the security review |
| a local process runs `internal message-bus deliver --channel fleet-command` with a forged `from` | the door refuses under a head or session identity; an unconfined process could already run `session start` itself, but the record then names a false machine: in the security review |
| the bus-spawned process lacks the terminal environment a head start needs | phase 5 proves it with the project environment `fgosd` lends; a refusal is recorded, nothing half started |
| a project on an older release receives the reply and drops it | the sender offers a call only from a project whose activation is the running release |
| the record ledger is wrong when two clones write alternately | phase 5 tests with two converted clones |

Rollback: revert the plan branch before the land. After a land and release, the switch off closes the command path on
that machine; a revert removes the verbs and the channels answer `not-ready` again.
