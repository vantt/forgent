---
contract: plan-v1
title: "Store: the database of the running system, local-speed reads and writes, seconds between machines, git in batches behind the ledgers that ask for it"
status: draft
blockedBy: []
base: 04cf667b9a395d4631c5af28a770b912d95ca4c9
footprint:
  - plans/261226-1756-store-fast-front/**
  - packages/event-store/**
  - packages/store/**
  - packages/agent-context-engine/**
  - packages/agent-protocol/**
  - packages/choice/**
  - packages/component-authority/**
  - packages/config/**
  - packages/distribution/**
  - packages/documentation/**
  - packages/execution/**
  - packages/git/**
  - packages/holder-lock/**
  - packages/host-runtime/**
  - packages/human-gate/**
  - packages/identity/**
  - packages/mailbox/**
  - packages/message-bus/**
  - packages/observe/**
  - packages/questions/**
  - packages/run-supervisor/**
  - packages/scheduler/**
  - packages/semantic-search/**
  - packages/session-host/**
  - packages/supervision/**
  - packages/workflow/**
  - packages/work-item/**
  - packages/work-state/**
  - apps/fgos/**
  - domains/coding/**
  - core/config-schema/checkpoint.schema.yaml
  - core/config-schema/eventStore.schema.yaml
  - core/config-schema/mailbox.schema.yaml
  - core/config-schema/store.schema.yaml
  - core/config-standard/eventStore.yaml
  - core/config-standard/mailbox.yaml
  - core/config-standard/scheduler.yaml
  - core/config-standard/store.yaml
  - core/instructions/**
  - core/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - .fgos/config.yaml
  - .fgos/instructions/effective/rules.json
  - AGENTS.md
  - Cargo.toml
  - Cargo.lock
  - package.json
  - .github/workflows/event-store-macos.yml
  - .github/workflows/store-macos.yml
  - .github/workflows/release-assets-check.yml
  - scripts/**
  - test/**
  - docs/platform/**
  - docs/how-to/**
  - docs/knowledge/**
  - docs/decisions/index.md
  - docs/reading-map.md
  - changelog.d/261226-1756-store-fast-front.md
source:
  - plans/discussions/ds-oeexio66vo-shared-state-fast-front/DISCUSSION.md
  - p-visehu5hoy
  - p-kwhf2xc2mi
  - p-wm4hdcucmu
  - p-dii7rycmes
  - p-rh3lqhotp2
  - p-rzfmd4ggov
  - p-v7kgptar2o
  - p-cp5ucx45gk
  - p-r3th6yhciw
  - p-7a5iu2ferg
keepOpen:
  - p-7a5iu2ferg
created: 2026-12-26
---

# Store: the database of the running system

Mode: high-risk. Flags: lock order, a stored format, data migration, refs, a contract every component reads, a locked law.
No smaller lane is honest: a mistake here loses acknowledged data. `impact-analysis`: not queried while planning; the
callers below come from `git grep` on the crate name and its symbols, and phase 10 asks
`fgos dispatch decide --for impact-analysis --json` before it moves them.

Words used here. A **ledger** is one stream of events (for example `project:work-item`). A **clone id** is the random id the
store mints per clone (`store.json`, the envelope's `origin`). **Kept state** is the folded result the store keeps beside
the events. A **floor** is the point below which one clone has replaced a ledger's events by state. "The discussion" is
`plans/discussions/ds-oeexio66vo-shared-state-fast-front/DISCUSSION.md`; "§6.3" is part 3 of its section 6.

## Outcome

A command reads and writes shared state at the speed of the local disk. What one machine writes, every other linked
machine reads within seconds, over the direct link and not through git. Git receives batches, only for the ledgers that
declare it. Nothing that was answered "done" is lost by a dead process, a lost message or a restart. Everything goes
through one component, renamed from Event Store to Store, that knows no other component's meaning.

## Acceptance criteria

Numbered as in the discussion; the wording is a translation, not a narrowing. Tests run through
`fgos coding test run --base <branch point>` unless a line names its own command.

1. [core] Opening a ledger and taking its kept state, on real data and an idle machine: p95 under 100 ms. Doubling the
   history raises it by at most 10%. Proof: `cargo run --release -p fgos-store --example read-cost`, output in `reports/`.
2. [core] Kept state equals a fold from zero (from the floor, for a pruned ledger), also when the kept copy is damaged,
   missing or half written. Proof: `packages/store/rust/store/tests/kept_state.rs`.
3. [core] Lost, repeated and reordered messages, a machine off, a link cut and restored: every machine ends with the same
   events in the same order. At least three machines, including A linked to B, B to C, A not to C. While something is
   missing the store says from which number. Proof: `packages/store/rust/store/tests/three_machines.rs`.
4. [core] Killing the process right after "done" keeps the data. Proof: `packages/store/rust/sqlite/tests/kill.rs`.
5. [core] With a healthy link each machine pushes events at most 48 times a day, each push at most one commit per ledger
   that has something new. A ledger declared without git is not in git. Proof: a 24 h run on a driven clock in
   `packages/store/rust/store/tests/git_pace.rs`.
6. [core] When origin or another machine is slow, no lock of the store is held waiting for it. Proof: a stalled remote and
   a stalled peer in `packages/store/rust/store/tests/slow_far_side.rs`, reading the lock's hold records.
7. [core] A machine away longer than the retention, and a new machine, catch up to the right state. With the SQLite file
   deleted and no other machine, every git-durable ledger is rebuilt up to the last push. Proof:
   `packages/store/rust/store/tests/catch_up.rs`.
8. [core][live-proof: supervisor] Linked machines all on: written on one, readable on every other within 5 s, p95.
   Proof: `linkDelay` of `fgos events status --json` on each machine, over at least 100 events.
9. [core] The store names no component and no component's rule; outside the store nobody assembles a ledger read or write
   or takes a store lock. Proof: an automatic check in `test/architecture.test.mjs`.
10. [core] Data written before the split reads identically after it, on a copy of real data. Proof:
    `cargo run --release -p fgos-store --example split-parity -- <copy>`, output in `reports/`.
11. [core] R1-R10, N1-N5, F1-F3 and G1-G6 of the discussion's §3 each have a test that no longer fails. R10 needs none,
    because the identity ledger is not split. Proof: the table finding -> test name in `reports/red-team-coverage.md`,
    checked against the test list by phase 19.
12. [core] Two machines with projects A and B, a third with A only: events of B neither reach the third nor mix into A's
    store; while A catches up a large amount, B's new events still meet criterion 3. Two clones of A on one machine never
    mix numbers. Proof: `apps/fgos/tests/store_link.rs`.
13. [core] The core opens in a directory that is no git clone and has no project; two such stores write, sync over a test
    adapter and reach the same state. Proof: `packages/store/rust/core/tests/no_project.rs`.
14. [core] The durable place is replaceable per ledger: one shared test suite passes on the git adapter and on a test
    adapter without git; in one store a git ledger, a ledger with no durable place and a this-machine-only ledger run
    together, and the last sends no packet. Changing a declaration changes neither the core nor a consumer. An
    architecture test stops the core from depending on `rusqlite`, `holder-lock`, `message-bus`, `fgos-git`, `config` or
    `identity`. Proof: `packages/store/rust/store/tests/ledger_mix.rs` and `test/architecture.test.mjs`.
15. [core] Reading open entries by a declared field grows by at most 10% when the closed entries double. No SQL outside
    the SQLite adapter, checked automatically. Proof: the `read-cost` example and `test/architecture.test.mjs`.
16. [core] Eight processes write 150 times each: every event is there and no write waits over 1 s on an idle machine.
    Real data copied to SQLite and exported again gives the old events byte for byte. Proof:
    `packages/store/rust/sqlite/tests/eight_writers.rs` and the `split-parity` example.
17. [core] When a writer's store is gone for good, every read still answers and names what is missing; the deferred events
    apply after the declaration that the writer is lost, and not before. Proof:
    `packages/store/rust/store/tests/lost_writer.rs`.
18. [core] While eight processes write without pause, one conditional read-then-write succeeds or says exactly that its
    condition changed; it never fails because "the store kept moving". Proof:
    `packages/store/rust/store/tests/conditional_write.rs`.
19. [core] Each row in the discussion's §6.11 has evidence to close it, or a note of what remains. Proof:
    `reports/rows-evidence.md`.
20. [core] The old name is gone from code, configuration, refusal codes, skills and documents in use, except the places
    §6.12 names; a project on the old release upgrades with no hand edit. Proof: `test/store/old-name.test.mjs` and
    `packages/config/rust/tests/store_section.rs`.

## Non-goals

- A ledger or component that decides which machine holds work (D2; `p-qbrx6up64v`). Phase 4 only takes claims off the
  store's lock.
- Making Store a product of its own, or a machine-level or cluster-level store (§6.10).
- Moving the identity directory out of the store (`p-ofj47ikhk4`); merging two people's edits of one item
  (`p-yq5c3ffg3c`); reading each source once in `query ready` (`p-razedv4um5`); the rest of `p-7a5iu2ferg` item 4;
  the inventory of ledgers in `p-7ixrgeamjh`.
- A second durable adapter, or moving any existing record to "this machine only".

## Approach

**Chosen.** Build the ports first, put SQLite and git behind them, move every caller in one cutover, and only then add
sync, pace and retention on top. Decisions honoured: D1, D2, D3, D4 and the approved design (§6).

Layout, following `packages/mailbox/rust/{core,store}` and `packages/message-bus/rust/{link,service,program}`:

| Crate | Path | Holds | May depend on |
|---|---|---|---|
| `fgos-store-core` | `packages/store/rust/core` | envelope, order, ledger declaration, ports, sync and floor rules as pure functions | no adapter, no fgOS infra crate |
| `fgos-store-sqlite` | `packages/store/rust/sqlite` | the local-storage port | core, `rusqlite` |
| `fgos-store-git` | `packages/store/rust/git` | the durable port on `refs/fgos/events/*`, and the one door that reads legacy history | core, `fgos-git` |
| `fgos-store` | `packages/store/rust/store` | opening, lock, clock, link adapter, status, conversion | all of the above, `holder-lock`, `message-bus` service crate, `config`, `identity` |
| `fgos-store-model` | `packages/store/rust/model` | the Stateright model; never shipped | core |

**Reused, not rebuilt.** The envelope, canonical hash, topological order, deferral and git object format stay
(`packages/event-store/rust/src/{envelope,order,walk,seal,publish}.rs`). The bus's pure decision style
(`packages/message-bus/rust/service/src/decide.rs`) is the pattern for the sync rules, so the model can drive the real
functions. `rusqlite` 0.41.1 bundled is already linked by `packages/execution/engine` and the vendored pkm.

**Prior art.** SQLite was turned down as "a second operational database" on 2026-10-17 (spec section 2); the owner's new
mission D3 replaced that. The rebuilt-view cache `state.json` went with the Node store (harden 5m); kept state returns it
inside the store, in the same transaction as the event, which is what the old one lacked.

**Rejected.** redb (multi-process opening is experimental and weeks old); LMDB (second choice, fixed map size); a ready-made
sync library (none both fits and is stable), all in the discussion's `{#prior-tech}`. Keeping the JSONL log as truth with
SQLite as a view: two writes that can disagree. Dual-writing during a transition: L10 forbids a second path, and the
conversion has a real way back.

**Facts found while planning that shape the phases.**

| Fact | Where | Consequence |
|---|---|---|
| An old binary refuses a `store.json` whose `v` is not 1 | `StoreIdentity::open`, `identity.rs` | The conversion writes `v: 2` first, so a process of an older release cannot append to a file that is no longer read |
| A link frame holds 65,536 bytes and a peer may hand in 20 items a second, burst 100 | `channels.v1.json`, `decide.rs` | Events travel in batches; 47 MB of history is about 1,000 items, at least 45 s; one event above the cap is split |
| The daemon pulses each project every 60 s | `docs/platform/fgosd/spec.md` | Machines compare numbers every 60 s by default, not 30 s; new writes are sent at once, so criterion 8 does not depend on it |
| The bus spec says it never carries "an answer or approval given for the owner" | `docs/platform/message-bus/spec.md` section 3 | This design does carry such events; it is a Beyond-the-rule item |
| The `project` ledger has more owners than X5 counted: supervision, choice, authority, documentation and topics, old work and decision events | `packages/*/contracts/*event-streams*.json` | Phase 11 splits supervision and release checks; phase 13 the rest |
| Git's publication port accepts only a lock named `event-seal` | `packages/git/rust/src/publication.rs:96` | Phase 4 changes the port, the lock registry and both outside users together |

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| SQLite meets the numbers on real data and in the sandbox | high | phase 1, before any data moves; a miss of criterion 1, 15 or 16 stops the plan and asks the owner |
| Closing a clone id, floors, gaps G1-G6 (never re-read by a reviewer) | high | phase 5, the model over every order for three machines, before phase 14 |
| Conversion of a live clone while old processes run | high | phase 9: fence, count and hash comparison, kill at every step, export back |
| Lock order after claims leave `event-seal` | high | phase 4: rank tests of `holder-lock`, two-process tests |
| A foreign event sorts before folded ones and forces a refold of an ordered ledger | medium | phase 1 measures a full refold; the fold runs when events arrive, never in a read |
| A read-only mount cannot open a WAL database | medium | phase 1 tries it, phase 6 keeps the proof that `tests/read_only_state_root.rs` holds today |
| Rename collides with other branches | medium | it lands alone, first, at its own land point |

Estimate: about 9,000 lines of source added and 7,000 removed, 6,000 lines of tests; the lead may widen this.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Component renamed to `store` | event-store | survivor: the same component under the id `store`; retired: packages/event-store, docs/platform/event-store |
| Ports, ledger declaration, sync and floor rules | event-store | crate core; replaces `scope` branch and local, and `promote.rs` |
| SQLite adapter | event-store | crate sqlite; survivor: the SQLite file; retired: open JSONL segments, `checkpoint.rs`, both checkpoint files |
| Git adapter and the legacy-history door | event-store | crate git; survivor: seal and publish code moved; retired: `reads_legacy` in every read |
| Opening, conditional write, status, lost-writer declaration, conversion | event-store | crate store; survivor: this door; retired: `StoreLog` in apps/fgos/src/wiring/identity_log.rs, `event_reader.rs`, the assembly in `queue.rs` and `clone.rs` |
| Ledger declaration file | declare: contract store-ledgers | provider store; file packages/store/contracts/ledgers.v1.json; survivor: this file; retired: packages/event-store/contracts/consumers.v1.json |
| Locks `claim-ref`, `presence-ref`, `mail-body-ref` | holder-lock | rows of the existing lock registry; the publication port of `git` takes the lock its ref class names |
| Channel `events`, clone id on the frame, turns by project | message-bus | a row and two fields of the existing channel contract |
| Ledger `project:supervision` | supervision | its events leave `project` |
| Ledger `project:release-check` | supervision | the green-check record leaves the queue code (X6) |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Measure on real data](phase-01-measure.md) | - | plans/261226-1756-store-fast-front/reports/measure/** | draft |
| 2 | [Rename to Store](phase-02-rename.md) | - | packages/event-store/**, packages/store/**, packages/agent-context-engine/**, packages/agent-protocol/**, packages/choice/**, packages/component-authority/**, packages/config/**, packages/distribution/**, packages/documentation/**, packages/execution/**, packages/git/**, packages/holder-lock/**, packages/host-runtime/**, packages/human-gate/**, packages/identity/**, packages/mailbox/**, packages/message-bus/**, packages/observe/**, packages/questions/**, packages/run-supervisor/**, packages/scheduler/**, packages/semantic-search/**, packages/session-host/**, packages/supervision/**, packages/workflow/**, packages/work-item/**, packages/work-state/**, apps/fgos/**, domains/coding/**, core/config-schema/**, core/config-standard/**, core/instructions/**, core/skills/**, .fgos/config.yaml, .fgos/instructions/effective/rules.json, AGENTS.md, Cargo.toml, Cargo.lock, package.json, .github/workflows/**, scripts/**, test/**, docs/**, changelog.d/261226-1756-store-fast-front.md | draft |
| 3 | [Core, ports and ledger declarations](phase-03-core-and-ports.md) | 2 | packages/store/**, packages/component-authority/model/**, packages/config/**, core/config-standard/store.yaml, core/config-schema/store.schema.yaml, Cargo.toml, Cargo.lock, test/architecture.test.mjs | draft |
| 4 | [Claims, presence and mail bodies leave the store's lock](phase-04-ref-locks.md) | 2 | packages/git/**, packages/holder-lock/**, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/mailbox_body.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/tests/backlog_door.rs, packages/execution/node-addon/** | draft |
| 5 | [Model of sync, clone-id closing and floors](phase-05-model.md) | 3 | packages/store/rust/model/**, packages/store/rust/core/src/sync/**, packages/store/rust/core/src/floor.rs | draft |
| 6 | [SQLite adapter](phase-06-sqlite.md) | 1, 3 | packages/store/rust/sqlite/** | draft |
| 7 | [Git adapter and the legacy door](phase-07-git-adapter.md) | 3 | packages/store/rust/git/** | draft |
| 8 | [The link carries events](phase-08-link-channel.md) | 2 | packages/message-bus/**, apps/fgos/tests/message_bus.rs, apps/fgos/tests/message_bus_world/** | draft |
| 9 | [One door: opening, conditional write, conversion](phase-09-one-door.md) | 6, 7 | packages/store/rust/store/** | draft |
| 10 | [Every caller moves, the old paths go](phase-10-callers.md) | 4, 9 | apps/fgos/**, packages/supervision/**, packages/choice/**, packages/work-state/**, packages/questions/**, packages/human-gate/**, packages/execution/node-addon/**, domains/coding/**, packages/store/**, packages/component-authority/model/**, scripts/**, test/** | draft |
| 11 | [Supervision and release checks: own ledgers, kept state](phase-11-supervision-ledger.md) | 10 | packages/supervision/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/session_write_publish.rs | draft |
| 12 | [Work, questions and gates on kept state](phase-12-work-questions-gates.md) | 10 | packages/work-item/**, packages/questions/**, packages/human-gate/**, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/tests/backlog_door.rs | draft |
| 13 | [Mail, choices, authority scores and documents on kept state](phase-13-remaining-consumers.md) | 10 | packages/mailbox/**, packages/choice/**, packages/documentation/**, packages/component-authority/contracts/**, domains/coding/**, apps/fgos/src/wiring/knowledge.rs, apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs | draft |
| 14 | [Sync over the link and catching up](phase-14-sync.md) | 5, 8, 10 | packages/store/**, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/message_bus/**, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/tests/store_link.rs, core/config-standard/scheduler.yaml | draft |
| 15 | [Git pace](phase-15-git-pace.md) | 14 | packages/store/rust/git/**, packages/store/rust/core/src/pace.rs, packages/store/rust/store/src/pace.rs, packages/store/rust/store/tests/git_pace.rs, apps/fgos/src/invocation_doors.rs | draft |
| 16 | [Floors and retention](phase-16-retention.md) | 11, 13, 14 | packages/store/rust/sqlite/**, packages/store/rust/core/src/floor.rs, packages/store/rust/store/src/retention.rs, packages/store/rust/store/tests/catch_up.rs, packages/supervision/**, packages/mailbox/** | draft |
| 17 | [Status, lost writers, bounded export](phase-17-status-and-lost-writers.md) | 14 | packages/store/rust/core/src/lost.rs, packages/store/rust/store/src/status.rs, packages/store/rust/store/tests/lost_writer.rs, apps/fgos/src/wiring/events.rs, apps/fgos/src/wiring/doctor/**, packages/host-runtime/**, packages/distribution/** | draft |
| 18 | [Law, specs and decisions](phase-18-docs.md) | 15, 16, 17 | docs/**, core/skills/**, changelog.d/261226-1756-store-fast-front.md | draft |
| 19 | [Integration and evidence](phase-19-integration.md) | 12, 18 | plans/261226-1756-store-fast-front/reports/**, packages/store/rust/store/tests/**, packages/store/rust/store/examples/**, apps/fgos/tests/store_link.rs, test/store/** | draft |

`fgos resource-check --plan plans/261226-1756-store-fast-front` prints the waves. `Cargo.toml`, `Cargo.lock`, the lock
registry and the channel contract each have one writer per wave; generated files are regenerated, never edited.

**Land points.** After phase 2 alone (the rename, so other branches meet it once). After phase 10 (one door over SQLite,
still syncing through git as today). After phase 19. Trunk works at each: no land point leaves a ledger that some caller
cannot read.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change, before each of the three land points | fgos coding verify --base main --worktree <plan worktree> | lead |
| land the plan branch, at each of the three land points | fgos land store-fast-front/plan | lead |
| read the live proof of criterion 8 on each machine | fgos events status --json | supervisor |
| after the live conditions below hold, switch the pace or one ledger | fgos config patch <file> --reason <text> | supervisor |

### Cleanup
Standing rule. One addition: the store itself deletes a clone's old JSONL files 30 days after that clone's conversion, and
only while the kept copy still matches them by count and hash.

### Beyond the rule
| item | question |
|---|---|
| Changes a locked law: L3 clause 1 and its name. Truth is the events in the store, in SQLite on the machine and in each ledger's durable place; kept state stays rebuildable. Also replaces `D-ADR0055`, "no daemon, no signal" in the store's spec, and two lines of D1 in `ds-tavwapf4xk` ("a machine that was off gets it from git", "no machine keeps anything for another") | pending |
| Widens what the direct link carries: every event of a shared ledger, so also owner answers and approvals, which the message-bus spec says it never carries. They come only from machines the owner confirmed, and git carries the same events today | pending |
| Irreversible: old JSONL files are deleted 30 days after conversion, and once a ledger without git is pruned its old events are gone from that machine | pending |
| Edits projects' configuration by itself: `eventStore` becomes `store` in the project file and the global file at upgrade | pending |
| Pre-approved stop: if phase 1 misses criterion 1, 15 or 16 the plan stops and asks; it never switches library by itself | pending |
| Pre-approved switch after `done`, by the supervisor and with no new question: git every 30 minutes once `p-67622caw26` is closed; one ledger at a time off git once every machine active in the last 30 days runs the new release and the link was up for 48 hours. Until then both stay as today | pending |
| Machines compare numbers every 60 s instead of the proposed 30 s, because the daemon pulses once a minute | pending |

### Split
Ports, then adapters in parallel, then one cutover of all callers, because a caller left on the old path would write to a
file nobody reads; the pace and ledger switches stay behind configuration because being wrong there loses the copy git holds.

## Follow-up after `done`

The lead asks the secretary for one row for each, with these facts:

| Follow-up | Owner | Not before |
|---|---|---|
| Criterion 8 measured on the owner's machines | supervisor | 24 h after the release is activated on both |
| Git pace to 30 minutes | supervisor | `p-67622caw26` closed |
| Supervision, mail, keeper log and release checks leave git, one at a time | supervisor | the pace switch, plus 48 h of a steady link |
| `p-7a5iu2ferg` items 2 to 4: 24 h of lock holds measured, item 4 done | its own row, kept open | 24 h after activation |

## Owner questions

Approval of this plan and of every item under Beyond the rule: not asked yet.

## Reality check

Reader: not read yet.
Worst case: not stated yet.
Not checked: not stated yet.

## Risks and rollback

| If | Then |
|---|---|
| Phase 1 misses a number | nothing has moved; stop and ask |
| The rename breaks a project's configuration | the upgrade keeps a backup of the file and the old key is read once to move it; restore the backup and the previous release |
| The conversion finds a count or hash that differs | it stops before `store.json` changes; the clone stays on the old files |
| The new store is wrong after conversion | `fgos events export --format open-log` writes the new events in the old layout, `store.json` returns to `v: 1`, and the previous release is activated; possible for 30 days |
| Sync over the link misbehaves | `messageBus.enabled: false`; git-durable ledgers go through git every 5 minutes, ledgers without git wait |
| A ledger must return to git | set its durable place back: not yet pruned, it continues from where it stopped; pruned, it opens a new ledger whose first event is the state at that moment |

Single revert path before the second land point: do not land the plan branch. After it: export back, then the previous release.
