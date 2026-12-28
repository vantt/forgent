---
contract: plan-v1
title: "Store: the database of the running system, local-speed reads and writes, seconds between machines, git in batches behind the ledgers that ask for it"
status: draft
blockedBy: []
footprint:
  - plans/261226-1756-store-fast-front/**
  - packages/event-store/**
  - apps/fgctl/**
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
  - p-r2x5lpgkpv
  - p-nga3o36bfv
  - p-hjuv72ytaa
  - p-htafr6t4nz
  - p-hmx2bqbepf
  - p-mg74o2g2lf
  - p-lkankv25yz
  - p-7a5iu2ferg
keepOpen:
  - p-7a5iu2ferg
  - p-mg74o2g2lf
  - p-lkankv25yz
  - p-hmx2bqbepf
  - p-kwhf2xc2mi
  - p-r2x5lpgkpv
  - p-hjuv72ytaa
  - p-r3th6yhciw
  - p-rzfmd4ggov
created: 2026-12-26
---

# Store: the database of the running system

Mode: high-risk. Flags: lock order, a stored format, data migration, refs, a contract every component reads, a locked law.
No smaller lane is honest: a mistake here loses acknowledged data. `impact-analysis: full` (GitNexus present on
2026-12-26, freshness of its index not checked). The callers below come from `git grep` on the crate name and its symbols;
phases 10 and 11 query the tool and cross-check it with grep before they move anything.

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
   history raises it by at most 10%. Proof: `cargo run --release -p fgos-store-open --example read-cost`, output in `reports/`.
2. [core] Kept state equals a fold from zero (from the floor, for a pruned ledger), also when the kept copy is damaged,
   missing or half written. Proof: `packages/store/rust/open/tests/kept_state.rs`.
3. [core] Lost, repeated and reordered messages, a machine off, a link cut and restored: every machine ends with the same
   events in the same order. At least three machines, including A linked to B, B to C, A not to C. While something is
   missing the store says from which number. Proof: `apps/fgos/tests/store_link.rs`.
4. [core] Killing the process right after "done" keeps the data. Proof: `packages/store/rust/sqlite/tests/kill.rs`.
5. [core] With a healthy link each machine pushes events at most 48 times a day, each push at most one commit per ledger
   that has something new. A ledger declared without git is not in git. Proof: a 24 h run on a driven clock in
   `packages/store/rust/open/tests/git_pace.rs`.
6. [core] When origin or another machine is slow, no lock of the store is held waiting for it. Proof: a stalled remote and
   a stalled peer in `packages/store/rust/open/tests/slow_far_side.rs`, reading the lock's hold records.
7. [core] A machine away longer than the retention, and a new machine, catch up to the right state. With the SQLite file
   deleted and no other machine, every git-durable ledger is rebuilt up to the last push. Proof:
   `packages/store/rust/open/tests/catch_up.rs`.
8. [core][live-proof: supervisor] Linked machines all on: written on one, readable on every other within 5 s, p95.
   Proof: `linkDelay` of `fgos events status --json` on each machine, over at least 100 events.
9. [core] The store names no component and no component's rule; outside the store nobody assembles a ledger read or write
   or takes a store lock. Proof: an automatic check in `test/architecture.test.mjs`.
10. [core] Data written before the split reads identically after it, on a copy of real data. Proof:
    `cargo run --release -p fgos-store-open --example split-parity -- <copy>`, output in `reports/`.
11. [core] R1-R10, N1-N5, F1-F3 and G1-G6 of the discussion's §3 each have a test that no longer fails. R10 needs none,
    because the identity ledger is not split. Proof: the table finding -> test name in `reports/red-team-coverage.md`,
    checked against the test list by phase 23.
    Closes without N5, which is not built: the owner accepted this on 2026-12-27; row `p-afz72h3hic` carries it.
12. [core] Two machines with projects A and B, a third with A only: events of B neither reach the third nor mix into A's
    store; while A catches up a large amount, B's new events still meet criterion 3. Two clones of A on one machine never
    mix numbers. Proof: `apps/fgos/tests/store_link.rs`.
13. [core] The core opens in a directory that is no git clone and has no project; two such stores write, sync over a test
    adapter and reach the same state. Proof: `packages/store/rust/core/tests/no_project.rs`.
14. [core] The durable place is replaceable per ledger: one shared test suite passes on the git adapter and on a test
    adapter without git; in one store a git ledger, a ledger with no durable place and a this-machine-only ledger run
    together, and the last sends no packet. Changing a declaration changes neither the core nor a consumer. An
    architecture test stops the core from depending on `rusqlite`, `holder-lock`, `message-bus`, `fgos-git`, `config` or
    `identity`. Proof: `packages/store/rust/open/tests/ledger_mix.rs` and `test/architecture.test.mjs`.
15. [core] Reading open entries by a declared field grows by at most 10% when the closed entries double. No SQL outside
    the SQLite adapter, checked automatically. Proof: the `read-cost` example and `test/architecture.test.mjs`.
16. [core] Eight processes write 150 times each: every event is there and no write waits over 1 s on an idle machine.
    Real data copied to SQLite and exported again gives the old events byte for byte. Proof:
    `packages/store/rust/sqlite/tests/eight_writers.rs` and the `split-parity` example.
17. [core] When a writer's store is gone for good, every read still answers and names what is missing; the deferred events
    apply after the declaration that the writer is lost, and not before. Proof:
    `packages/store/rust/open/tests/lost_writer.rs`.
18. [core] While eight processes write without pause, one conditional read-then-write succeeds or says exactly that its
    condition changed; it never fails because "the store kept moving". Proof:
    `packages/store/rust/open/tests/conditional_write.rs`.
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

Each crate is a subcomponent with one hexagon value; [reports/boundary-map.md](reports/boundary-map.md) says what each holds,
lists 19 places where logic sits on the wrong side today, and names the phase that moves each.

| Crate | Path | Holds | May depend on |
|---|---|---|---|
| `fgos-store-core` | `packages/store/rust/core` | envelope, order, ledger declaration, ports, sync and floor rules as pure functions | no adapter, no fgOS infra crate |
| `fgos-store-sqlite` | `packages/store/rust/sqlite` | the local-storage port | core, `rusqlite` |
| `fgos-store-git` | `packages/store/rust/git` | the durable port on `refs/fgos/events/*`, and the one door that reads legacy history | core, `fgos-git` |
| `fgos-store-open` | `packages/store/rust/open` | opening, lock, clock, link adapter, status, conversion | all of the above, `holder-lock`, `message-bus` service crate, `config`, `identity` |
| `fgos-store` | `packages/store/rust/store` | the renamed old crate, `infra`, until phase 12 deletes it | as today |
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
| An old binary refuses a `store.json` whose `v` is not 1, and every linked worktree shares that file | `identity.rs`, `layout.rs` | `v: 2` is the last step of the conversion and its commit point; only the activated release converts, never a development build |
| The recovery log binds an operation to the lock's name, and admission checks finished chains too | `publication.rs`, `admit_pending` | Phase 4 accepts and compacts old chains and has a way back |
| Old releases read only `eventStore`; this repository sets its sync to 60 s | `packages/config/rust/src/event_store.rs`, `.fgos/config.yaml` | Both keys stay until no release in use reads the old one |
| The outbox drops the oldest cast item above 500, a peer queue holds 200 | `channels.v1.json`, `decide.rs` | Caps per channel and a send window (phase 8) |
| A link frame holds 65,536 bytes and a peer may hand in 20 items a second, burst 100 | `channels.v1.json`, `decide.rs` | Events travel in batches; 47 MB of history is about 1,000 items, at least 45 s; one event above the cap is split |
| The daemon pulses each project every 60 s | `docs/platform/fgosd/spec.md` | Machines compare numbers every 60 s by default, not 30 s; new writes are sent at once, so criterion 8 does not depend on it |
| The bus spec says it never carries "an answer or approval given for the owner" | `docs/platform/message-bus/spec.md` section 3 | This design does carry such events; it is a Beyond-the-rule item |
| The `project` ledger has more owners than X5 counted: supervision, choice, authority, documentation and topics, old work and decision events | `packages/*/contracts/*event-streams*.json` | Kept state is keyed by ledger and fold; phase 13 splits supervision and release checks, phase 15 the rest |
| Git's publication port accepts only a lock named `event-seal` | `packages/git/rust/src/publication.rs:96` | Phase 4 changes the port, the lock registry and both outside users together |

**Neighbour: `261226-1826-allocator-ledger-and-board` (draft).** It adds one allocator per project whose ledger is events of the
store. Neither plan blocks the other; the one that lands later merges, and these rules keep both right in either order:

| Meeting point | Rule |
|---|---|
| Its events (`supervision.ledger-*`) go into the shared `project` ledger | One ledger of their own, `project:allocation`: `peers`, no durable place, 7 days, `mergeable` (owner, 2026-12-26: it only coordinates, so it lives on the machines and not on git). It still syncs between machines, or the allocator could not hand work to another one. Only history is pruned. Kept state holds no answer that depends on the present seat epoch, present claims or the time of day: those are filters when reading. The floor keeps the highest seat epoch, open entries and waits, holds not yet released, an ended entry an open wait names, and the ids of ended entries, waits and holds, so a late event reopens nothing; "latest" uses the step counter of phase 13. Accepted cost: while a link is down the other machine does not see a new assignment or hold. Before land point 5 git is the only way between machines, so until its switch it travels there |
| It adds a ref family on origin, `refs/fgos/allocator/seat`, and moves claim reading and writing to `origin_ref.rs` | Phase 4 gives the seat its own row in the table of ref families, with its own lock at rank 59, and edits the code where it is by then |
| It reads other projects' ledgers and writes holds into them | It asks the other project's own activated `fgos`, never opens that store itself: two projects may be on different releases, and one converted while the other is not |
| It reads and appends through `clone` and `append_after_read` | One more caller for phase 11: an open ledger and the conditional write |
| Its core test refuses the name `fgos_event_store` | After the rename the test must refuse `fgos_store` and `fgos_store_*`, or it guards nothing |
| Both change `supervision.rs` and the keeper | Best order: land points 1 and 2 here, then its branch merges them once; before phase 10 this lead merges whatever of it is on main |

It gains from this plan: the seat's decisions reach the other machine in seconds from land point 5, instead of with the git sync.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| SQLite meets the numbers on real data and in the sandbox | high | phase 1, before any data moves; a miss of criterion 1, 15 or 16 stops the plan and asks the owner |
| Closing a clone id, floors, gaps G1-G6 (never re-read by a reviewer) | high | phase 5, the model over every order for three machines, before phase 16 |
| Conversion of a live clone while old processes run | high | phases 24, 10 and 12: only the activated release converts, counts and hashes compared, killed at every step, the previous release's real binary run before and after the way back |
| Lock order after claims leave `event-seal` | high | phase 4: rank 59 for the new locks, two-process tests, old recovery chains finished and unfinished |
| A foreign event sorts before folded ones and forces a refold of an ordered ledger | medium | phase 1 measures a full refold; the fold runs when events arrive, never in a read |
| A read-only mount cannot open a WAL database | medium | phase 1 tries it, phase 6 keeps the proof that `tests/read_only_state_root.rs` holds today |
| Catching up floods the link | medium | phase 8: 2,000 items evict no notice |
| Rename collides with other branches | medium | it lands alone, first, at its own land point |

Estimate: about 9,000 lines of source added and 7,000 removed, 6,000 lines of tests; the lead may widen this.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Component renamed to `store` | store | survivor: the same component under the id `store`; retired: packages/event-store, docs/platform/event-store |
| Core: envelope, order, ports, rules | declare: component store-core | subcomponent of `store`, because it provides the port and declaration contracts; stack=T3-event, hexagon=kernel, orchestration-ring=none, domain-scope=core |
| SQLite adapter | declare: component store-sqlite | subcomponent of `store`, owns the only door for SQL on store data; stack=T3-event, hexagon=infra, orchestration-ring=none, domain-scope=core; survivor: the SQLite file; retired: open JSONL segments, `checkpoint.rs`, both checkpoint files |
| Git adapter and the legacy door | declare: component store-git | subcomponent of `store`, owns the commit form of event refs; stack=T3-event, hexagon=infra, orchestration-ring=none, domain-scope=core; survivor: seal and publish code moved; retired: `reads_legacy` in every read |
| Opening, conversion, wiring of the ports | declare: component store-open | subcomponent of `store`, owns the only door that opens a store; stack=T3-event, hexagon=entry, orchestration-ring=none, domain-scope=core; survivor: this door; retired: `StoreLog` in apps/fgos/src/wiring/identity_log.rs, `event_reader.rs`, the assembly in `queue.rs`, `clone.rs`, `KeeperHistory`, `knowledge.rs` |
| Form of a ledger declaration | declare: contract store-ledger-declaration | provider `store-core`; file packages/store/contracts/ledger-declaration.schema.v1.json; each owner's own stream contract is an instance; survivor: those files; retired: packages/event-store/contracts/consumers.v1.json |
| Door: open a store | declare: door open-a-store | allowed only in `apps/fgos` and the coding pack's `main.rs` |
| Door: SQL on store data | declare: door sql-on-store-data | allowed only in `store-sqlite` |
| Door: write an event ref | declare: door write-an-event-ref | allowed only in `store-git` |
| Table of ref families (prefix, lock, fetch mapping) | git | declared by each owner, handed in by the host; retired: the names inside `publication.rs` and `repository_config.rs` |
| Locks `claim-ref`, `presence-ref`, `mail-body-ref` | holder-lock | rows of the existing lock registry |
| Channel `events`, clone id on the frame, turns by project | message-bus | a row and two fields of the existing channel contract |
| Ledger `project:supervision` | supervision | its events leave `project` |
| Ledger `project:allocation`, when the allocator's events exist | supervision | declared by whichever plan lands later |
| Ledger `project:release-check` | supervision | the green-check record leaves the queue code (X6) |

**Authority gate.** Held at every step, not only at the end:

1. Every phase ends with `fgos coding authority check --diff store-fast-front/plan`: 0 new violations and no new `exceptions` line. A
   phase that needs one stops and asks its lead to change the design; an exception is not a way through.
2. Every land point runs `fgos coding authority check --all` and `fgos coding authority render --check`: no more violations than at the
   branch point (1 on 2026-12-26: `watcher.rs` to `steps.rs`), and the rendered pages match.
3. A row is declared before the code it owns is written, and a retired row leaves in the change that removes its last use.
4. `mustNotOwn` of `store` names: what an event means, who holds work, whether a machine is dead, whose edit wins, when a command
   or worker ends, any component's name.
5. A reviewer of phases 3, 9, 10, 11 and 12 answers the four questions of the boundary map for each file it reads.

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Measure on real data](phase-01-measure.md) | - | plans/261226-1756-store-fast-front/reports/measure/** | running |
| 2 | [Rename to Store](phase-02-rename.md) | - | packages/event-store/**, packages/store/**, packages/agent-context-engine/**, packages/agent-protocol/**, packages/choice/**, packages/component-authority/**, packages/config/**, packages/distribution/**, packages/documentation/**, packages/execution/**, packages/git/**, packages/holder-lock/**, packages/host-runtime/**, packages/human-gate/**, packages/identity/**, packages/mailbox/**, packages/message-bus/**, packages/observe/**, packages/questions/**, packages/run-supervisor/**, packages/scheduler/**, packages/semantic-search/**, packages/session-host/**, packages/supervision/**, packages/workflow/**, packages/work-item/**, packages/work-state/**, apps/fgos/**, domains/coding/**, core/config-schema/**, core/config-standard/**, core/instructions/**, core/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, .fgos/instructions/effective/rules.json, AGENTS.md, Cargo.toml, Cargo.lock, package.json, .github/workflows/**, scripts/**, test/**, docs/**, changelog.d/261226-1756-store-fast-front.md | draft |
| 3 | [Core, ports and ledger declarations](phase-03-core-and-ports.md) | 2 | packages/store/**, packages/component-authority/model/**, packages/config/**, core/config-standard/store.yaml, core/config-schema/store.schema.yaml, Cargo.toml, Cargo.lock, test/architecture.test.mjs | draft |
| 4 | [Claims, presence and mail bodies leave the store's lock](phase-04-ref-locks.md) | 3 | packages/git/**, packages/holder-lock/**, packages/store/rust/store/**, apps/fgos/src/wiring/doctor/git.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/mailbox_body.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/src/main.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/tests/mailbox_routes.rs, packages/execution/node-addon/** | draft |
| 5 | [Model of sync, clone-id closing and floors](phase-05-model.md) | 3 | packages/store/rust/model/**, packages/store/rust/core/src/sync/**, packages/store/rust/core/src/floor.rs | draft |
| 6 | [SQLite adapter](phase-06-sqlite.md) | 1, 3 | packages/store/rust/sqlite/** | draft |
| 7 | [Git adapter and the legacy door](phase-07-git-adapter.md) | 3 | packages/store/rust/git/** | draft |
| 8 | [The link carries events](phase-08-link-channel.md) | 2 | packages/message-bus/**, apps/fgos/tests/message_bus.rs, apps/fgos/tests/message_bus_world/** | draft |
| 9 | [One door: opening, folds, conditional write](phase-09-one-door.md) | 6, 7 | packages/store/rust/open/** | draft |
| 24 | [Conversion and the way back](phase-24-conversion.md) | 4, 9 | packages/store/rust/open/** | draft |
| 10 | [Host callers move to the one door](phase-10-host-callers.md) | 24 | packages/store/rust/open/**, apps/fgos/**, apps/fgctl/**, packages/distribution/**, packages/host-runtime/** | draft |
| 11 | [Package callers move, questions and gates get a port](phase-11-package-callers.md) | 10 | packages/supervision/**, packages/choice/**, packages/work-state/**, packages/questions/**, packages/human-gate/**, domains/coding/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/questions_hook.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/tests/**, packages/component-authority/model/**, Cargo.lock | draft |
| 12 | [The old paths go, ledgers are declared, trial on real data](phase-12-old-paths-go.md) | 5, 11 | packages/store/**, apps/fgos/**, domains/coding/**, packages/execution/**, packages/component-authority/model/**, scripts/**, test/**, Cargo.toml, Cargo.lock | draft |
| 13 | [Supervision and release checks: own ledgers, kept state](phase-13-supervision-ledger.md) | 12 | packages/supervision/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/src/wiring/session_write_publish.rs | draft |
| 14 | [Work, questions and gates on kept state](phase-14-work-questions-gates.md) | 12 | packages/work-item/**, packages/questions/**, packages/human-gate/**, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/tests/backlog_door.rs | draft |
| 15 | [Mail, choices, authority scores and documents on kept state](phase-15-remaining-consumers.md) | 12 | packages/mailbox/**, packages/choice/**, packages/documentation/**, packages/component-authority/contracts/**, domains/coding/**, apps/fgos/src/wiring/knowledge.rs, apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs | draft |
| 16 | [Sync over the link: send, receive, compare](phase-16-sync.md) | 5, 8, 12 | packages/store/**, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/message_bus/**, apps/fgos/src/wiring/mailbox_sync.rs, core/config-standard/scheduler.yaml | draft |
| 17 | [Clone-id rules and falling back to git](phase-17-clone-ids-and-git-fallback.md) | 16 | packages/store/**, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/src/invocation_doors.rs | draft |
| 18 | [Three machines, two projects](phase-18-three-machines.md) | 17 | packages/store/**, apps/fgos/tests/store_link.rs, apps/fgos/tests/message_bus_world/**, apps/fgos/Cargo.toml | draft |
| 19 | [Git pace](phase-19-git-pace.md) | 18 | packages/store/rust/git/**, packages/store/rust/core/src/pace.rs, packages/store/rust/open/src/pace.rs, packages/store/rust/open/src/lifecycle.rs, packages/store/rust/open/tests/git_pace.rs, apps/fgos/src/invocation_doors.rs | draft |
| 20 | [Floors and retention](phase-20-retention.md) | 13, 15, 18 | packages/store/rust/sqlite/**, packages/store/rust/core/src/floor.rs, packages/store/rust/core/src/sync/**, packages/store/rust/open/src/sync/**, packages/store/rust/open/src/retention.rs, packages/store/rust/open/tests/catch_up.rs, packages/supervision/**, packages/mailbox/** | draft |
| 21 | [Status, lost writers, bounded export](phase-21-status-and-lost-writers.md) | 19, 20 | packages/store/**, apps/fgos/src/wiring/events.rs, apps/fgos/src/wiring/doctor/**, packages/host-runtime/**, packages/distribution/**, packages/session-host/** | draft |
| 22 | [Law, specs and decisions](phase-22-docs.md) | 21 | docs/**, core/skills/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, changelog.d/261226-1756-store-fast-front.md | draft |
| 23 | [Integration and evidence](phase-23-integration.md) | 14, 22 | plans/261226-1756-store-fast-front/reports/**, packages/store/rust/open/tests/**, packages/store/rust/open/examples/**, apps/fgos/tests/store_link.rs, test/store/** | draft |

`fgos resource-check --plan plans/261226-1756-store-fast-front` prints the waves. `Cargo.toml`, `Cargo.lock`, the lock
registry and the channel contract each have one writer per wave; generated files are regenerated, never edited.

**Land points.** Six, so that no branch lives long beside a busy trunk. Each leaves every verb working on its own, passes the
pre-land verify, and can be the last one for a while. The new crates of phases 5, 6, 7, 9 and 24 sit in new directories, collide
with nobody, and land with the callers that use them, so trunk never carries two live paths.

| Point | After phases | What changes for a user | Way back |
|---|---|---|---|
| 1 | 1, 2 | names only | revert |
| 2 | 3, 4, 8 | claims no longer wait for an event sync; the link's new channel is unused | the chain verb of phase 4, then revert |
| 3 | 5, 6, 7, 9, 24, 10, 11, 12 | the one cutover: data in SQLite, still synced through git as today | `fgos events revert-conversion` |
| 4 | 13, 14, 15 | lists answer from kept state | raise again what is open in the new ledgers, then revert; state is rebuilt |
| 5 | 16, 17, 18 | machines exchange events directly, git keeps its pace | `messageBus.enabled: false` |
| 6 | 19, 20, 21, 22, 23 | status, lost writers; pace and retention built but switched off | configuration |

**Public surface.** What stays, and every deliberate change. Anything not listed here that changes is a defect: every land
point compares the command manifest, `--json` answers and refusal codes with the branch point and explain each difference.

| Surface | Stays | Changes on purpose |
|---|---|---|
| Commands of the components above (`backlog`, `questions`, `supervisor`, `mailbox` and others) | names, flags, JSON fields | none beyond the two behaviours below |
| `fgos events` | `sync`, `status`, `seal`, `export` with their flags; `seal` still certifies what is open now | `status` gains fields; `export` needs a bound; new `revert-conversion` (with `--release-hold`), `declare-lost` |
| Git refs, commit form, event JSONL, event types | byte for byte | none |
| Refusal codes, doctor row ids, operation ids (`event-store.status`), fault classes (`event-store-end-trigger`) | meaning and exit codes | `event-store-*` becomes `store-*` (owner's order, criterion 20), once, at point 1, with three names of their own because the plain one is taken or unclear: `event-store-missing` is `question-stream-missing`, `event-store-unavailable` is `store-open-failed`, `event-store-store-moved` is `store-moved`; new `store-not-converted` at point 3; `fgctl repair` refuses a converted clone |
| Configuration | `eventStore` is still read, in each file on its own, also by dotted key; `config check` and doctor warn when the two differ | `store` wins where one file sets a key under both; the new keys of phase 3 |
| Locks, permissions | `event-seal`, `event-append` | locks `claim-ref`, `presence-ref`, `mail-body-ref`; the supervisor may run `declare-lost`; `fgos internal git drain-ref-chains` |
| Two behaviours of existing verbs | | `supervisor queue` warns instead of refusing over another machine's copy; `authority check --record` no longer fails because others write (both rows ask for it) |
| Node addon | the Git and config parts | its store functions go at point 3, with `scripts/event-store/*`, which use them |
| Rust API inside the repository | old module paths work by re-export until point 3 | crate name at point 1; opening, reading and appending at point 3, with every caller moved there |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change, before each of the six land points | fgos coding verify --base main --worktree <plan worktree> | lead |
| land the plan branch, at each of the six land points | fgos land store-fast-front/plan | lead |
| before phase 2 starts, widen it by the two files whose comments carry the old name | fgos supervisor widen 261226-1756-store-fast-front --phase 2 --criterion 20 --path .gitignore --path .githooks/pre-commit | lead |
| right after land point 1 and before phase 3 starts, name `packages/store/**` beside `packages/event-store/**` in the high-risk path class of this repository | fgos config patch <file> --reason <text> | supervisor |
| land that change at once, so the main checkout stays clean | fgos land --paths .fgos/config.yaml --message <text> | supervisor |
| once a release that holds point 1 is activated, land the `store` section its upgrade wrote into this repository's configuration | fgos land --paths .fgos/config.yaml --message <text> | supervisor |
| after the release that holds point 3 is activated on a clone, run the upgrade a second time: the first one is performed by the previous `fgctl`, which cannot convert, and every store verb refuses `store-not-converted` until the second one. Never run the previous release's `events export` on the real clone: it exhausts memory | fgctl upgrade | supervisor |
| read the live proof of criterion 8 on each machine | fgos events status --json | supervisor |
| after the live conditions below hold, switch the pace or one ledger | fgos config patch <file> --reason <text> | supervisor |

### Cleanup
Standing rule. One addition: the store itself deletes a clone's old JSONL files 30 days after that clone's conversion, and
only while the kept copy still matches them by count and hash.

### Beyond the rule
| item | question |
|---|---|
| Changes a locked law: L3 clause 1 and its name. Truth is the events in the store, in SQLite on the machine and in each ledger's durable place; kept state stays rebuildable. Also replaces `D-ADR0055`, "no daemon, no signal" in the store's spec, and two lines of D1 in `ds-tavwapf4xk` ("a machine that was off gets it from git", "no machine keeps anything for another") | q-6argmhbyzc |
| Widens what the direct link carries: every event of a shared ledger, so also owner answers and approvals, which the message-bus spec says it never carries. They come only from machines the owner confirmed, and git carries the same events today | q-6argmhbyzc |
| Irreversible: old JSONL files are deleted 30 days after conversion, and once a ledger without git is pruned its old events are gone from that machine | q-6argmhbyzc |
| Edits projects' configuration by itself: the upgrade adds `store` with the values of `eventStore`, in the project file and the global file. The old key stays until no release in use reads it, so criterion 20 ("no old name in configuration") is met for fgOS's own files at `done`, and for existing project files at that later upgrade | q-6argmhbyzc |
| Criterion 5 is proven on a driven clock at `done`, not live: the switch to the slower pace comes later, and until then the number of pushes stays as today | q-6argmhbyzc |
| New permission: the supervisor may run `fgos events declare-lost`; every other head is refused | q-6argmhbyzc |
| `fgos events export` without a bound is refused; it runs today | q-6argmhbyzc |
| During this plan and until its release is active, a development build refuses the store of a clone it does not serve | q-6argmhbyzc |
| Pre-approved stop: if phase 1 misses criterion 1, 15 or 16 the plan stops and asks; it never switches library by itself | q-6argmhbyzc |
| Pre-approved switch after `done`, by the supervisor and with no new question: git every 30 minutes once `p-67622caw26` is closed; one ledger at a time off git, with its retention in the same change (30 days, the allocator's 7), once every machine active in the last 30 days runs the new release and the link was up for 48 hours. Until then both stay as today | q-6argmhbyzc |
| Criterion 15 "no SQL outside the SQLite adapter" is read as SQL on the store's data; the code that reads another tool's SQLite login file stays | q-6argmhbyzc |
| Four new subcomponents of `store` in the authority model (`store-core`, `store-sqlite`, `store-git`, `store-open`), one per crate; no component outside them may open a store or import an adapter | q-6argmhbyzc |
| Two departures from the approved design: going back to an old release needs origin, because git carries the events; and a normal shutdown pushes at once only when no other machine holds a copy | q-6argmhbyzc |
| Machines compare numbers every 60 s instead of the proposed 30 s, because the daemon pulses once a minute | q-6argmhbyzc |

### Split
Ports, then adapters in parallel, then one cutover of all callers, because a caller left on the old path would write to a
file nobody reads; the pace and ledger switches stay behind configuration because being wrong there loses the copy git holds.

## Follow-up after `done`

The lead asks the secretary for one row for each, with these facts:

| Follow-up | Owner | Not before |
|---|---|---|
| Criterion 8 measured on the owner's machines | supervisor | 24 h after the release is activated on both |
| Git pace to 30 minutes | supervisor | `p-67622caw26` closed |
| `project:allocation` first, then supervision, mail, keeper log and release checks leave git, one at a time | supervisor | the pace switch, plus 48 h of a steady link |
| `p-7a5iu2ferg` items 2 to 4: 24 h of lock holds measured, item 4 done | its own row, kept open | 24 h after activation |

## State at close (2026-12-28)

What shipped differs from the text above in these places; the closing report has the detail
([reports/closing.md](reports/closing.md)).

- Criterion 11 closes without N5 (row `p-afz72h3hic`).
- The pre-approved switch "one ledger at a time off git, with its retention in the same change" is **suspended until
  `p-afz72h3hic` is done**: pruning cannot be undone today, and on 2026-12-28 the owner decided not to prune git-kept
  ledgers and to keep `project:allocation` on git with `keep: forever`
  (`plans/reports/review-261228-1451-pruned-ledger-to-git-deferred.md`). The switch of the git pace is not affected.
  Later the same day the owner approved a new ledger class that git keeps only for a recent window; it is planned and
  built separately, and `project:allocation` is to use it, so `keep: forever` on git holds only until then.

## Owner questions

`q-6argmhbyzc`: approval of this plan and of every item under Beyond the rule, asked again after the plan check reopened it; it
replaces `q-slfvtmfbsu` (approved 2026-12-26), with the same outcome, criteria, footprint and items. Run frame: dispatches=40,
mutatingDispatches=24, rigorFloor=high. The plan is pinned to `fg-server2-jdp2bv` and starts first there (owner, 2026-12-26).

## Reality check

Reader: two fresh agents that did not write the plan, on 2026-12-26: a reality check and a red team. Both read the draft of
19 phases and the revision of 23; the first read a third time, on authority, boundaries, land points and the allocator plan.
What answers that third reading, and phase 24, was read again only as far as the plan check below went.
The plan check before delivery, two more fresh reviewers on 2026-12-26, blocked phases 1, 2, 12 and 24; nothing had been built.
A fresh reader then read the corrections against the code and found one blocking error, now fixed, and seven small ones; it found nothing
that needs the owner again. The fixes to that reading are text and were not read again. Its worst case, before the fix: a sync killed at one
point, then the renamed release activated, and that clone's sync with git refuses until the journal is repaired; local writes are kept. The planner confirmed four findings in the code.
Worst case: before the fixes, one development run converts the shared store and the active release refuses every store verb on
that clone. After them, the worst is a kill between activating a release and converting: every store verb on that clone refuses until the
named command is run, and nothing is lost. A way back while origin is unreachable refuses, and the clone stays on the new release.
By the reader's replay of event commits of 19 to 26 December, one machine makes up to 531 pushes a day at the 2-minute rule (no
confirmed copy), 250 at 5 minutes and 48 at 30; 48 is reached exactly, so phase 19 makes it a bound by spacing every push.
Not checked: SQLite's speed on real data, the time of a conversion, a read-only WAL database, Stateright's network model, the
fixes for G1 to G6, macOS and Windows, a live link over days, whether a reader today holds a lock of rank 58 or more. Phases 1
and 5 check the first five before any data moves.

| finding | disposition |
|---|---|
| Any new build can convert the live store (both readers) | accepted: conversion is an explicit activation step, refused to any other host (phases 24, 10) |
| The way back reconverts, and the old release refuses the exported history | accepted: redesigned as a push to git, rebuilt receipts and a hold marker; tested with the previous release's real binary (phases 24, 23) |
| Finished recovery chains under the old lock name block mail bodies, both ways | accepted: phase 4 step 4 and its way back |
| New locks share rank 58 with `event-seal` (both readers) | accepted: rank 59 |
| Confined or lock-holding readers cannot convert | accepted: conversion never happens in a read; a named refusal until then (phase 10) |
| The ledger contract has no owner in the parallel phases (both readers) | accepted: phase 12 declares every ledger and adds the empty modules |
| One state per ledger does not fit the transition | accepted: kept state is keyed by ledger and fold (phase 3) |
| A link that is up is not a store that receives | accepted: reachable means a recent number exchange with that clone (phases 8, 16) |
| The configuration move changes old releases (both readers) | accepted: both keys stay, the new one wins (phase 2) |
| Catch-up overflows the outbox and evicts notices | accepted: caps per channel and a send window (phase 8) |
| Duplicate numbers after the SQLite file is lost | accepted: a rebuilt database mints a new clone id first (phase 9) |
| A machine returning after 30 days writes to the old supervision ledger | accepted: the old ledger is checked for good (phase 13) |
| Criterion 5 has no margin and is not live at `done` | accepted: a bound by spacing (phase 19), and named under Beyond the rule |
| "Today's pace" was wrong for this repository and for a single machine | accepted: the configured interval stays until the switch |
| Phases 10 and 14 of the draft are too large | accepted: each split in three |
| Phase 2 is large | rejected: it is mechanical and must land in one piece, as the reader also says |
| New permission and the export refusal missing from Beyond the rule | accepted: added, with `packages/session-host` in phase 21 |
| Rows not cited cannot close | accepted: added; two that reach beyond the store stay open |
| Link delay compared two clocks | accepted: measured on the sender (phases 16, 21) |
| Secret masking not mentioned | accepted: required by the door (phase 3) |
| Leaving git never started pruning | accepted: both change together (phases 3, 19) |
| Tests could stay green with a fix removed | accepted: old chains and the previous binary are named in phases 4, 18 and 24 |
| Second reading: the way back could lose events acknowledged while it runs | accepted: the last own events go into the old open log under the locks (phase 24 step 2) |
| Second reading: a lost writer blocks the way back for good | accepted: a declared position counts as held (phases 24, 21) |
| Second reading: the revert path left mail bodies blocked | accepted: chains are compacted at once and drained by the way back (phases 4, 24) |
| Second reading: activation and conversion are not one step | accepted: two resumable steps (phase 10) |
| Second reading: the send window can stall | accepted: a place frees at the deadline (phase 16) |
| Second reading: an old release may count a rewritten event twice | accepted: tested with the previous binary, with a fallback (phase 18) |
| Second reading: `fgctl repair` on a converted clone | accepted: refused, names the way back (phase 10) |
| Second reading: phase 9 too large, files without an owner, phase 18 could not fix what it finds | accepted: phase 24 split off, footprints and dependencies corrected |
| Second reading: "no SQL" would fail on the login store | accepted: scoped to the store's data, named under Beyond the rule |
| Third reading (authority, boundary map, land points): the entry crate breaks the gate while old callers import it | accepted: a new crate, `packages/store/rust/open`; the old one stays `infra` until phase 12 |
| Third reading: land point 2 would not compile | accepted: phase 4 after 3 and owning the callers of git's port; `promote` goes in phase 12 |
| Third reading: the allocator's ledger could reopen a released hold, or lose one off git | accepted: the floor keeps open holds and the ids of released ones; that a hold is not on git is the owner's choice of 2026-12-26; rules for the floor written in Neighbour and phase 13 |
| Third reading: a program that knows few ledgers could push one that left git | accepted: declarations are recorded in the store, an unknown ledger is never pushed (phase 3) |
| Third reading: reading another project's store across releases | accepted: through that project's own `fgos` |
| Third reading: gaps in the boundary map and the public surface | accepted: rows added; every land point compares |
| Plan check: phase 12's verify runs an example from the crate it deletes | accepted: `-p fgos-store-open` |
| Plan check: phase 1 never compares bytes, names no judged run for criterion 16, times the smaller ledger, asks for private timings, and leaves state rows, doubling and idle open | accepted: all fixed in phase 1, which now says that a pass covers a stand-in schema; phase 23 measures the shipped code |
| Plan check: phase 24 asks for a link-only event and a lost position before either exists | accepted: proven in phases 18 and 21 |
| Plan check: the way back may never end while other clones send | accepted: its hold marker also stops taking in foreign events (phases 24, 16) |
| Plan check: nobody calls the deletion of old files | accepted: phase 20 step 7 |
| Plan check: a running head waits on the old code while the new release answers with the new one | accepted: with another answer than the proposed one. Accepting both in new code cannot reach a head already running on the old release. New heads match the common ending, which also covers a rollback and keeps no old name; an older head gets a refusal before any write and sends the command again (phase 2 step 5) |
| Plan check: "`eventStore` only where `store` is absent" on merged configuration lets a global `store` beat a project's own value; the scheduler's dotted key misses the fallback | accepted: read per file before the merge, in one place that every reader passes (phase 2 step 4) |
| Plan check: an old release's config door writes only the old key | accepted: `store` wins and a warning row names both values; the release cannot know which is newer |
| Plan check: two files outside every footprint, three generated trees outside phase 2's | accepted: the trees are in phase 2's row; the two comments by a widen (Host steps) |
| Plan check: new code names collide with existing ones | accepted: names of their own; the planner's search over all 72 names found one more unclear one and an alias that phase 3 needs |
| Plan check: keep list and old-name test incomplete | accepted: list extended, paths checked too. Rejected in part: `--cached` alone would judge the last commit and not the phase's work, so it is used for `.fgos/` only |
| Plan check: `.fgos/config.yaml` has no copy in a linked worktree | accepted: out of phase 2; two host steps name the door and the executor |
| Reading of the corrections: the rename would change a writer name that git's recovery journal hashes | accepted: `event-store-sync` stays, with a test (phase 2 step 3); confirmed in `sync.rs:375, 484` and `publication.rs:107` |
| Same: keep list misses guards, captured data and the rename's own texts | accepted: added (phase 2 step 3) |
| Same: `config check`, doctor and the write door do not pass through the one reading place | accepted: each has its rule (phase 2 step 4) |
| Same: pruning first would make the old files undeletable, and the call has no site | accepted: order fixed (phase 20), call wired in phase 12 |
| Same: a second run of the way back could double events or leave the marker | accepted: log replaced whole, marker removed on refusal (phase 24) |
| Same: phase 1's 10% limit is within noise, and an always busy machine has no verdict | accepted: median of five runs, more reads when they scatter, "not judged" while the machine is busy (phase 1). The 10% itself stays as approved |
| Same: a configuration change with no landing step | accepted: host step added |
| Impact analysis recorded as not queried | accepted: posture recorded; the query runs in phases 10 and 11 |

## Risks and rollback

| If | Then |
|---|---|
| Phase 1 misses a number | nothing has moved; stop and ask |
| The rename breaks a project's configuration | the old key is still there, so the previous release reads what it read before; a backup of the file is kept |
| The conversion finds a count or hash that differs | it stops before `store.json` changes; the clone stays on the old files |
| The new store is wrong after conversion | `fgos events revert-conversion` pushes every event to git, whose format never changed, rebuilds the old receipts, sets `v: 1` and drains the claim, presence and mail-body chains; then the previous release is activated. Needs origin. A hold marker stops a second conversion. Possible for 30 days |
| Sync over the link misbehaves | `messageBus.enabled: false`; git-durable ledgers go through git every 5 minutes, ledgers without git wait |
| A ledger must return to git | set its durable place back: not yet pruned, it continues from where it stopped. Pruned: **no way back today**, the ledger is skipped with `store-ledger-pruned` (row `p-afz72h3hic`), so no project prunes |

Before the third land point: revert. After it: `fgos events revert-conversion` in each clone, then the previous release.
