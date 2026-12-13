---
contract: plan-v1
title: "Tier 3 closes: event-store faults are typed and throttled, secrets never reach a stored event or a tracked friction line, observe journals use the record door, the questions crate reaches infra only through ports, agent-protocol follows the CLI versions in use, and the tier-3 model rows say what the code is"
description: "Step 4, tier 3, of the order of all work (D4 of ds-mqxkeqf44j): the real-work rows of the T3-event components (event-store, observe, session-host, questions, agent-protocol, agent-context-engine, agent-start-context) that no other plan owns, re-checked on main 2026-12-03 at 4f874f7c08. Phases 1-8 share no file with running tier 2 (261203-0800); phases 9 and 10 are parked on it."
status: done
priority: P2
blockedBy: []
base: c312ae4209585595aa189e386f1f702984c77641
source:
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/DISCUSSION.md
  - plans/discussions/ds-mqxkeqf44j-stabilize-fgos-bottom-up-scan/scan-tier-3.md
  - plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md
  - plans/standing-orders.md
  - p-uys2d2jgrm
  - p-pn4q63tcf5
  - p-duxnm52lzh
  - p-nykfevjxqf
  - p-slkn4zybwm
  - p-o4uzgelsb5
  - p-6aljlkph2p
  - p-aq4i5usrzn
  - p-ljatpf2sfr
  - p-lbmjxsrhaq
  - p-zvc3iilh5w
  - p-s3wbwcczts
  - p-fgnwt6jtns
  - p-ugfaio2ovf
  - p-mt5ckaxxjk
  - p-nhbmjkc4nu
  - p-lbjm77jek7
created: 2026-12-03
footprint:
  - plans/261203-0930-tier-3-event-store-observe-session-host-protocol/**
  - packages/event-store/rust/src/errors.rs
  - packages/event-store/rust/src/walk.rs
  - packages/event-store/rust/src/append.rs
  - packages/event-store/rust/Cargo.toml
  - packages/event-store/rust/tests/append_recovery.rs
  - packages/event-store/contracts/result-codes.v1.json
  - apps/fgos/src/wiring/events.rs
  - packages/durable-file/rust/src/lib.rs
  - packages/durable-file/rust/tests/install.rs
  - packages/observe/rust/src/**
  - packages/observe/rust/tests/**
  - packages/observe/rust/Cargo.toml
  - packages/observe/rust/*-kinds.json
  - packages/observe/contracts/**
  - core/observe/**
  - test/event-store/**
  - test/observe/**
  - test/rust-host/observe-store-lock.test.mjs
  - src/cli/command-registry.mjs
  - .gitignore
  - Cargo.lock
  - packages/questions/**
  - apps/fgos/src/wiring/questions.rs
  - apps/fgos/tests/questions_head.rs
  - packages/agent-protocol/**
  - packages/mailbox/contracts/adapters.v1.json
  - packages/mailbox/rust/store/tests/nudge_typed.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - src/session-host/head-plan.mjs
  - src/session-host/head-grants.mjs
  - src/session-host/head-start.mjs
  - src/session-host/head-request.mjs
  - test/session-host/head-plan.test.mjs
  - test/session-host/head-grants.test.mjs
  - test/session-host/head-start.test.mjs
  - test/session-host/head-permission-mode.test.mjs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/src/head_request.rs
  - src/event-store/config.mjs
  - src/event-store/consumers.mjs
  - src/event-store/seal-coalescing.mjs
  - src/event-store/native.mjs
  - src/event-store/maintenance.mjs
  - packages/component-authority/model/components.yaml
  - packages/component-authority/model/contracts.yaml
  - packages/component-authority/model/layers.yaml
  - test/architecture.test.mjs
  - docs/platform/questions/spec.md
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/agent-start-context/spec.md
  - docs/platform/event-store/spec.md
  - docs/platform/session-host/spec.md
  - docs/platform/observe/spec.md
  - docs/platform/agent-protocol/spec.md
  - changelog.d/261203-0930-*.md
  - plans/backlog/p-uys2d2jgrm-*.md
  - plans/backlog/p-pn4q63tcf5-*.md
  - plans/backlog/p-duxnm52lzh-*.md
  - plans/backlog/p-nykfevjxqf-*.md
  - plans/backlog/p-slkn4zybwm-*.md
  - plans/backlog/p-o4uzgelsb5-*.md
  - plans/backlog/p-6aljlkph2p-*.md
  - plans/backlog/p-aq4i5usrzn-*.md
  - plans/backlog/p-ljatpf2sfr-*.md
  - plans/backlog/p-lbmjxsrhaq-*.md
  - plans/backlog/p-zvc3iilh5w-*.md
  - plans/backlog/p-s3wbwcczts-*.md
  - plans/backlog/p-fgnwt6jtns-*.md
  - plans/backlog/p-ugfaio2ovf-*.md
  - plans/backlog/p-mt5ckaxxjk-*.md
  - plans/backlog/p-nhbmjkc4nu-*.md
  - plans/backlog/p-lbjm77jek7-*.md
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/src/wiring/metrics_sources.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/observe_declarations.rs
  - packages/run-supervisor/rust/src/supervise/terminal.rs
  - apps/fgos/src/wiring/observe_query.rs
  - packages/session-host/rust/src/pane_io.rs
  - docs/platform/architecture-map.md
  - docs/platform/system-overview/spec.md
  - packages/secrets/rust/src/**
  - packages/secrets/rust/Cargo.toml
  - packages/secrets/rust/tests/**
  - packages/event-store/rust/src/promote.rs
  - packages/git/node-addon/src/event_store.rs
  - packages/git/node-addon/Cargo.toml
  - packages/config/rust/src/event_store.rs
  - docs/platform/secrets/spec.md
  - packages/config/rust/src/**
  - packages/config/rust/Cargo.toml
  - packages/event-store/rust/tests/common/mod.rs
  - packages/event-store/rust/tests/support/driver.rs
  - packages/event-store/rust/tests/p02_review.rs
  - packages/event-store/rust/tests/cursor_incremental.rs
  - packages/config/rust/tests/golden_no_echo.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/run-result/rust/tests/unit_summary.rs
  - packages/run-result/rust/tests/layout_fixture.rs
  - apps/fgos/src/wiring/identity_log.rs
  - docs/platform/component-boundary.md
  - docs/platform/README.md
  - plans/backlog/p-bjxsvxtrhk-*.md
lead: head:lead-forgent-261203-0930-tier-3-aa554
host: fg-server2-jdp2bv
---

# Tier 3 closes: typed faults, no stored secrets, one record door, ports for questions, current CLI versions

This is step 4, tier 3, of the order of all work (D4 of `ds-mqxkeqf44j`). The supervisor asked for it on 2026-12-03,
with tier 2 (`261203-0800`) running. Tier 3 is the stack value `T3-event`: `event-store`, `observe`, `session-host`,
`questions`, `agent-protocol`, `agent-context-engine` and `agent-start-context` (`components.yaml`).

**Scope.** Every open backlog row whose code change sits in those components, crossed with `scan-tier-3.md` and
re-checked on main at `4f874f7c08` (2026-12-03): none of the scan's open rows has landed since, and four were filed
after it. Option A of the standing order (`plans/standing-orders.md`, 2026-12-02 17:45) assigns no row to tier 3: its
two rows are git (`p-rx55njw5fq`, in tier 2) and supervision (`p-x27xexadzk`). Scan defects D1, D2, D4 and G9 are
still open; D5 is fixed for code paths (`763c65f43c`) but not for docs directories or `contracts.yaml` notes; D3 and
G1 are fixed (`packages/session-host/` is in session-host's paths). Left out on purpose, each with its reason:

| Item | Why not here |
|---|---|
| p-cz7myhbnxu, p-tep6reiuef, p-b4bf2p4iv7, p-y3umlovk73, p-25q7tz6jtt, p-kmavlfevvu | already `done` |
| p-w7xxmhttze | claimed by draft plan `261201-2353` (eval engine), whose phase 3 owns the observe record door's eval use |
| p-pwk2jfpvqv, p-yrhsr6wf7v | claimed by draft plan `261201-1234` |
| p-3sy6timboa (faults onto the record door) | the fault log is where a failed record-door write is recorded, and faults are written when no store exists; moving them onto the door removes that channel. A design decision, handed to the secretary in the closing report |
| p-l5qm6qo5zu | waits on `WorkSource` moving (Work, T7) |
| p-wgbzcazoak | `decision-question.mjs` and the gates live in Work (T7) |
| p-zsy3fmbcpd | macOS event store needs a real Mac power-loss proof; part of the cross-platform owner program |
| p-7voq66pfrn, p-ufv3u65p3s, p-6ock5utzfd, p-a6uqmeqbvs | a new binding or a widened head grant (p-7voq names the owner's pick); beyond the rule, so their own owner question |
| p-opi2umm5iy, p-wyxefmikmt, p-mqxnwwhnf4, p-sx2aps3heh, p-qu6inz54uz | new features, an owner deferral, or a shaped decision first (RUL104: additions the owner picks) |
| p-hmgeirtvfb | no capture of a codex update banner exists, and the banner appears only when an update is out; its runner parts are T5 |
| p-lbjm77jek7, launcher-ring part | the four `head-*.mjs` launcher exceptions go with the Rust port of the head and rotation use cases (`p-kkkgpg6dzc`, plan 2 of `ds-wham5txfkv`); tier-2 phase 7 is changing the same files now. Phase 9 does its `head-grants.mjs` part |
| p-i3wtdpfeyk, p-fllz2aajji, p-gfdhojihyf and the scan's other rows that change T4, T5 or T9 code | their code sits above tier 3 |
| scan plans and discussions (`261122-2110`, `261125-2137`, `261016-1306`, `ds-e26zcar63f`, `ds-fxk42e32f4`, `ds-3c3n4rgrmj`, `ds-liu5g4k3gh`) and stale branches | step-0 cleanup, the supervisor's (`cleanup-list.md`) |

## Outcome

1. **Event-store faults are typed and throttled.** A raced Git config read reaches the host's events child as a typed
   cause, and `events.rs` matches the value, not a substring. Two appends sweeping the same events directory never
   fail `NotFound`. A repeated identical trigger failure writes at most one fault record per interval
   (p-uys2d2jgrm, p-pn4q63tcf5, p-duxnm52lzh).
2. **Secrets never stored.** A declared secret value never appears in a stored or pushed event payload, and the event
   hash covers the masked bytes. Friction `detail` is redacted before append, and the record store directory is
   ignored in every clone (p-nykfevjxqf, p-slkn4zybwm).
3. **Observe journals use the record door.** Case open and close and snapshots are declared kinds written through
   `RecordDoor`; an explicit, idempotent migration copies the old shards; readers use the records; the old writers and
   contracts are deleted after migration (p-o4uzgelsb5, p-6aljlkph2p).
4. **Runs and discussions are query presets.** `metrics runs` and `metrics discussions` run named definitions through
   the query engine with their output contract kept; their own aggregation code is deleted (p-aq4i5usrzn).
5. **The questions crate reaches infra only through ports.** `packages/questions` (hexagon `domain`) no longer
   imports the identity, git, observe, host-runtime or process crates; the host wiring supplies adapters (scan D1).
6. **Agent-protocol follows the CLI versions in use.** Claude 2.1.333 is a tested version for `session type` and
   mailbox wake, with fixtures captured from a live pane; a multi-line draft cut off with an ellipsis has a vector; a
   not-ready pane is a named `terminal:delivery-unknown:not-ready` reason; the codex hook-trust live pass is recorded;
   herdr's `send-text` over an existing draft is answered from a capture (p-ljatpf2sfr, p-lbmjxsrhaq, p-zvc3iilh5w,
   p-s3wbwcczts, p-fgnwt6jtns).
7. **A shaper lands its own branch by unique prefix.** A shaper whose name is a unique prefix of its discussion topic
   lands its own discussion branch and still cannot land another's (p-ugfaio2ovf).
8. **Event-store Node files without file work.** `config.mjs`, `consumers.mjs` and `seal-coalescing.mjs` keep their
   rules and hand file and process work to the existing infra adapters (`native.mjs`, `maintenance.mjs`)
   (p-mt5ckaxxjk, code part).
9. **Owner answers wait instead of failing; the grant table is a pure table.** `questions answer` under a held
   event-store lock waits on a ticket like `session write`. `head-grants.mjs` reads the grant table through a port
   the callers pass (p-nhbmjkc4nu, p-lbjm77jek7 grants part).
10. **Tier-3 model rows and specs say what the code is.** The held exceptions of the event-store files are removed;
    questions, agent-context-engine, agent-start-context and session-host are `live`; their specs' Implementation
    lines match main; the event-store spec drops the merged branch and removed verb and settles its §23.2 gate list;
    the tier-3 docs directories are in their components' `paths`; `T3-event` names all seven components;
    `contracts.yaml` drops its stale "path prefix did not cover" notes for tier 3 (scan D2, D4, D5, G9; p-mt5ckaxxjk
    model part).

## Acceptance criteria

1. [core] `rg -n 'message\.contains' apps/fgos/src/wiring/events.rs` finds no config-race match and the typed cause
   has a test; a `durable-file` test runs two sweeps of one directory with a vanishing temp and neither fails; a test in
   `invocation_fault.rs` shows identical faults inside one interval write one record; `node --test
   test/event-store/triggers.test.mjs` and `cargo test -p fgos-event-store -p fgos-durable-file -p fgos-observe -p fgos`
   pass.
2. [core] `packages/event-store/rust/tests/append_recovery.rs` proves a declared secret is masked in the stored and
   pushed payload and the hash covers the masked bytes, with one wiring proof in `test/event-store/`; a `friction.rs`
   test appends a secret-looking error text and the stored record holds none of it (no secret printed by the proof);
   `.gitignore` lists `.fgos/observe/records/`; `cargo test -p fgos-event-store -p fgos-observe` passes.
3. [core] `rg -n '"cases"|"snapshots"' packages/observe/rust/src` finds no old shard writer; `fgos metrics case
   migrate` and `fgos metrics snapshot migrate` (or the one subcommand the phase names) copy old shards idempotently
   (a test runs it twice); `observe.case.v1.json` and `observe.snapshot.v1.json` are deleted with their writers;
   `cargo test -p fgos-observe` and `node --test test/observe/ test/rust-host/observe-store-lock.test.mjs` pass.
4. [core] `metrics runs` and `metrics discussions` produce their existing output from definitions under
   `core/observe/` (one test per preset at the definition layer); their aggregation functions are deleted; `cargo test
   -p fgos-observe` passes.
5. [core] `packages/questions/rust/Cargo.toml` lists none of `fgos-identity`, `fgos-git`, `fgos-observe`,
   `fgos-host-runtime`, `fgos-process`; `cargo test -p fgos-questions -p fgos` and `node --test test/questions/` (if
   present) pass; `node --test test/architecture.test.mjs` reports no hexagon finding for questions.
6. [core] `claude.rs` and `packages/mailbox/contracts/adapters.v1.json` name 2.1.333 with fixtures captured from a live
   pane; the not-ready reason and the multi-line ellipsis vector are in `terminal_vectors.rs`; `cargo test -p
   fgos-agent-protocol -p fgos-session-host -p fgos-mailbox-store` passes.
7. [debt-ok] Live proofs: `session type` submits into an idle Claude 2.1.333 head and `mailbox --wake` nudges it; a
   codex-hook-trust `fgos run --provider openai` passes through `codex-herdr-bwrap` and `codex-cli-bwrap` on fg-server2;
   herdr `send-text` over a draft is captured. Each is run when the machine offers it; a missing one is named debt with
   what blocked it.
8. [core] `test/session-host/head-plan.test.mjs` proves a unique-prefix shaper lands its own branch and cannot land
   another's; `node --test test/session-host/head-plan.test.mjs` passes.
9. [core] `config.mjs`, `consumers.mjs` and `seal-coalescing.mjs` import no `node:fs` or `node:child_process`;
   `node --test test/event-store/` passes; `test/node-files-baseline.txt` does not grow.
10. [core] A test holds the event-store lock during `questions answer` and shows the answer recorded once the lock is
    free; `head-request.v1.json` `busyTickets.verbs` includes it; `head-grants.mjs` takes the table through a port and
    imports no native door; `cargo test -p fgos -p fgos-run-supervisor` and `node --test test/session-host/` pass.
11. [core] `components.yaml` has no held exception on the three event-store Node files; the four components are
    `live`; the five specs' Implementation lines match main; `T3-event`'s meaning names the seven components; `node
    --test test/architecture.test.mjs` passes and reports no violation in tier-3 paths beyond the named launcher
    exceptions that `p-kkkgpg6dzc` retires.
12. [core] Each source row is set `done` with its commit, or stays open with a named reason in the closing report.
    `npm test` and `cargo test --workspace` are green on the merged tree (`fgos release check --worktree <integration
    worktree>`).

## Non-goals

- Every item in the table above.
- New Node files. New code is Rust; `test/node-files-baseline.txt` only shrinks.
- Making the hexagon rule blocking in `test/architecture.test.mjs`; it stays report-only (owner answer `q-rvwbfgqkyh`
  A). Phase 5 removes the finding; it does not change the rule.
- Retiring the old tracked friction shard `.fgos/observe/friction/pid-2016389.jsonl` by hand; `friction migrate`
  already owns it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Typed config-race cause | event-store | survivor: `errors.rs` codes and `result-codes.v1.json`; retired: the substring match in `events.rs` |
| Fault throttle | observe | survivor: `invocation_fault.rs` `record_with` (the host's writer) |
| Secret masking at append | event-store | survivor: `fgos-secrets` `RedactionSet` (first consumer); the event store calls it, no second masker |
| Friction detail redaction | observe | survivor: the same `RedactionSet`; retired: the cap-only `stamped_detail` |
| Case and snapshot kinds | observe | survivor: `RecordDoor` and kind discovery; retired: `case_journal.rs` and `snapshot.rs` shard writers and their v1 contracts |
| Runs and discussions presets | observe | survivor: the query engine and definitions; retired: the aggregation in `runs.rs`, `discussions.rs`, `scorecard.rs` |
| Questions ports | questions | survivor: the questions crate's use cases; the adapters live in the host wiring (`apps/fgos/src/wiring/questions.rs`) |
| Grant table port | session-host | survivor: `nativeDoor().sessionHost` as the adapter; retired: the native-door import in `head-grants.mjs` |
| Questions answer ticket | run-supervisor | survivor: `busyTickets` in `head-request.v1.json`, as `session write` uses it |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Event-store faults typed and throttled](phase-01-event-store-faults-typed.md) | - | packages/event-store/rust/src/errors.rs, packages/event-store/rust/src/walk.rs, packages/event-store/contracts/result-codes.v1.json, apps/fgos/src/wiring/events.rs, packages/durable-file/rust/src/lib.rs, packages/durable-file/rust/tests/install.rs, packages/observe/rust/src/invocation_fault.rs, test/event-store/triggers.test.mjs | 1 | done |
| 2 | [Secrets never stored](phase-02-secrets-never-stored.md) | 5 | packages/event-store/rust/Cargo.toml, packages/event-store/rust/src/append.rs, packages/event-store/rust/tests/append_recovery.rs, test/event-store/facade.test.mjs, packages/observe/rust/Cargo.toml, packages/observe/rust/src/friction.rs, .gitignore, Cargo.lock, `changelog.d/261203-0930-secrets-never-stored.md`, `packages/secrets/rust/src/**`, `packages/secrets/rust/Cargo.toml`, `packages/secrets/rust/tests/**`, `packages/event-store/rust/src/promote.rs`, `packages/observe/rust/tests/boundary_test.rs`, `packages/observe/rust/src/friction_cli.rs`, `packages/git/node-addon/src/event_store.rs`, `packages/git/node-addon/Cargo.toml`, `packages/config/rust/src/event_store.rs`, `docs/platform/secrets/spec.md`, `packages/config/rust/src/**`, `packages/config/rust/Cargo.toml`, `packages/event-store/rust/tests/common/mod.rs`, `packages/event-store/rust/tests/support/driver.rs`, `packages/event-store/rust/tests/p02_review.rs`, `packages/event-store/rust/tests/cursor_incremental.rs`, `packages/config/rust/tests/golden_no_echo.rs` | 2 | done |
| 3 | [Observe journals use the record door](phase-03-observe-journals-on-the-record-door.md) | - | packages/observe/rust/src/case_journal.rs, packages/observe/rust/src/metrics_cli/case.rs, packages/observe/rust/src/metrics_cli/snapshot.rs, packages/observe/rust/src/metrics_cli/harness.rs, packages/observe/rust/src/metrics_cli/mod.rs, packages/observe/rust/src/metrics_cli/runs.rs, packages/observe/rust/src/metrics_cli/scorecard.rs, packages/observe/rust/case-kinds.json, packages/observe/rust/snapshot-kinds.json, packages/observe/contracts/**, packages/observe/rust/tests/**, test/observe/**, test/rust-host/observe-store-lock.test.mjs, src/cli/command-registry.mjs, `changelog.d/261203-0930-observe-records-migrate.md`, `packages/observe/rust/src/metrics_cli/entropy.rs`, `apps/fgos/src/wiring/observe_declarations.rs`, `apps/fgos/src/wiring/observe_query.rs`, `packages/component-authority/model/contracts.yaml`, `docs/platform/architecture-map.md`, `docs/platform/observe/spec.md`, `docs/platform/system-overview/spec.md` | 1 | done |
| 4 | [Runs and discussions are query presets](phase-04-runs-and-discussions-presets.md) | 2, 3 | packages/observe/rust/src/metrics_cli/runs.rs, packages/observe/rust/src/metrics_cli/discussions.rs, packages/observe/rust/src/metrics_cli/scorecard.rs, core/observe/**, packages/observe/rust/tests/**, `packages/observe/rust/src/metrics_cli/harness.rs`, `packages/run-result/rust/tests/unit_summary.rs`, `packages/observe/rust/src/metrics_cli/mod.rs`, `packages/observe/rust/src/scorecard.rs`, `packages/observe/rust/src/query/**`, `packages/run-result/rust/tests/layout_fixture.rs` | 3 | done |
| 5 | [The questions crate reaches infra only through ports](phase-05-questions-through-ports.md) | - | packages/questions/**, apps/fgos/src/wiring/questions.rs, `apps/fgos/src/wiring/questions_hook.rs`, `apps/fgos/src/wiring/metrics_sources.rs`, `apps/fgos/src/wiring/portfolio.rs`, `Cargo.lock` | 1 | done |
| 6 | [Agent-protocol follows the CLI versions in use](phase-06-agent-protocol-versions-and-captures.md) | - | packages/agent-protocol/**, packages/mailbox/contracts/adapters.v1.json, packages/mailbox/rust/store/tests/nudge_typed.rs, packages/session-host/rust/tests/typed_wake.rs, `packages/run-supervisor/rust/src/supervise/terminal.rs`, `packages/session-host/rust/src/pane_io.rs` | 1 | done |
| 7 | [A shaper lands its own branch by unique prefix](phase-07-shaper-prefix-land.md) | - | src/session-host/head-plan.mjs, test/session-host/head-plan.test.mjs | 1 | done |
| 8 | [Event-store Node files without file work](phase-08-event-store-node-files.md) | - | src/event-store/config.mjs, src/event-store/consumers.mjs, src/event-store/seal-coalescing.mjs, src/event-store/native.mjs, src/event-store/maintenance.mjs, test/event-store/consumers.test.mjs, test/event-store/seal-coalescing.test.mjs | 1 | done |
| 9 | [Owner answers wait; the grant table is a pure table](phase-09-answers-wait-and-grant-table.md) | 5 | apps/fgos/src/wiring/questions.rs, apps/fgos/tests/questions_head.rs, packages/run-supervisor/contracts/head-request.v1.json, packages/run-supervisor/rust/src/head_request.rs, src/session-host/head-grants.mjs, src/session-host/head-start.mjs, src/session-host/head-request.mjs, test/session-host/head-grants.test.mjs, test/session-host/head-start.test.mjs, test/session-host/head-permission-mode.test.mjs | 2 | done |
| 10 | [Tier-3 model rows and specs](phase-10-model-rows-and-specs.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9 | packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, packages/component-authority/model/layers.yaml, test/architecture.test.mjs, docs/platform/questions/spec.md, docs/platform/agent-context-engine/spec.md, docs/platform/agent-start-context/spec.md, docs/platform/event-store/spec.md, docs/platform/session-host/spec.md, docs/platform/observe/spec.md, docs/platform/agent-protocol/spec.md, `docs/platform/component-boundary.md`, `docs/platform/README.md`, `plans/backlog/p-bjxsvxtrhk-*.md` | 4 | done |
| 11 | [Integrate, gate, close the rows](phase-11-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | plans/261203-0930-tier-3-event-store-observe-session-host-protocol/reports/**, plans/backlog/p-uys2d2jgrm-*.md, plans/backlog/p-pn4q63tcf5-*.md, plans/backlog/p-duxnm52lzh-*.md, plans/backlog/p-nykfevjxqf-*.md, plans/backlog/p-slkn4zybwm-*.md, plans/backlog/p-o4uzgelsb5-*.md, plans/backlog/p-6aljlkph2p-*.md, plans/backlog/p-aq4i5usrzn-*.md, plans/backlog/p-ljatpf2sfr-*.md, plans/backlog/p-lbmjxsrhaq-*.md, plans/backlog/p-zvc3iilh5w-*.md, plans/backlog/p-s3wbwcczts-*.md, plans/backlog/p-fgnwt6jtns-*.md, plans/backlog/p-ugfaio2ovf-*.md, plans/backlog/p-mt5ckaxxjk-*.md, plans/backlog/p-nhbmjkc4nu-*.md, plans/backlog/p-lbjm77jek7-*.md, `apps/fgos/tests/cli_tests.rs`, `packages/agent-protocol/contracts/fixtures/terminal/claude/**`, `packages/agent-protocol/rust/tests/terminal_vectors.rs`, `packages/agent-protocol/rust/src/terminal/**`, `apps/fgos/src/wiring/identity_log.rs`, `plans/backlog-archive/p-uys2d2jgrm-a-raced-git-config-read-reaches-the-host-s.md`, `plans/backlog-archive/p-pn4q63tcf5-an-event-store-append-failed-once-on-a-temp.md`, `plans/backlog-archive/p-duxnm52lzh-an-event-store-end-trigger-failure-and-a-seal.md`, `plans/backlog-archive/p-nykfevjxqf-event-payloads-are-not-masked-for-declared.md`, `plans/backlog-archive/p-slkn4zybwm-redact-friction-detail-before-append-or-keep-it.md`, `plans/backlog-archive/p-o4uzgelsb5-move-the-case-journal-onto-the-record-contract.md`, `plans/backlog-archive/p-6aljlkph2p-move-snapshots-onto-the-record-contract-observe.md`, `plans/backlog-archive/p-lbmjxsrhaq-claude-2-1-332-multiline-draft-vector.md`, `plans/backlog-archive/p-zvc3iilh5w-a-named-terminal-delivery-unknown-not-ready.md`, `plans/backlog-archive/p-ugfaio2ovf-a-shaper-whose-head-name-is-a-prefix-of-its-discussion-topic-cannot-land-its-own-discussion-branch.md`, `plans/backlog-archive/p-mt5ckaxxjk-event-store-config-consumers-and-seal-coalescing-move-file-i-o-to-an-adapter.md`, `plans/backlog-archive/p-nhbmjkc4nu-questions-answer-event-store-lock-timeout-not-busy.md`, `plans/backlog-archive/p-aq4i5usrzn-turn-metrics-runs-and-metrics-discussions-into.md`, `plans/backlog-archive/p-ljatpf2sfr-session-type-and-mailbox-wake-cannot-reach-a-head-on-claude-cli-2-1-333.md`, `plans/backlog-archive/p-s3wbwcczts-standardize-codex-for-native-driving-headless.md`, `plans/backlog-archive/p-fgnwt6jtns-herdr-send-text-into-a-composer-with-a-draft.md`, `plans/backlog-archive/p-lbjm77jek7-session-host-take-the-head-launch-steps-and-the-grant-table-apart.md` | 5 | done |

Wave 1 phases (1, 3, 5, 6, 7, 8) share no file and may run at once. Phase 2 follows phase 5: removing
the questions crate's infra dependencies changes `Cargo.lock`, which phase 2 also writes. Phase 4 follows phase 2: phase 2's fix needs observe's boundary test, inside phase 4's
`packages/observe/rust/tests/**` (lead, 2026-12-03). Phase 4 follows phase 3 (both rewrite the
case-journal readers). Phase 9 follows phase 5 (`wiring/questions.rs`). Phase 10 removes exceptions once the code no
longer needs them. Waves state only what may run together; the lead starts no more phases at once than the machine's
capacity allows (one release gate per machine). Capabilities: phases 1-10 `code:implement`, phase 11 `code:test`.

**Dependence on tier 2 (`261203-0800`).** Phases 1-8 do not depend on tier 2's footprint. They share no file with it
except `Cargo.lock` (phase 2 adds `fgos-secrets` to two crates; tier-2 phase 13 moves the addon) and
`packages/event-store/rust/tests/append_recovery.rs`, which falls under tier-2 phase 8's `packages/event-store/rust/tests/**`
glob (phase 8 adds its read-only-root test in its own file). Both are met at land. So the supervisor may admit this
plan into the second slot while tier 2 runs. Two phases are parked on tier 2, and the lead lifts each with a land that
sets its row to `ready`:
- Phase 9 shares `head-start.mjs`, `head-request.mjs`, `test/session-host/` and `head-request.v1.json` with tier-2
  phase 7. It lifts once tier-2 phase 7 has landed.
- Phase 10 shares `components.yaml`, `test/architecture.test.mjs` and the session-host spec with tier-2 phases 7 and
  13. It lifts once `261203-0800` is `done`.

Phase 11 closes the tier only after both, so tier 3 is still checked after tier 2 closes (D4).

Checked: `node scripts/plan-contract-check.mjs --plan plans/261203-0930-tier-3-event-store-observe-session-host-protocol`
and `fgos resource-check --plan plans/261203-0930-tier-3-event-store-observe-session-host-protocol`.

Prior art reused: `RecordDoor` and kind discovery (friction's move and `friction migrate --to-records`, the precedent
the eval plan cites); the query engine and `domains/coding/observe/definitions/`; `fgos-secrets` `RedactionSet`; the
`busyTickets` ticket of `session write`; `nativeDoor().sessionHost`; the 261128-0942 captures and their method for
the live captures. Missing and added: nothing beyond moving each rule to the door named in the Authority map, and one
migrate entry for the observe journals.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| capture an idle Claude 2.1.333 head and a head with a multi-line draft (phase 6) | fgos session read <head-name> | supervisor |
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

The lead asks the supervisor for the captures with `fgos supervisor raise --kind coordination-help`, naming the
argv and which screen each capture needs.

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, sandbox or global config change; phase 9 changes no head's grant, only how `head-grants.mjs` reads
the table. Phase 2 narrows what reaches storage. Phase 3's migration copies old shards into records and deletes the
old writers only after the copy is proven, so the old shards stay readable until the migration has run. Every step
reverts with its merge.

### Split

Parallel phases by file boundary, landed as one plan. The two phases that share files with running tier 2 are parked
on it rather than blocking the whole plan, so the eight independent phases can run in the second slot now. The
reverse path is a revert of each merge. Only phase 3's migration touches state outside the repository (`.fgos/observe/`),
and it copies without deleting the source.

## Owner questions

None. The rows that need the owner's pick (p-7voq66pfrn, p-ufv3u65p3s, p-6ock5utzfd, p-a6uqmeqbvs, and the
additions in the table above) stay as their own rows, and the closing report lists them with their reason and
benefit (RUL104). The p-3sy6timboa design gap goes to the secretary in the closing report.

## Risks and rollback

- **Masking changes event hashes.** New events hash their masked bytes; existing events are untouched, and promote
  passes no masking (row Done-when). Phase 2 proves replay of an existing store is unchanged.
- **A migration copies twice or misses a line.** The migration is idempotent by deterministic record id, as
  friction's is; phase 3 runs it twice in its test and keeps the old shards.
- **Pinning 2.1.333 drops 2.1.332 heads.** The fixtures are added, not replaced, while any machine still runs
  2.1.332; the vectors carry both.
- **Questions ports change behaviour.** The adapters wrap the same calls; the existing questions tests stay green
  unchanged.
- **Parked phases.** If tier 2 stalls, phases 1-8 still land; phases 9 and 10 wait, and the closing report names the
  wait. Nothing is half-done on main.
- **Rollback.** Each phase is one branch; revert its merge commits in reverse wave order.

## Outstanding questions

None
