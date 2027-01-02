---
contract: plan-v1
title: "fleet-coordination: ask and order another of the owner's machines through one closed door"
status: running
blockedBy:
  - 261229-0955-machine-link-and-message-types
footprint:
  - plans/261229-1210-fleet-coordination/**
  - packages/fleet-coordination/**
  - packages/distribution/contracts/fleet-operations.v1.json
  - packages/session-host/contracts/fleet-operations.v1.json
  - packages/supervision/contracts/fleet-operations.v1.json
  - packages/config/contracts/fleet-operations.v1.json
  - packages/supervision/rust/**
  - packages/message-bus/rust/service/**
  - packages/message-bus/contracts/channels.v1.json
  - packages/component-authority/model/**
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - core/config-standard/fleetCoordination.yaml
  - core/config-schema/fleetCoordination.schema.yaml
  - packages/config/rust/src/bundle.rs
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/src/cli_projector.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/fleet/**
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/store_host.rs
  - apps/fgos/src/wiring/kept_rules.rs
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
  - p-tf7t35edtb
created: 2026-12-29
lead: lead:FLEET
host: fg-server2-jdp2bv
base: 618ad78e45333ac7b1f2dc2aa7979b6bae1a2339
---

# fleet-coordination

Mode: high-risk. Flags: a new trust boundary (another machine starts and stops sessions here), permission rows, a new
stored event shape, a new component. "The discussion" is the source above; D1 to D27, its §6 design and its 13
acceptance criteria are not reopened. Approval: `q-s2bwwknloh` (option A, the design; it grants no code land, release or
switch), recorded in the discussion, which is on main. `impact-analysis`: not queried
by this plan; each code phase asks `fgos dispatch decide --for impact-analysis` first.

## Starting condition

This plan builds on `plans/261229-0955-machine-link-and-message-types` (`blockedBy`), done and on main at `8d6ae5f5ae`
and released; the link is now the component `machine-link`, and the Store's link channel is `store-sync`
(`plans/261229-0955-fgos-store-verbs`, done). The facts below were read again from main after that (source only, no
test was run).

| It provides | It does not provide (this plan builds it) |
|---|---|
| channels `fleet-query`, `fleet-command`, type query/command, receiver `fleet-coordination`, body 16384, reply part 32768, window 256, deadline 600 s | any receiver: `wiring/message_bus.rs` answers neither channel, so the bus says `not-ready` |
| `outbox::submit`, `outbox::cancel`; one delivery per received call, run until the call's deadline (the new per-channel pass limits are for `broadcast` only); reply lines `part`... then one final; cancel kills the receiver process; `unknown-channel` to an older bus | a sending verb; a waiting caller; a per-call deadline (`submit` always takes the channel's 600 s) |
| `unreachable` at once with no usable peer in the project, and after 15 s of lost link | at-most-once: the bus forgets taken calls on restart, so the receiver dedups by (machine, call id) |
| the reply comes back through the same `deliver --channel` door, body `{id, seq, answer, code, body}`; a refusal stated before the call is taken has no `seq` | a marker telling a reply from a request: the only difference is the body shape |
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
   that id to the machine the item came from, and only with no gap in `seq`: a truncated answer is `incomplete` (a refusal with no `seq` is a whole final answer). The door
   answers `done`, or `refused` with its own refusal word in `code`; only a checkout with no readable Store answers
   `not-ready`.
3. **A call never runs late, and a machine that is off is told at once (D9).** The bus gets a per-call lifetime, stamps
   each send with the life left, and refuses a call to a peer that is not connected (phase 2). A command lives 30 s,
   `fleet start|stop` returns within 50 s (a forwarded head verb is killed at 60 s), and the sender cancels when it
   stops waiting.
4. **The target project carries the call.** `--target-project <id>` (default: the current one) names a project shared
   with the machine; the call goes through that project's outbox, so its activated release, `fgosd` environment and
   Store serve it. A command never moves to another project. Only the machine-wide query picks any shared project (D17).
   (`--project` is a flag every head is refused.)
5. **Commands always go detached.** The door records the call, writes a ticket, starts `fgos internal fleet run` and
   replies, so a cancel or a lost link that kills the delivery cannot kill the act half way: a command the machine has
   taken runs to its end. The ticket id is the call id, so the sender has it even with no reply and reads it later with
   `session-host.ticket`, which reads the claim (choice 6) and then the ticket in the checkout the claim names, so
   either clone answers. The
   ticket file format and `create`/`read`/`settle` of `fgos_run_supervisor::head_ticket` are reused (D7) under the role
   `head:fleet-<machine>`, which `ticket_dir` already accepts and no persona can claim. The `head-ticket` runner itself
   is not used: it admits argv by persona row and wakes a head, and a remote caller has neither.
6. **At most once per machine.** Two clones of a project have two Stores, and the bus gives a failed call to the next
   one. So before anything runs, the door creates one claim file per (sender machine, call id) under the machine state
   root, exclusively (`head_ticket::write` with `exclusive`), naming the checkout that took it; then appends
   `command-accepted` there, then acts (D9, D10). A clone with no readable Store answers `not-ready` before claiming, so
   another clone can still take the call. This assumes every clone on a machine resolves one state root: a project
   environment that sets its own `FGOS_STATE_HOME` or `XDG_STATE_HOME` would not share claims. A second delivery reads the claim and answers that ticket; no outcome
   and no live runner is `unknown`. Claims older than a day are removed: no call lives that long.
7. **The switch is the machine's own.** `fleetCoordination.commands.enabled`, default false, schema
   `x-fgos-scope: global-only`, read from a machine-only snapshot as message-bus reads its own. A project file cannot
   turn it on, and a head's `config patch` is forced `--project-only`.
8. **Record retention.** Ledger `project:fleet-coordination`: `durable: git-window`, `keep: 30`, `state: mergeable`,
   fold `fleetCalls` (D10: a snapshot plus recent events). The fold gives the same state in any event order and its rule
   is registered in `wiring/kept_rules.rs`. The record reaches git only where the project has the Store's git pace on;
   it reaches the owner's other machines over `store-sync` as any ledger does.
9. **Who may send is judged on the sending machine; the receiver judges no role.** Permission rows: `fleet ask` and
   `fleet record` are `allow` on persona `head` (with no row a confined head would run them inside its cage, where the
   outbox is not writable); `fleet start|stop` are `deny` on `head` and `allow` on `supervisor` (the secretary inherits
   it). Rows bind heads only, the head role being the one the host sets (`FGOS_HEAD_ROLE`); so `fleet start|stop` also refuses, itself, unless the caller is a `supervisor` or
   `secretary` head, or is the owner: no head role, no agent session id, no agent CLI among its ancestors
   (`agent_in_ancestry`, the check `questions answer` uses) and no agent channel.
10. **A remote start is never a person's override.** It starts a lead or planner only for a real unfinished plan, a lead
    only for an approved one (status `ready` or `running` at the trunk tip; `session start` itself does not check this).
    A planner is judged on what `session start` itself would bind (`task_of_head`), and only a plan is accepted: that is
    a `draft` plan with no discussion of the same name, since a discussion or a backlog row is refused. A shaper has no
    plan rule.
    A remote lead, planner or shaper start never passes a hold. A remote lead start is admitted only when an automatic
    start of that plan would be admitted on this machine now (its own list, holds, admission), asked of the same
    functions; `free_leads` is a published number, not admission. A fact that cannot be read refuses.

Verbs: `fgos fleet ask <machine> <query> [--arg <field>=<value>]... [--target-project <id>]`,
`fgos fleet start|stop <machine> --persona <p> --name <n> [--target-project <id>]`,
`fgos fleet record`; detached runner `fgos internal fleet run`.

`<machine>` is the machine id (`<hostname slug>-<6 characters>`), not an alias; claims, roles and records use it.

Operations (D24), each declared by its owner and listed again in the door's allow list:

| name | kind | owner |
|---|---|---|
| `distribution.running-builds` | query | distribution |
| `session-host.sessions`, `session-host.ticket` | query | session-host |
| `supervision.room`, `supervision.open-plans` | query | supervision |
| `config.effective` | query | config |
| `session-host.start`, `session-host.stop` | command | session-host |

`config.effective` answers the machine's effective value for the keys its declaration lists, and nothing else: no secret,
no path, no free text; an unreadable value is `unknown`. Asking only: no operation changes a configuration (owner, in
chat, 2027-01-02, row `p-tf7t35edtb`).

## Outcome

An agent on one of the owner's machines asks another machine a listed question, and the secretary, the supervisor or the
owner starts and stops a head there, through one closed, recorded door that runs inside the receiving project's activated
release, with commands switched off by default.

## Acceptance criteria

1. [core] A query for `distribution.running-builds` is answered by a receiving project with no agent session: `fgosd`
   and `message-bus` installed version and state, and each project's id, name, `artifactDigest`, `sourceRevision` and
   activation instant; no path; unreadable is `unknown`; an older shared project is skipped for the next one, and none left says `not-supported`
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
6. [core] One command id runs once, also after a redelivery and when a second clone of the project gets it; switch off
   refuses; every accept or refusal of a command and every refused query is one record event (a checkout with no readable Store records nothing):
   `cargo test -p fgos --test fleet_command`, `cargo test -p fgos --test fleet_query`.
7. [core] Only supervisor, secretary and the owner may start or stop: lead, planner, shaper, coach, `head` and any other
   agent session are refused, and every one of them may still ask, a confined head through the window; no flag sets the
   asker's role: `cargo test -p fgos-session-host --test permissions`, `cargo test -p fgos --test fleet_command`; the
   "owner may" case by a unit test with an injected process tree (a verify runs under an agent CLI):
   `cargo test -p fgos-fleet-coordination`.
8. [core] A remote start is refused for a `draft` or `done` plan (lead), for a planner name that does not bind a plan,
   under a hold, and, for a lead, when an automatic start would not be admitted or that cannot be read, by the same
   functions: `cargo test -p fgos --test fleet_command`.
9. [core] A machine that is not connected is reported `unreachable` at once; a command not delivered within its
   lifetime, resent late, or given up on before the machine took it does not run later; a taken command runs to its end
   and is read by its ticket: `cargo test -p fgos-message-bus --test decide`, `cargo test -p fgos --test fleet_command`.
10. [core] An independent reader reviewed the command door and every finding has a disposition:
    `plans/261229-1210-fleet-coordination/reports/security-review.md`.
11. [core][live-proof: supervisor] Between fg-server and fg-server2 on the activated release, the build question is
    answered in under 5 s with no agent session on the far machine, and a head is started and stopped from the other.

12. [core] A query for `config.effective` answers only the declared keys, and a test proves a secret-shaped key, a path and
    an undeclared key are never in the answer: `cargo test -p fgos --test fleet_query`.

## Non-goals

The link, message types, subscribers and fan-out (plan 0955); guaranteed delivery and heavy freight; a lead starting a
head remotely (D20); free text, typing into a session, approving, config, permissions, land, activation, forwarding to a
third machine; gateway or dashboard clients of this door; extending `remote_invocation.rs` (D8); moving a running plan's
claim between machines; a query from a confined dispatched worker (it has no request socket: it asks its lead).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| component fleet-coordination | declare: component fleet-coordination | crate packages/fleet-coordination/rust; stack T3-event, hexagon domain, orchestration ring none, domain scope core; approved by `discussion:ds-j63lxb55ws#D1`; no `at` key, the placement check refuses a component not yet declared |
| allow list and request shape | declare: contract fleet-remote-operations | contract fleet-coordination/remote-operations.v1 |
| call record events | declare: contract fleet-call-events | contract fleet-coordination/event-streams.v1 |
| build operation declaration | declare: contract distribution-fleet-operations | contract distribution/fleet-operations.v1, declared by its owner (D24) |
| configuration operation declaration | declare: contract config-fleet-operations | contract config/fleet-operations.v1, declared by its owner (D24) |
| session operation declarations | declare: contract session-host-fleet-operations | contract session-host/fleet-operations.v1 |
| room and open-plan declarations | declare: contract supervision-fleet-operations | contract supervision/fleet-operations.v1 |
| per-call lifetime on the sender door | message-bus | |
| ticket files for a remote caller | session-host | reuse of the head ticket format; no second mechanism |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Component, declarations and the pure judgement](phase-01-component.md) | - | docs/platform/fleet-coordination/**, packages/fleet-coordination/**, packages/distribution/contracts/fleet-operations.v1.json, packages/session-host/contracts/fleet-operations.v1.json, packages/supervision/contracts/fleet-operations.v1.json, packages/component-authority/model/**, Cargo.toml, Cargo.lock, test/architecture.test.mjs | 1 | done |
| 2 | [A caller bounds a call's lifetime](phase-02-call-lifetime.md) | - | packages/message-bus/rust/service/**, packages/message-bus/contracts/channels.v1.json, docs/platform/message-bus/spec.md | 1 | done |
| 3 | [Ask a machine what it runs](phase-03-first-query.md) | 1, 2 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/store_host.rs, apps/fgos/src/wiring/kept_rules.rs, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/Cargo.toml, apps/fgos/tests/fleet_query.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs | 2 | done |
| 4 | [The other listed questions](phase-04-other-queries.md) | 3 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/fleet_query.rs, packages/config/contracts/fleet-operations.v1.json, packages/component-authority/model/**, packages/fleet-coordination/**, docs/platform/fleet-coordination/** | 3 | parked |
| 5 | [The command door](phase-05-command-door.md) | 4 | apps/fgos/src/wiring/fleet/**, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/supervision.rs, packages/supervision/rust/**, apps/fgos/src/main.rs, apps/fgos/Cargo.toml, apps/fgos/src/routing.rs, apps/fgos/src/cli_projector.rs, apps/fgos/tests/fleet_command.rs, packages/config/rust/src/bundle.rs, packages/fleet-coordination/**, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json, packages/config/contracts/fixtures/**, core/config-standard/fleetCoordination.yaml, core/config-schema/fleetCoordination.schema.yaml | 4 | parked |
| 6 | [Independent security review of the command door](phase-06-security-review.md) | 5 | plans/261229-1210-fleet-coordination/reports/security-review.md | 5 | parked |
| 7 | [Review fixes, docs, skills and integration](phase-07-integration.md) | 6 | docs/**, core/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, changelog.d/261229-1210-fleet-coordination.md, apps/fgos/**, packages/fleet-coordination/**, plans/261229-1210-fleet-coordination/** | 6 | parked |

The first query is usable and could land after phase 3. Phases 3 to 5 share the wiring directory and stay serial.
Estimated size about 3000 lines with tests, the figure the approval question gave.

**Where it stands (2027-01-02).** Phases 1 to 3 are on main (`3196cd3a17`), released on both machines and proven both
ways (`reports/live-proof-running-builds.md`). The allocator plan is done and on main (`53380dbda8`), so phases 4 to 7
are no longer parked. Open items: `p-2mkyikghv7`, `p-oor3otdl4c`, `p-5hzzluxivh`.

## Overlap with other plans

Read from the footprints of the `ready` and `running` plans on main (`fgos supervisor footprint` needs this plan on
the trunk):

- `261226-1826-allocator-ledger-and-board` (running): `apps/fgos/src/wiring/**`, `apps/fgos/src/{main,routing,cli_projector}.rs`,
  `apps/fgos/tests/**`, `apps/fgos/Cargo.toml`, `Cargo.lock`, `head-permissions.v1.json` and its test, the config
  fixtures, `packages/supervision/**`, `component-authority/model/contracts.yaml`, `core/skills/**`. Its phase 9
  ("machines start only their own list") and hold and release change what "may this machine take a lead" means, and
  replace the room ledger and plan view phase 4 reads. **Phases 4 and 5 start after that plan is done** and call what it
  leaves (the lead parks both rows, with `lifts: plans/261226-1826-allocator-ledger-and-board`); phases 1 to 3 run
  beside it and merge main often.
- Shared files only, met at land, no ordering: `261228-2356-shaper-self-serve-and-intent-router` (wiring, routing,
  permissions, skills), `261127-1003-h2-step2-core-write-door` (main, routing, `bundle.rs`, component model,
  permissions), `261229-1144-on-demand-observer` (permissions, skills, config fixtures),
  `261229-1159-each-worktree-builds-in-its-own-cargo-directory` and `261229-1246-waiting-head-hears-a-continued-run`
  (`wiring/supervision.rs`, permissions or skills).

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
| new trust boundary: a confirmed machine starts and stops heads here (switch off by default), with new permission rows (that answer grants no permission) | `q-srpi7kwnws` |

### Split

One plan in serial layers, queries before commands, because both ends ship together and no old path has to stay; the
reverse path is the branch revert before the land and the switch (off) after it.

## Owner questions

- The plan approval (`approve-end-state`): `q-srpi7kwnws`, answered Approve on 2026-12-29: the plan, the trust boundary
  with its permission rows, and the run frame `Run frame: dispatches=28, mutatingDispatches=12, rigorFloor=standard`.
- Raised run frame: `q-p4e3vffvao`, answered Approve on 2026-12-30, for this plan only, scope and grants unchanged:
  `Run frame: dispatches=48, mutatingDispatches=22, rigorFloor=standard`.
- 2027-01-02, in chat: add `config.effective` to the query list (phase 4); and phase 5 makes one admission function out
  of the checks the automatic path runs, used by both, since the allocator left none.
- Turning the switch on, on each machine, stays the owner's own act at the live proof.

## Reality check

Reader: two readers that did not write the plan or its revision,
`plans/reports/reality-check-261229-1650-fleet-coordination-plan.md` (commit `25da6d8368`) and
`plans/reports/reality-check-261229-1710-fleet-coordination-plan-second.md` (commit `601da3c557`). The edit answering
the second, and the facts after the merge of main, were read again only by the reviser, not by an independent reader.
Worst case: a forged or replayed item starts or stops heads on a machine; bounded by the confirmed-machine key, the
closed list, the switch and the record.
Not checked: phase sizes against one lead (5 looks large), the terminal environment of a `session start` from a bus
child, the refusal rules of `authority declare`, the message-bus tests (none was run), the allocator functions not written yet.

| finding | disposition |
|---|---|
| first reading: C1 to C5, H1 to H5, S1 to S5, M1 to M5 and the low items | accepted: worked into the choices, criteria and phases; the second reader found them addressed, with the rest listed below |
| no step records a refused query | accepted: phase 3 registers the ledger and records them |
| the ticket read does not follow the claim to another clone | accepted: choice 5, phase 5 step 5 and its test |
| phase 5 cannot route `fleet-command` | accepted: `message_bus.rs` added to phase 5 |
| the planner start rule cannot be built as written | accepted: judged on `task_of_head`, plan only (choice 10, criterion 8) |
| criterion 9 promises that a given-up command never runs | accepted: narrowed to before the machine took it |
| Reality check section shape | accepted: this section |
| no successful start and stop test; owner case untestable under an agent CLI | accepted: phase 5 tests; unit test in criterion 7 |
| claim before a Store check; claim root from a lent environment | accepted: Store first; one state root stated as an assumption |
| `<machine>` undefined; replies never cleaned | accepted: machine id; phase 3 removes replies older than a day |
| stale approval reference and bus commit; park step unnamed | accepted: corrected; the lead parks phases 4 and 5 |
| after the merge: the fold rule needs `wiring/kept_rules.rs`, outside the footprint | accepted: added to phase 3 and the footprint |
| after the merge: `apps/fgos` builds only declared test targets | accepted: phases 3 and 5 declare theirs in `apps/fgos/Cargo.toml` |

## Risks and rollback

| risk | handling |
|---|---|
| a local unconfined agent writes a command into the outbox and skips the sender's permission rows | the design trusts the machine; confined agents cannot write `.fgos/runtime`; in the security review |
| a local process runs `internal message-bus deliver --channel fleet-command` with a forged `from` | the door refuses under a head or session identity; an unconfined process could already run `session start` itself, but the record then names a false machine: in the security review |
| the bus-spawned process lacks the terminal environment a head start needs | phase 5 proves it with the project environment `fgosd` lends; a refusal is recorded, nothing half started |
| a project on an older release receives the reply and drops it | the sender offers a call only from a project whose activation is the running release |
| the record ledger is wrong when two clones write alternately | phase 5 tests with two converted clones |
| an unconfined local agent forges the head role environment, or detaches from its ancestors, to send as another role | the sender check guards against mistakes, not a hostile local process, which the design trusts; in the security review |

Rollback: revert the plan branch before the land. After a land and release, the switch off closes the command path on
that machine; a revert removes the verbs and the channels answer `not-ready` again.
