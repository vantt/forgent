---
contract: plan-v1
title: "message-bus, level 1: the owner's machines hear about mail, main and each other within seconds, over a direct link beside git"
status: draft
blockedBy: []
footprint:
  - plans/261224-2212-message-bus-level-one/**
  - Cargo.toml
  - Cargo.lock
  - packages/message-bus/**
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/holder-lock/contracts/lock-registry.schema.v1.json
  - packages/identity/**
  - packages/mailbox/**
  - packages/fgosd/**
  - packages/distribution/rust/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - packages/config/rust/src/bundle.rs
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/git/contracts/mutation-census.v1.json
  - core/config-standard/messageBus.yaml
  - core/config-schema/messageBus.schema.yaml
  - apps/fgos/Cargo.toml
  - apps/fgos/src/main.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/message_bus.rs
  - apps/fgos/src/wiring/message_bus/**
  - apps/fgos/src/wiring/mailbox_ingest.rs
  - apps/fgos/src/wiring/mailbox_remote.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/wiring/mailbox_verbs.rs
  - apps/fgos/src/wiring/mailbox_verbs/**
  - apps/fgos/src/wiring/identity_log.rs
  - apps/fgos/src/wiring/presence.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/daemon.rs
  - apps/fgos/src/wiring/doctor/mod.rs
  - apps/fgos/src/wiring/doctor/message_bus.rs
  - apps/fgos/tests/message_bus.rs
  - apps/fgos/tests/message_bus_notice.rs
  - domains/coding/rust/src/test/depmap.rs
  - scripts/build-rust-distribution.mjs
  - scripts/run-tests.mjs
  - scripts/lib/test-dep-recorder.mjs
  - test/rust-host/release-tree.test.mjs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - test/setup/doctor-registry.test.mjs
  - test/suite-baseline.json
  - test/architecture.test.mjs
  - .github/workflows/message-bus.yml
  - .github/workflows/ci.yml
  - .github/workflows/release-assets.yml
  - docs/platform/message-bus/spec.md
  - docs/platform/fgosd/spec.md
  - docs/platform/identity/spec.md
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/release-manifest.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/reading-map.md
  - changelog.d/261224-2212-message-bus-level-one.md
  - changelog.d/261224-2213-message-bus-runs.md
source:
  - plans/discussions/ds-tavwapf4xk-machine-bridge-and-local-bus/DISCUSSION.md
  - p-zkqi6v7h45
created: 2026-12-24
lead: lead
host: fg-server2-jdp2bv
---

# message-bus, level 1

Mode: high-risk (a new long-lived process that listens on the network, its own key check, a new trust path into the
mailbox, three operating systems). A smaller lane would not be honest: a mistake in the key check lets a stranger in.

Settled discussion: `ds-tavwapf4xk` (decisions D1-D10 in section 4, design and criteria in section 6). D-ids below are its
own unless another discussion is named; the shape of an `fgosd` part is D6 of `ds-dewrrfsb7k`.

## Facts checked on main at 54accdf550

- **Mail is deduplicated, but only for 64 ids.** `ingest_remote` (`packages/mailbox/rust/core/src/remote.rs`) takes a message once by
  `(machine, id)` under the record's lock. `forget_old_remote` keeps `mailbox.counters.maxKeys` ids (64). Git mail is safe because its cursor
  moves; a link copy does not move the cursor, so this memory must grow first (phase 5). `Duplicate` also means "refused before".
- **The mailbox limits a sender** to 20 sends, and a pair to 12, in 10 minutes; 10 may wait per sender, 50 per recipient. Both sides apply them.
- **This project keeps mail bodies in a git ref** (`mailbox.remote.bodyRef: true`): `send` pushes the body to origin before it writes the event,
  and refuses when origin is unreachable. The trial measured commit and push at 914 ms median, 1,802 ms p99, to a temporary repository.
- **Every ingest marks the baseline.** `advance_remote_cursor` sets `baselined = true` even with an empty cursor. A link copy
  given to a record without a baseline would change what the later git ingest reads. The link path must refuse there.
- **`verify` in `mailbox_ingest.rs` judges age by the event's `ts`,** which is outside the signature. `sentAt` is signed.
- **Bodies are at most 2,048 bytes** (`WIRE_MAX_BODY_BYTES`). With `mailbox.remote.bodyRef` the event holds only the body's
  hash, so a link copy must carry the body beside the event.
- **A confined head's mail is written by the host,** relayed through the head's request socket. `.fgos/runtime` is read-only in a
  cage (checked from this session). A spool there is therefore closed to cages and needs no new grant.
- **Identity's log fold skips unknown event types** (`Claim::parse` in `shared.rs`), so a new event type is safe for older
  releases. The presence record is not: `check` serializes the parsed struct again, so an added field would break the
  signature on an older release.
- **`presence-seen` decides claim takeover.** It holds the last value seen and when. Feeding link data into it would mix two
  sources and disturb that verdict, so live status needs a file of its own.
- **Signing.** `signing::sign` and `verify` run `ssh-keygen` inside Identity; the pins of all three known machines are `confirmed`.
- **The watcher tick takes the lock `watcher`** and gives up when it is held (`RepoLock` in `supervision.rs`, `SkippedBusy` in
  `packages/supervision/rust/src/watcher.rs`). `scheduler-job:detect` is only looked at by the pulse; no job takes it, whatever the scheduler spec
  says. An entry for one item does not exist; `p-n6navlplnv` already has it in its Done-when, so it stays there.
- **`fgosd` is planned, not built** (`261224-1547-fgosd-machine-daemon`, `ready`). Its spec will describe the shape of a part and
  build none. It allows itself no network and no async runtime, so `message-bus` must be a program of its own.
- **The mailbox sync job can be off** (it was on fg-server2 when the discussion looked; it is on now), so nothing may depend on it to carry
  addresses.
- **Machine pins are shared by all projects of a user** (`pins.rs`), so a confirmed machine is not by itself allowed into every project.
- **The release and CI build with `cargo build --workspace`,** which would switch on an optional network feature for `fgos` too.
- **The mail rename** (`261224-2206-agent-mailbox-item-is-a-mail`, draft) edits the same mailbox files. It changes names only: phase 5 starts from main
  as it is then.
- **Tailscale.** On fg-server2 `tailscale status --json` shows nine peers, all of the same user, none tagged.
- **Prior art.** `git log -S'raw public key'` finds only the trial report; `packages/` has no bus, bridge or connector crate, and the
  model has no such row.
- **Impact analysis.** `fgos dispatch decide --for impact-analysis` answers `in-process`, not stale: `impact-analysis: full`.
  Each phase runs `impact` upstream on every symbol it changes, with an `rg` cross-check.

## Outcome

Two of the owner's machines learn of each other's work in seconds: mail arrives at once, a notice calls the watcher at once,
and each knows whether the other is up. If the network or `message-bus` fails, nothing is lost; everything falls back to the
pace of git.

## Acceptance criteria

Numbers and meaning are those of the discussion's section 6. "On one machine" means real processes with separate state roots.
"The message-bus workflow" is `.github/workflows/message-bus.yml`: Linux, macOS and Windows, no `continue-on-error`.

1. [core] Mail sent from one machine is in the other's mailbox and "received" is back at the sender, p99 under 2 s over 100
   mails, on one machine (`apps/fgos/tests/message_bus.rs`).
   Owner decision, 2026-12-25: on one machine the 2 s bound is judged on a release build and, with `bodyRef` on, from
   the hand-off to the bus. `send` itself takes about 5 s there (the push of the body to origin) and is `p-5cjrus36wg`.
2. [core] A notice calls the watcher within 2 s. Many notices during a running watcher cause exactly one more run
   (`apps/fgos/tests/message_bus_notice.rs`; the rule itself with a fake clock in the service crate).
3. [core] The other machine's status is in Identity's machine register; `message-bus` keeps no copy (same file; Identity tests).
4. [core] `message-bus` stopped, or the link cut half way: no mail is lost, it arrives through git, none shows twice
   (`apps/fgos/tests/message_bus.rs`).
5. [core] After the peer restarts, or the path is blocked for 45 s and opens: sending works again within 5 s
   (`packages/message-bus/rust/link/tests/recovery.rs`).
6. [core] An unknown key, an unconfirmed key, a key whose confirmation was withdrawn and a wrong signature are each refused, one
   test each (`packages/message-bus/rust/link/tests/trust.rs`, Identity tests). `message-bus` never reads the machine key. An
   independent reviewer has read the key check (`reports/key-check-review.md`, no open finding).
7. [core] A machine paired with none opens no network port. A paired one sends only to paired machines (program crate tests).
8. [core] Three processes linked directly: one notice reaches both others; one being off does not slow the other (same).
9. [core] `fgosd` starts a killed `message-bus` again (`packages/fgosd/rust/tests/parts.rs`). The link crate does not depend on
   the service crate (`test/architecture.test.mjs`).
10. [core] The crates build and pass their tests on Linux, macOS and Windows (the message-bus workflow).
11. [core][live-proof: supervisor] Between fg-server and fg-server2, on the activated release with `fgosd`: criterion 1 with
    p99 under 5 s, from `sentAt` to the stored answer (`linkReceipts` in `fgos mailbox status --json`).
12. [debt-ok] A real run on one Windows and one macOS machine; a real run with three machines; private memory at idle under 15 MB.

## Non-goals

- Levels 2 to 4 (see, control, heavy freight), the command door and its list of commands.
- Pairing machines of different Tailscale accounts, and automatic confirmation of a machine's key.
- Making the watcher or keeper faster, or a watcher entry for one item (`p-n6navlplnv`); fast claims (`p-visehu5hoy`).
- Any change to who may take over a claim, or to how mail travels through git.

## Approach

```
sender -> outbox file -> message-bus A == QUIC ==> message-bus B -> fgos (B's active release) -> receiver
             the answer goes back the same way, to the sender's component
```

**Two crates and a thin program (D2).** `packages/message-bus/rust/link` (`fgos-message-bus-link`) connects machines and carries bytes.
`packages/message-bus/rust/service` (`fgos-message-bus`) has the services, the item and the outbox, and no network code; `fgos` depends only on
it. `packages/message-bus/rust/program` (`fgos-message-bus-program`) joins the two and holds the binary `fgos-message-bus`. A feature switch in place
of the third package would put the network code into `fgos` in every workspace build.

**Senders write a file.** A host-side door puts one item in `<main checkout>/.fgos/runtime/message-bus/outbox/`. The bus looks at
each listed project's outbox every 200 ms. This needs no socket, works alike on three systems, and stays closed to cages. The bus
holds a second lock only while it accepts items (enabled, with a usable peer); when that lock is free the door writes nothing and says
`not-running`, so nothing piles up. Items have a deadline, the outbox a cap.

**Receivers are `fgos` itself (D4).** The bus starts `<active release>/bin/fgos internal message-bus deliver --channel <name>
--dir <project>` with the items on standard input, one process per batch. It never reads their content. Each channel is one row of
a contract: name, service (`call` or `cast`), size cap, deadline, and `each` or `merge`. A merged receiver says `began` when it starts the real
work; until then it absorbs new notices, afterwards at most one more waits. Each channel has slots of its own, so a slow watcher never delays mail.

| Channel | Service | Receiver | What it does |
|---|---|---|---|
| `mail` | call, each | mailbox | same checks as git mail, records it, wakes as the mailbox allows, answers "received" |
| `notice` | cast, merge per project directory | watcher | waits 0 to 1 s at random, waits for the lock `watcher`, says `began`, fetches events, runs the tick |
| `status` | cast, merge per machine and kind | Identity | replaces that machine's entry in the register; the bus also reports link up and link lost |

**Notices in this round** are `main-moved` (after a land) and `question-answered` (after its event is pushed). Only these two acts
send, never a sync or a tick, so two machines cannot keep waking each other. The receiver fetches events without pushing, and after three
ticks caused by notices within 30 s the next ones start 5 s apart.

**Trust (D9).** The bus makes its own ed25519 key. Identity signs `{project, machine, bridge key, addresses, port, time}` with the machine key and
publishes it as an event `identity.bridge-published` in its shared stream. A peer is usable only when that signature holds, the
machine's pin is `confirmed`, and the address belongs to a peer of the same Tailscale user. The TLS handshake uses raw public keys
(RFC 7250) both ways and accepts only keys of usable peers. Pins are read again every 2 s; a peer that stops being usable is cut
off. The receiver takes the machine from the key, never from the item, and `mail` must be signed by that same machine. A record counts
only when its signed time is newer than the one kept under the same key, so an old one published again changes nothing. A peer may reach only the projects in whose
event store its record was found, the same reach it has through git.

**Network.** The bus listens only on this machine's Tailscale addresses, on a port chosen once and kept. With no confirmed other
machine it opens nothing. Both sides dial, so one open direction is enough. The peer's program confirms each item within 2 s, before its receiver works on it; without that the connection is dropped at once and dials again, at most 1 s apart (D8). Each peer has its own bounded queue and task, so a dead peer delays no other.

**Nothing depends on it.** The sender always writes the Event Store first. Mail not answered within 30 s is left to git.

**Rejected:** a role inside `fgosd` (no network, 5 MB limit); a role inside `fgos` (a 92 MB program that belongs to one project's
release); a local socket (a second mechanism for Windows, and a door for cages); watching Event Store logs as the outbox (the bus
would have to read content, against D7 of `ds-dewrrfsb7k`); adding fields to the presence record (breaks older releases); a
file-change library (a new dependency to save a cheap directory read).

**Order.** Phases 1 to 7, 11 and 12 need no built `fgosd` (D6) and land as one land point: with nothing starting the bus, its locks are free,
every door answers `not-running` and the heartbeat does nothing extra. The one thing they take from `fgosd` is the shape of a project entry
(directory, environment), which phase 8 checks against what landed. Phases 8 to 10 are parked until the `fgosd` plan is done, because they change code it creates.

**Assumptions pinned here** (all in the approval question): the two notice kinds; no automatic confirmation (D9 says the owner
confirms; the older D23 of `ds-64l3h22msc` allowed it); addresses in the project's event store, as that D23 already had it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Link between machines, services, outbox, the process | declare: component message-bus | approved discussion:ds-tavwapf4xk#D2; no row owns this; stack=T3-event, hexagon=infra, orchestration-ring=none, domain-scope=core; new crates link, service and program under packages/message-bus/rust. Placement is checked by `fgos coding authority check --diff` in phase 1, once the row exists |
| Channel table, item and answer files, hello and frames | declare: contract message-bus-channels | model row id `message-bus/channels.v1`; provider message-bus, consumer host-surface; file packages/message-bus/contracts/channels.v1.json |
| Bridge key signature, `identity.bridge-published`, usable peers | identity | at: packages/identity/rust/src/bridge.rs |
| Live machine register | identity | at: packages/identity/rust/src/live.rs |
| Taking one mail from the link, and the sender's receipts | agent-mailbox | both copies go through the existing `verify` and `Record::ingest`; no second path into the record |
| `fgos internal message-bus deliver` and the calls that send | host-surface | at: apps/fgos/src/wiring/message_bus.rs |
| Keeping a part alive, and its declaration | declare: contract fgosd-parts | model row id `fgosd/parts.v1`; provider fgosd, consumer packaging-distribution; file packages/fgosd/contracts/parts.v1.json; the component row comes from plan 261224-1547 |
| `entries.messageBus`, installing it beside `fgosd` | packaging-distribution | same install door as `fgosd` |
| Doctor row `message-bus` | doctor-readiness-registry | at: apps/fgos/src/wiring/doctor/message_bus.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Component, channel contract, outbox, host door](phase-01-component-and-outbox.md) | - | Cargo.toml, Cargo.lock, packages/message-bus, packages/component-authority/model, packages/holder-lock/contracts, packages/config, core/config-standard/messageBus.yaml, core/config-schema/messageBus.schema.yaml, apps/fgos/Cargo.toml, apps/fgos/src/main.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/message_bus, test/architecture.test.mjs, docs/platform/message-bus/spec.md, docs/platform/README.md, docs/platform/architecture-map.md, docs/platform/component-boundary.md, docs/platform/governance.md, docs/platform/system-overview/spec.md, docs/reading-map.md | 1 | draft |
| 2 | [The link: keys, connections, recovery](phase-02-link.md) | 1 | packages/message-bus/rust/link, Cargo.lock, .github/workflows/message-bus.yml | 2 | draft |
| 3 | [Identity: bridge key, usable peers, live register](phase-03-identity.md) | 1 | packages/identity, docs/platform/identity/spec.md | 2 | draft |
| 4 | [The services: rules and delivery](phase-04-services.md) | 1 | packages/message-bus/rust/service | 2 | draft |
| 5 | [Mail over the link](phase-05-mail.md) | 1 | packages/mailbox, apps/fgos/src/wiring/message_bus/mail.rs, apps/fgos/src/wiring/mailbox_ingest.rs, apps/fgos/src/wiring/mailbox_remote.rs, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/src/wiring/mailbox_verbs.rs, apps/fgos/src/wiring/mailbox_verbs, docs/platform/agent-mailbox/spec.md | 2 | draft |
| 6 | [Notices and machine status](phase-06-notice-and-status.md) | 3, 5 | apps/fgos/src/wiring/message_bus.rs, apps/fgos/src/wiring/mailbox_sync.rs, apps/fgos/src/wiring/message_bus/notice.rs, apps/fgos/src/wiring/message_bus/status.rs, apps/fgos/src/wiring/identity_log.rs, apps/fgos/src/wiring/presence.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/questions.rs, apps/fgos/src/wiring/supervision.rs, docs/platform/supervision/spec.md | 3 | draft |
| 7 | [The whole path on one machine](phase-07-end-to-end.md) | 5, 6, 11 | apps/fgos/tests/message_bus.rs, apps/fgos/tests/message_bus_notice.rs, apps/fgos/Cargo.toml, Cargo.lock | 4 | draft |
| 8 | [fgosd keeps parts alive](phase-08-fgosd-parts.md) | 12 | packages/fgosd, packages/message-bus/rust, packages/component-authority/model/contracts.yaml, apps/fgos/src/wiring/daemon.rs, docs/platform/fgosd/spec.md | 6 | parked |
| 9 | [The release ships and installs message-bus](phase-09-ship-and-install.md) | 8 | packages/distribution, apps/fgos/src/wiring/doctor, domains/coding/rust/src/test/depmap.rs, scripts, test/rust-host, test/setup/doctor-registry.test.mjs, .github/workflows/ci.yml, .github/workflows/release-assets.yml, docs/platform/packaging-distribution, docs/how-to/install-fgos-in-a-project-and-use-doctor.md | 7 | parked |
| 10 | [Documents and closing gate](phase-10-integration.md) | 9 | docs/platform/message-bus/spec.md, changelog.d/261224-2213-message-bus-runs.md, packages/git/contracts/mutation-census.v1.json, test/suite-baseline.json, plans/261224-2212-message-bus-level-one/reports | 8 | parked |
| 11 | [The program: network and process](phase-11-program.md) | 2, 3, 4 | packages/message-bus/rust/program, Cargo.lock | 3 | draft |
| 12 | [Key check review, three systems, first land](phase-12-review-and-first-land.md) | 7 | .github/workflows/message-bus.yml, changelog.d/261224-2212-message-bus-level-one.md, plans/261224-2212-message-bus-level-one/reports | 5 | draft |

The mutation census is generated: the lead regenerates it on the plan branch after each merge.

Phases 11 and 12 run in waves 3 and 5. Estimate: about 4,300 lines of source and 3,900 of tests added.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| publish the plan branch, which starts the message-bus workflow | fgos plan-branch-push | lead |
| closing gate on the plan's own change, before each of the two land points | fgos release check --worktree <plan worktree> | lead |
| land the plan branch: after phase 12, and after phase 10 | fgos land message-bus-level-one/plan | lead |
| read the live proof of criterion 11 after the release | fgos mailbox status --json | supervisor |

The lead reads workflow results with `gh run view`; that is a read, not a host step. The live proof needs
`mailbox.crossMachine.enabled` on both machines.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| New component `message-bus` (approved in the discussion, D2) | q-cuuekizt4b |
| A new always-running program outside any cage that listens on this machine's Tailscale address and accepts only the owner's confirmed machines | q-cuuekizt4b |
| fgOS keeps its own key check on top of `quinn` and `rustls`; one independent agent reads it before land | q-cuuekizt4b |
| The bridge's public key, Tailscale addresses and port are published in the project's event store, so everyone who can read the repository can read them | q-cuuekizt4b |
| Beside the two crates of D2 there is a third small package that only joins them into the program, so `fgos` never contains network code | q-cuuekizt4b |
| Criterion 11 is measured on the next 100 real mails between the two machines, or on what arrived in 7 days, because the mailbox limits forbid sending 100 test mails at once | q-cuuekizt4b |
| This project's mail still needs git to answer before `send` succeeds (`bodyRef`); the link makes arrival fast, not sending without origin | q-cuuekizt4b |
| Criterion 2 under a flood: after three watcher runs caused by notices within 30 s, the next ones start 5 s apart, so a notice can then wait longer than 2 s | q-cuuekizt4b |
| First notices are only `main-moved` and `question-answered`; a notice runs the full watcher tick, so its effect stays slow until `p-n6navlplnv` | q-cuuekizt4b |
| No machine is confirmed automatically, though both are on one Tailscale account | q-cuuekizt4b |
| Phases 8 to 10 wait for the `fgosd` plan; until then the code is on main and nothing starts it | q-cuuekizt4b |

### Split
Two land points, cut where the real dependency is: everything that does not need a built `fgosd`, then what does. No shim is built for the
gap, because an absent bus is a state every door must handle anyway.

## Owner questions

- `q-cuuekizt4b` (approve-end-state): answered `Approve` by the owner on 2026-12-24.

## Reality check

Reader: two fresh agents that did not write this plan, on 2026-12-24: one did the reality check, one the red team. Both said the first draft was not ready.
The planner checked the lock, the 64 ids, the mail limits and the `fgosd` install rule in the code again. Both read the revision again and found the original findings
resolved or nearly so, and new ones, which are in the table as "second reading". The red team read the last
corrections too: one hole was left, a limit shared by all machines; it is fixed as the reader proposed, and that last sentence was not read again. Nothing else blocks asking the owner.
Worst case: the link fails or a peer's record is stale, and the two machines are back to the pace of git until someone looks at `fgos doctor`; no mail is lost, except further mail of a
faulty machine that floods this one. If the key check were wrong, a machine on the owner's Tailscale network could put mail and watcher calls into shared projects; it still could not land code or answer for the owner.
Not checked: delivery time on a loaded machine (process start, `ssh-keygen`), so the 2 s and 5 s targets are unproven; anything on Windows or macOS, `ring` included; `quinn`
and `rustls` behaviour beyond the trial report; phases 8 to 10 against real `fgosd` code.

| finding | disposition |
|---|---|
| Both: the notice waited on a lock the watcher never takes, so a notice during a tick was lost | accepted: waits for `watcher`; fact corrected |
| Both: with the scheduler's tick running, many notices made two more runs | accepted: `began` rule, phase 4 step 3; tested against a tick the bus did not start |
| Both: 100 mails break the mailbox's own limits, and status lists only 8 | accepted: ten senders, five recipients in the test; `linkReceipts` over real mail for criterion 11 |
| Red team: only 64 taken ids are remembered, so mail could show twice | accepted: phase 5 step 0, with a test of 100 by link and then git |
| Reader: `bodyRef` pushes to origin before each mail, not counted | accepted: tested with it on and off, clock from the start of `send`, live from `sentAt`; told to the owner |
| Both: slow notices could take all delivery slots | accepted: slots per channel |
| Both: merging lost the event fetch and mixed machines | accepted: every notice fetches; status merges per machine and kind |
| Both: an old bridge record could win, and a second project might never publish | accepted: newest signed time wins, kept and published per project |
| Red team: a changed key or address was never looked up again | accepted: fetch with growing intervals while a confirmed machine is unreachable |
| Red team: a confirmed machine could reach projects it does not share | accepted: only projects in whose store its record was found |
| Red team: tests could touch the real machine | accepted: all paths are arguments, temporary home, a test that fails on real paths |
| Red team: a refused mail could be reported as received | accepted: `received` only when the message is in the record |
| Both: a project with cross-machine mail off would still take link mail | accepted: `not-ready` |
| Reader: a `serve` feature breaks under `--workspace` builds | accepted: a third thin package |
| Reader: phase 4 reads a file `fgosd` defines later | accepted: path passed in, two fields only, checked in phase 8 |
| Reader: phase 4 too large, phase 7 at the limit | accepted: phases 11 and 12 split off |
| Reader: no test cut the link in mid-flight | accepted: phase 7 step 3 |
| Reader: footprint gaps, changelog only in a parked phase, plan worktree removed by the first land | accepted: rows of phases 6, 7, 12; phase 12 steps 3 and 4 |
| Reader: heartbeat returns early; sync job is on again; two clones; environment; resend interval | accepted: phases 4 and 6, facts |
| Red team: the first land point fetched events every 5 minutes for nothing | accepted: only while the bus runs |
| Red team: project on an older release has no delivery door | accepted: phase 4 step 6, phase 7 step 4 |
| Red team: the off switch had no owner | accepted: the program stays up and closes the link |
| Red team: undo after activation leaves the program running | accepted: real reverse path under Risks |
| Red team: a release that changes only `message-bus` would not install it | accepted: digest per file, phase 9 |
| Red team: a faulty confirmed peer could keep the watcher busy | accepted: ticks are spaced under a flood, rate limit per peer |
| Red team: reading records could pin a wrong first key | accepted: read only for confirmed machines |
| Red team: phase 8 could not correct the program | accepted: footprint widened |
| Second reading, both: one failed delivery switched the link off for a project until its next activation | accepted: only the exact answer of an old release does; phase 4 step 6 |
| Second reading, both: `linkReceipts` counted only answered mail | accepted: unanswered mail counts as over the limit |
| Second reading, reader: 5 s between ticks narrowed criterion 2 | accepted: only under a flood, and put to the owner |
| Second reading, reader: Windows and macOS first tried in phase 12 | accepted: workflow starts in phase 2 |
| Second reading, reader: no way to put the relay in the path, or to see a real path being read | accepted: published address as a library argument; source check |
| Second reading, reader: the bus could be downgraded; link items named no project | accepted: phases 9 and 4 |
| Second reading, red team: a slow receiver could cut the whole link | accepted: the peer's program confirms receipt, the answer is a separate item |
| Second reading, red team: reachable is per machine but access per project | accepted: fetch also while this project lacks the record |
| Second reading, red team: "link up" could be stale after a restart | accepted: one `link` kind, reported at start and each minute |
| Second reading, red team: this machine could become its own peer | accepted: excluded, with a test |
| Second reading, red team: one faulty peer could fill the id memory for all | accepted: limits per machine for link and git mail, none shared |
| Second reading, red team: a running sync lost the event fetch | accepted: waiting form of the sync |
| Second reading, red team: the second clone waited for the first; copied record widened reach; clock set back; disabled bus still fetched; mail dated ahead | accepted: phases 3, 4, 5 and 6 |

## Risks and rollback

| Risk | Level | Proof point |
|---|---|---|
| The key check accepts a stranger | high | Criterion 6: one test per refusal, and the independent review |
| A link copy damages the mailbox's git path (baseline, cursor) | high | Phase 5 tests: no baseline, cursor unchanged, both orders, both at once |
| Mail shows twice because the memory of taken ids is too small | high | Phase 5 makes it last as long as mail can arrive; test: 100 by link, then git |
| A test touches the account's real bus, projects or Tailscale | high | Phase 11: every path is an argument; a test fails on any use of the real home |
| Link data makes a machine look alive or dead for claims | high | Phase 3 test: writing the live register leaves `presence-seen` and every takeover verdict unchanged |
| Two machines keep waking each other | medium | Phase 6 test: a delivered notice sends no item |
| `fgosd` lands in a different shape than its plan says | medium | Phase 8 starts by reading what landed; its steps name behaviour, not symbols |
| Processes per arriving item load a busy machine | medium | Batching, `merge`, slots per channel, spacing of ticks under a flood, a rate limit per peer |
| Old and new releases on two machines | medium | The hello names version and channels; an unknown channel or a release without the door falls back to git (phase 7 step 4) |

Rollback before a release: revert the land commit of either land point. After activation, `messageBus.enabled: false` in the machine's config
closes the link within seconds with no loss, because git carries everything. Activating an older release alone does not remove the program, since
`fgosd` never goes back by itself: run `fgos daemon uninstall`, then activate the older release in every project it lists. No project data changes format; the one new event type is ignored by
releases that do not know it.
