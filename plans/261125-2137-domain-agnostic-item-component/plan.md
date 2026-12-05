---
contract: plan-v1
title: "The work item record: an item's structured facts in the Event Store behind the one `fgos backlog` door, a fast view, three-layer status, goals; frontmatter and backlog.md rendered from it"
status: ready
priority: P1
blockedBy:
  - 261205-1709-stabilize-install-and-other-projects
  - 261205-2102-component-authority-active-gate
footprint:
  - plans/261125-2137-domain-agnostic-item-component/**
  - packages/component-authority/model/**
  - packages/portfolio/**
  - packages/work-item/**
  - Cargo.toml
  - Cargo.lock
  - apps/fgos/**
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/convention/contracts/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/herdr-fgos-common/rust/src/fgos.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/**
  - src/session-host/head-grants.mjs
  - test/session-host/**
  - domains/coding/registry.yaml
  - domains/coding/compiled.json
  - domains/marketing/**
  - src/state/**
  - src/cli/command-registry.mjs
  - bin/fgos.mjs
  - test/state/**
  - test/cli/**
  - test/e2e/**
  - test/node-files-baseline.txt
  - core/skills/**
  - domains/coding/skills/**
  - core/instructions/work-item-door.md
  - core/instructions/index.yaml
  - AGENTS.md
  - .fgos/instructions/**
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - .claude/skills/**
  - scripts/plan-contract-check.mjs
  - test/scripts/**
  - plans/backlog/**
  - plans/backlog-archive/**
  - plans/**/*.md
  - docs/**
  - changelog.d/261205-work-item-record.md
  - changelog.d/261205-work-goal-and-item-verbs-retired.md
base: 6f42a18ced109fbadc7f4095721c5fd2eef1d8d0
source:
  - plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md
  - plans/discussions/ds-ubqlutna6r-domain-agnostic-item-component/DISCUSSION.md
  - p-xz3rns7o52
created: 2026-11-25
---

# The work item record

**Rewritten 2026-12-05** by order D37 of `ds-3in4yb5thk` (set A of that discussion), which replaces this plan's
earlier design (ds-ubqlutna6r: a new `portfolio` component reading files with a cache per commit). That earlier title
was "Portfolio component: one domain-agnostic owner of a project's initiatives and phases". What stands from it and
what was rewritten is in "Prior art" below. Every choice cites a D-id of `ds-3in4yb5thk` (D) or an A-id of
`ds-ubqlutna6r` (A); none is reopened.

## Outcome

One domain-agnostic record of a work item that every other part reads (D24, D34):

- its structured facts (status, stage, step, layer-c status id, `workType`, links `source`/`dependsOn`/
  `discoveredFrom`/`parent`/`mergedInto`, goal, `ceiling`, priority keys, `notBefore`, who it waits on, and the
  status of the discussions and plans it links) are events in the Event Store on the machine's own ref, written only
  through the existing Rust `fgos backlog` door, grown with `set`, `link`, `show`, `query` and `import` (D27, D28);
- a per-machine view, rebuilt from zero by replay, answers `fgos backlog query` (ready list, dependency order,
  what-if, stale-blocked, top-unblock, goal scope) in at most 100 ms, using `fgos-graph` for graph work (D26);
- the door stores and checks the three-layer status design, its transition table and the root stage list
  (D9-D20, D35), with the layer b/c lists read from the compiled domain registry (D36);
- item frontmatter and `plans/backlog.md` are renders of the store that reach main only at checkpoint lands; a hand
  edit of frontmatter is imported at land with its writer, an invalid one refused, a both-sides change asked once
  (D27 (3), criterion 11);
- goals are items of `workType: goal` with an owner-ordered list, `reviewed` date and active flag (D5, criterion 12);
- the core is Rust; Work's Node item store and status machine stop being any item's authority (D36, criterion 8a);
- the `work-state` component row is renamed `work-item`, alias `work-state` and its decision kind kept (D34).

## Acceptance criteria

Numbers follow the discussion's exit block (3, 4, 5 moved to sets B and C).

1. `[core]` An item's structured facts are written only through `fgos backlog` as store events; the view rebuilds
   from zero by replay: `cargo test -p fgos-work-item fold_replay` and `apps/fgos/tests/backlog_door.rs`
   `view_rebuilds_from_replay` pass (phases 5, 8).
2. `[core]` Frontmatter and `plans/backlog.md` are rendered from the store; at land a valid hand edit of frontmatter
   is imported with its writer, an invalid one refused, a field changed on both sides since the last render raises
   one owner question: `cargo test -p fgos-supervision --test land reverse_load` (phase 9).
6. `[core]` Ready list, dependency order, what-if and stale-blocked each answer through `fgos backlog query` in at
   most 100 ms end to end (median of 10 warm runs, CLI start included), with only the rows asked for, over the
   portfolio at measurement time: `reports/query-bench.md`, written by phase 16 from a timed loop whose exact
   command it records (phases 6, 8, 16).
7. `[core]` The status design (§6 "Thiết kế status", D9-D20) and its transition table (D35) are what the record
   stores, checks at the door and renders: `cargo test -p fgos-work-item transitions` covers every row of §6 3.9 and
   one refusal per missing edge; `docs/platform/work-state/spec.md` states the three-layer model (phases 5, 15).
8a. `[core]` Work's item store and status machine (`src/state/store.mjs`, `src/state/status-fsm.mjs`) are no item's
   authority: no portfolio or head flow writes them, `fgos goal set|show` and the Work goal tiers are gone, the
   `work-state` row is renamed `work-item` with its meaning narrowed to the record, each retired test names its new
   owner or the removed behaviour, and `changelog.d/261205-work-goal-and-item-verbs-retired.md` names the retired
   verbs. Deleting the frozen store files falls to whichever of sets A, B, C finishes last (row 51), because
   `runner/loop.mjs` and `frontier.mjs` (sets B, C) and the gateway's MCP bindings (row 54) still read it
   (phases 1, 10).
9. `[debt-ok]` The door's JSON schema (`packages/work-item/contracts/backlog-door.v1.json`) and a guide block for
   other agents' AGENTS.md (`core/instructions/work-item-door.md`) exist and match `fgos backlog --help --json`
   (phase 12).
10. `[debt-ok]` The 298 open frozen Work items are imported as `parked`, tagged with origin and old `tsk-` id, and
   agent-triaged; the uncertain ones reach the owner as one list: `reports/frozen-work-triage.md` and its `q-` id
   (phase 13).
11. `[core]` A fact write through `fgos backlog` makes no commit on main; another session on the machine sees it on
   its next query; frontmatter and `plans/backlog.md` reach main only at a checkpoint render:
   `apps/fgos/tests/backlog_door.rs` `fact_write_makes_no_commit` and `second_session_sees_write` (phases 8, 9).
12. `[core]` Goals: a goal is an item of `workType: goal`; the owner-ordered goal list with `reviewed` date and
   active flag is stored and queried through the same door and view: `apps/fgos/tests/backlog_door.rs`
   `goal_list_round_trip` (phases 5, 6, 8).
13. `[core]` `npm test` and `cargo test --workspace` are green on the integrated tree, and
   `fgos release check --worktree <path>` passes (phase 16).

## Non-goals

- Set B (`ds-mjoeii6rtx-workflow-chaining`): the `workflowFor` seam, artifacts in and out, the seam's `ceiling`
  check, the engine cutover, the step machine, `runner/loop.mjs`, `operation-choice.mjs`, the four pools.
- Set C (`ds-ipvis4jkpc-work-pull`): which items are pulled and how many, the key chain, `frontier.mjs`,
  `priority-formula.mjs`, `rankImpact`, passing `ceiling` to a run.
- The gateway's MCP surface (row 54); its four Work bindings are rebound by the gateway's own owner (host step).
- Deleting the frozen Work store files (last of A, B, C).
- Renaming Work's own `kind` field to `workType` (ds-que32ftgg6, D11); the record uses `workType` from the start.
- Boards, a numeric priority score, prose in the store.
- Moving `docs/platform/work-state/` to a new path: the alias `work-state` stays, so the spec keeps its path.

## Prior art

- **Reused.** The Rust `fgos backlog add` door (`apps/fgos/src/wiring/portfolio.rs`: parse, check, mint, near
  duplicate, index generation) grows; it is not replaced (D27, L10). The question store
  (`packages/questions/rust/`: one Event Store stream behind a port, per-machine view in `.fgos/cache/`) is the
  pattern the record follows. `fgos-graph` (`packages/graph/rust/`) computes cycles, layers and critical path (D26 (a)).
  The land door's `BacklogPort` (`packages/supervision/rust/src/land.rs`) already regenerates `plans/backlog.md`
  and marks cited items done when a plan turns done; the checkpoint render and reverse load ride on it. Work's
  `TRANSITIONS` (`src/state/status-fsm.mjs`) is the source of the §6 3.9 table (D35). The portfolio contracts v1
  (`packages/portfolio/contracts/`) are the base of v2.
- **Stands from ds-ubqlutna6r** (row 49): A4 (the decider records the fact; stage derived, never hand-written),
  A5 (a)-(c), (f), A6 (identity, base version, idempotency key, reason codes, per-item version and change feed, now
  the event sequence), A8 fields with `workType`, the phase-size warning (old phase 2).
- **Rewritten.** Old phase 1 (declare `portfolio`) → phase 1 renames `work-state` to `work-item` (D34). Old phase 4
  (one file reader, cache per commit) → phases 5, 6, 8 (store, view, queries, D24/D28). Old phases 5 and 8 (door,
  request port) → phases 5, 8 on the grown `fgos backlog` (D27). Old phase 6 → the read side of phases 6 and 8; the
  board definition is dropped (row 23). Old phase 9 (move to `plans/initiatives/`) → phase 14, only closed items
  move (D32). Old phase 10 → phase 15 (D24-D36).
- **Moved out.** Old phase 3 (workflow caller reference) → set B. The deletion of
  `packages/supervision/rust/src/portfolio.rs` (old phase 4): it reads plans, which stay files, so it is not this
  plan's.
- **Missing before this plan.** No verb sets, links or queries an item; no row carries a dependency (row 50); no
  layer b/c; `paused`, `delivered`-with-stages and the root stage list exist nowhere in code.

## Decisions taken in planning (inside the approved frame, reported)

- **Source rows.** D37 named `p-2qle2tjflb` beside this plan's sources; that row (the HARDEN-next-round discussion) is
  already `done` (its done-when was a settled discussion), so it is no longer cited in `source`; this plan owes it
  nothing.

- **View shape.** A per-machine JSON view at `.fgos/cache/work-items.json` with the last folded event sequence; a
  query folds only the tail past that sequence. Rejected: SQLite (a new dependency for under a thousand rows) and a
  full replay per query (the cause of `fgos questions`' 7 s, row 50). Proof point at validation: phase 6's bench.
- **Render timing.** D27 (2) said each write re-renders frontmatter; criterion 11 (owner, later) forbids a commit
  on main per write, and writes-to-main forbids leaving the main checkout dirty. So a write updates only the store
  and view; frontmatter and `plans/backlog.md` are rendered into the commit of the next land that touches the
  portfolio (the checkpoint), never into the main working tree between lands.
- **`add` still lands its file.** `add` writes prose (Why, Done when), whose truth is markdown (D24), so it keeps
  landing the new file; its facts go to the store as one event.
- **Artifact status facts.** Discussion and plan status (D27 (1)) enter the store as facts imported at land from
  the files their owners land; the files stay where those artifacts are authored, so admission and wake flows do not
  change.
- **Layer b of coding.** Today's row statuses become the coding domain's layer-b names: `proposed` and `parked` →
  `backlog`, `in-flight` → `todo`, `done` → `done`, `dropped` → `wontfix`. D25's "imported as `parked`" is layer-b
  `parked` over layer-a `backlog` with the park reason as a fact. This is mapping data in the registry, changed by
  editing the registry.
- **Goals through the one door.** `fgos goal set|show` is retired; the goal list is written with
  `fgos backlog set <goal-id> --goal-rank <n> --reviewed <date> --active|--inactive` and read with
  `fgos backlog query goals` (L10, no second door).
- **Archive folder.** Closed items move to `plans/backlog-archive/` (D32 left the name to the plan).
- **Crate.** The pure domain lives in a new crate `packages/work-item/rust` (`fgos-work-item`) under the renamed
  row; the composition root stays `apps/fgos`. `packages/work-state/rust` serves the frozen store's reads and leaves
  with it. `domain-registry-loader` stays in Node; the door reads `domains/<domain>/compiled.json` (D36 leaves this
  to the plan).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| the work item record (facts, store events, view, door checks) as the renamed component | work-state | renamed `work-item`, alias `work-state` and decision kind kept (D34); no new component. overlaps Work's item store: survivor: work-item; retired: item authority of `src/state/store.mjs`, `src/state/status-fsm.mjs` (files deleted by the last of sets A, B, C) |
| the crate `fgos-work-item` (`packages/work-item/rust`) | work-state | a path added to the renamed row |
| record contracts v2 (vocabulary, item schema, event payloads, transition table) | portfolio/portfolio-vocabulary.v1 | overlaps v1: survivor: portfolio/portfolio-vocabulary.v1 moved to `packages/work-item/contracts/` as v2; retired: `packages/portfolio/contracts/portfolio-vocabulary.v1.json` |
| item file schema v2 (rendered fields marked store-owned) | portfolio/backlog-item.schema.v1 | overlaps v1: survivor: portfolio/backlog-item.schema.v1 as v2; retired: `packages/portfolio/contracts/backlog-item.schema.v1.json` |
| `fgos backlog set/link/show/query/import` | write-door | the existing `fgos backlog` door grows (D27); no second door |
| the record's events and per-machine view on the machine ref | event-store | a new stream of the existing store (D28), same as the question store |
| the status-aware queries (ready, stale-blocked, top-unblock, what-if, goal scope) | graph | `fgos-graph` computes the graph part (D26 (b)). overlaps `src/state/graph-metrics.mjs`: survivor: graph; retired: Work's goal-scoped wrappers in `src/state/graph-metrics.mjs` |
| layer b/c lists and the c→b mapping in the domain registry | domain-registry/definition-load | in `domain-registry-loader` (row 43, §6 definitions); `statusLabels` retired with every caller (§6 3.8) |
| checkpoint render and reverse load at land | write-a-yaml-frontmatter-fence | the land door's existing `BacklogPort` carries it |
| the door's JSON schema and guide block | write-door | criterion 9 |
| the phase-size warning | supervision/plan-vocabulary.v1 | a warning, never a refusal (A8) |
| the superseding decision record for D-ADR0082 §1, §6 (structured facts) | work-state | narrative in the area spec's decision history; id minted in phase 15 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Rename the work-state row to work-item](phase-01-rename-authority-row.md) | - | packages/component-authority/model/components.yaml, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/component-boundary.md | 1 | ready |
| 2 | [Phase-size warning in the plan contract](phase-02-phase-size-warning.md) | - | core/skills/_shared/plan-contract.md, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/** | 1 | ready |
| 3 | [Layer b/c in the domain registry; statusLabels retired](phase-03-registry-status-layers.md) | - | domains/coding/registry.yaml, domains/coding/compiled.json, domains/marketing/**, src/state/domain-registry.mjs, src/state/store.mjs, src/state/frontier.mjs, src/state/work.mjs, packages/herdr-fgos-common/rust/src/fgos.rs, test/state/domain-registry.test.mjs, test/state/status-category.test.mjs, test/e2e/fixture-marketing-domain.test.mjs | 1 | ready |
| 4 | [Record contracts v2](phase-04-record-contracts.md) | 1, 3 | packages/work-item/contracts/**, packages/portfolio/**, packages/component-authority/model/contracts.yaml | 2 | ready |
| 5 | [Core crate: facts, transitions, stages, mapping, checks, fold](phase-05-core-crate.md) | 4 | packages/work-item/rust/src/lib.rs, packages/work-item/rust/src/model/**, packages/work-item/rust/Cargo.toml, packages/work-item/rust/tests/model/**, Cargo.toml, Cargo.lock | 3 | ready |
| 6 | [Queries over the view](phase-06-queries.md) | 5 | packages/work-item/rust/src/query/**, packages/work-item/rust/tests/query/**, packages/work-item/rust/benches/** | 4 | ready |
| 7 | [Render and reverse-load diff](phase-07-render-and-diff.md) | 5 | packages/work-item/rust/src/render/**, packages/work-item/rust/tests/render/** | 4 | ready |
| 8 | [The grown fgos backlog door](phase-08-backlog-door.md) | 6, 7 | apps/fgos/**, packages/host-runtime/contracts/command-manifest.json | 5 | ready |
| 9 | [Checkpoint render and reverse load at land](phase-09-land-render-and-reverse-load.md) | 8 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, packages/convention/contracts/** | 6 | ready |
| 10 | [Retire Work's item authority and goal verbs](phase-10-retire-work-authority.md) | 8 | src/state/**, src/cli/command-registry.mjs, bin/fgos.mjs, test/state/**, test/cli/**, test/e2e/**, test/node-files-baseline.txt, core/skills/_shared/owner-communication.md, changelog.d/261205-work-goal-and-item-verbs-retired.md | 6 | ready |
| 11 | [Heads record their own facts](phase-11-holders-record-facts.md) | 8 | core/skills/fgos-secretary/**, core/skills/fgos-supervisor/**, core/skills/fgos-shaping/**, core/skills/fgos-lead/**, domains/coding/skills/**, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/**, src/session-host/head-grants.mjs, test/session-host/**, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/** | 6 | ready |
| 12 | [Integration kit: schema and guide block](phase-12-integration-kit.md) | 8 | packages/work-item/contracts/backlog-door.v1.json, core/instructions/work-item-door.md, core/instructions/index.yaml, AGENTS.md, .fgos/instructions/** | 6 | ready |
| 13 | [Initial load and the 298 frozen items](phase-13-initial-load-and-frozen-import.md) | 9, 10 | plans/backlog/**, plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md | 7 | ready |
| 14 | [Closed items move to the archive](phase-14-closed-items-archive.md) | 13 | plans/backlog/**, plans/backlog-archive/**, plans/**/*.md, docs/** | 8 | ready |
| 15 | [Spec, decision record, changelog](phase-15-docs-and-decision.md) | 9, 10 | docs/platform/work-state/**, docs/platform/system-overview/spec.md, docs/decisions/index.md, docs/reading-map.md, changelog.d/261205-work-item-record.md | 7 | ready |
| 16 | [Integration](phase-16-integration.md) | 11, 12, 14, 15 | plans/261125-2137-domain-agnostic-item-component/reports/** | 9 | ready |

Phase 11's grants were answered by the owner on q-2ce655f3sc (2026-12-05: A, grant at head level); no phase waits
on an owner answer except phase 15's mint (Host steps).

Layering: the contracts (4) land before the crate (5); the crate's pure modules (5, 6, 7) land before the door that
wires them (8); the door before its land hook (9), the retirements (10), the heads (11) and the kit (12); the
imports (13) need the door and the land hook; the archive move (14) runs after the import, alone with `docs/**` in
its wave; the spec (15) runs beside the import and before the archive move.

Hot files: `Cargo.toml`/`Cargo.lock` only phase 5. `packages/host-runtime/contracts/command-manifest.json` phase 8
only (phase 10 removes `goal` from the Node registry, whose manifest row the host regenerates; if it needs a manifest
edit the phase records it and does it, being alone on that file in wave 6). Generated skill renders: phases 2
(wave 1) and 11 (wave 6) only; phase 10 edits `core/skills/_shared/owner-communication.md` and therefore must not
run `build:skills` in wave 6 — it leaves the render to phase 11, or, if phase 11 is still parked, phase 16 runs
`npm run build:skills` once on the integrated tree. `apps/fgos/**`: phase 8 (wave 5) and phase 9 (wave 6, two
files only). `src/state/**`: phase 3 (wave 1) and phase 10 (wave 6). `docs/**`: phase 1 (three files, wave 1),
phase 15 (wave 7), phase 14 (wave 8). `plans/backlog/**`: phases 13 (wave 7), 14 (wave 8).

Plan-contract reading: required keys and sections are present; every phase sits in a later wave than its
dependencies; no two phases in one wave share a footprint (`node scripts/plan-contract-check.mjs --plan` and
`fgos resource-check --plan`, results in `reports/plan-checks.md`).

**Capabilities.** Every phase is `code:implement` except phase 13 (triage needs judgment over item text:
`code:implement` for the import, then the triage list as its own step), and phase 16 (`code:test`). No executor,
provider or model is named.

**Impact analysis.** `fgos dispatch decide --for impact-analysis` answered `in-process` (GitNexus present, not
stale) on 2026-12-05. Each phase that edits an existing symbol runs `impact` upstream on it first and records the
blast radius in its report; `apps/fgos/src/wiring/portfolio.rs` (2042 lines) and `bin/fgos.mjs` get an `rg`
cross-check, since a large file can index with no symbols.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| mint the superseding decision number (phase 15) | fgos identity mint d-adr --json | lead |
| tell the gateway's owner to rebind `list_work`, `submit_work`, `get_work`, `move_work` to `fgos backlog` (phase 10) | fgos supervisor raise --kind coordination-help --input <file> | lead |
| ask the owner the uncertain-items list of the frozen triage (phase 13) | fgos questions ask --input <file> | lead |
| full gate on the integrated tree (phase 16) | fgos release check --worktree <path> | lead |

`fgos can-i identity mint d-adr` answers `ask` for every head today (no row): at phase 15 the lead's call files one
owner question carrying the argv, and only phase 15 waits on it. Every other argv answers `allow` for `lead`.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| new head grants: allow `fgos backlog set/link/import` and read rows `show/query` in `head-permissions.v1.json` (phase 11) | q-2ce655f3sc (answered 2026-12-05: A, grant at head level) |

Not beyond the rule, with the reverse path: the store writes of phases 8 and 13 are events on the machine ref
`refs/fgos/events/<machine>` (D28); the reverse path is a compensating event per item, or retiring the
`work-item` stream name so the view rebuilds empty, and the files on main are untouched until a checkpoint land,
which `git revert` undoes. The archive move (phase 14) is one commit, reverted whole.

### Split
Parallel by layer and module: contracts, crate modules and the registry run side by side, the door is one serial
step, and the consumers (land hook, retirements, heads, kit) run side by side after it; no staged compatibility
releases, because nothing outside forgent reads the frozen store (row 7) and every step has a git or event reverse path.

## Owner questions

- q-2ce655f3sc (answered 2026-12-05 by the owner via the secretary): A, grant `backlog set|link|import` allow and
  `backlog show|query` read at the `head` level. Phase 11 carries it.

## Risks and rollback

| Risk | Level | Proof point carried to validation |
|---|---|---|
| An Event Store read is slow (the question store's list takes ~7 s, row 50), so a query misses 100 ms | high | phase 6's bench over a synthetic 1000-item view and phase 8's tail-fold test; if a cold fold of today's portfolio exceeds 100 ms, the view's cursor design is the fix, measured, never a looser target |
| Two machines write the same item; the base version refuses one, but the view on each machine lags until event-store sync | medium | phase 8 test: two writers, one stale base version refused with `stale-base-version`; cross-machine order is the Event Store's sync (no new mechanism) |
| Reverse load misreads a render it made as a hand edit | medium | phase 7 round-trip test (render → parse → diff is empty) over every existing row on main |
| Removing `statusLabels` breaks a Work reader still in use | medium | phase 3 moves every caller in one change (§6 3.8) and runs `npm test` |
| Retiring `fgos goal` or a Work verb breaks the gateway's MCP bindings | medium | phase 10 retires no verb the gateway binds; it lists them in its report and raises the rebind (host step) |
| The archive move leaves a broken link | low | phase 14 runs a link check over `plans/` and `docs/` before and after; zero new broken links |

Rollback: each phase lands as its own commit set; `git revert` in reverse wave order. Store events are compensated
by later events or by retiring the stream (see Unattended run). Nothing outside the repository and the machine's
event ref changes.

## Outstanding questions

None
