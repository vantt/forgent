---
contract: plan-v1
title: "Backlog understands meaning: typed relation edges with a proposed state, one closure in fgos-graph, related rows at add, measured candidate search"
status: draft
priority: P2
blockedBy: []
base: a07bdb62228fd801cbca5d2773b578d62751b7f3
footprint:
  - plans/261220-1731-backlog-meaning-graph/**
  - packages/graph/rust/**
  - packages/graph/contracts/graph.v1.json
  - docs/platform/graph/spec.md
  - packages/work-item/rust/**
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/work-item/contracts/work-item-refusals.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - apps/fgos/src/wiring/backlog_door.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/tests/backlog_door.rs
  - packages/semantic-search/spaces.v1.json
  - packages/semantic-search/rust/**
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/tests/store.rs
  - docs/platform/semantic-search/spec.md
  - core/skills/fgos-lead/SKILL.md
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/**
  - plugins/fgOS/skills/**
  - docs/platform/work-state/spec.md
  - changelog.d/**
source:
  - plans/discussions/ds-h3mryszto4-backlog-meaning-graph/DISCUSSION.md
  - p-ma642qgxb6
keepOpen:
  - p-ma642qgxb6
created: 2026-12-20
---

# Backlog understands meaning: typed edges, one closure, related rows at add

Written from the settled discussion `ds-h3mryszto4` (D1-D5, settled 2026-12-20, round 6). Bound row `p-ma642qgxb6`.
Every design choice cites the decision it follows; none is reopened. Part 2 of three: part 1 (`ds-paus4buons`, plan
`261220-1727-goal-chain-themes-and-goals`) runs beside it and is not waited on; part 3 (`ds-sknrxghtdg`) reads the
graph this plan makes correct.

Mode: high-risk (a door contract changes, `ready` changes meaning for one new edge kind, and an event shape grows).

Facts checked on main at `a07bdb6222`:

- `packages/graph/contracts/graph.v1.json` already knows four edge kinds (`depends-on`, `parent-child`, `waits-for`
  ordering; `related` grouping only) and one query, `cycle_through(id)`. It has no closure query and no transitive
  reduction.
- The work-item record holds only `source`, `dependsOn`, `discoveredFrom`, `parent`, `mergedInto`
  (`Links` in `packages/work-item/rust/src/model/event.rs`). `backlog link` takes exactly those flags plus `--remove`
  (`packages/work-item/contracts/backlog-door.v1.json`).
- The "does this edge close a cycle" check before a write already exists: `check_relation` in
  `packages/work-item/rust/src/model/checks.rs` builds the edges, adds the new one and asks `cycle_through`. It builds
  its own edge list; `query/order.rs` builds another; `query/unblock.rs` (`top_unblock`, `goal_scope`) walks a third,
  hand-written closure over `dependsOn` only; `query/ready.rs` reads `dependsOn` only. Four readers, three edge sets.
- The add-time near-duplicate search is `nearest_rows` of `packages/agent-context-engine/rust/src/store.rs`, reached
  from `add_env` in `apps/fgos/src/wiring/backlog_host.rs` (refuse from 0.956, advise from 0.91; measure:
  `plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md`, harness in
  `reports/advice-floor/` of that plan).
- `fgos dispatch decide --for judge` answers `unavailable` (`configured: false`): a judging step runs inline.

Prior art (before-touching-code): the `work-graph-intelligence` plan (`033ec6acbb`..`84a71355a5`, 2026-07) made the
one write door's cycle guard and the `discoveredFrom` provenance, reported by the runner through the report-not-write
channel (`b30adcad8b`). That channel is the pattern reused here for "the machine proposes, never writes a blocking
edge". The computed priority formula (`priority-formula.mjs`, tsk-4y5) and `graphMetrics` were deleted in
`ff458fddbb` (2026-12-16) with no successor; its lesson (an input absent on 98.8% of rows ranks nothing) is why phase 03
measures each signal's coverage before any ranking reads it. No earlier `relatesTo`, `waitsFor` or proposed-edge field
existed in the work-item record (`git log -S'relatesTo'` finds only checkpoint renders).

Design, by decision:

1. **One store, two readings (D1).** Every edge, proposed ones included, is an event of the work-item record. The
   graph crate computes every deterministic answer. The embedding search only finds candidates; it indexes no edge and
   keeps no graph copy. pkm's `related` graph walk is not opened by this plan unless phase 03 measures it clearly
   better than plain vector search (then it is a follow-up row, not this plan).
2. **fgos-graph grows where it should (D2).** Two new contract queries, `closure` (ancestors or descendants over the
   ordering kinds, with a per-node count) and `redundant_edges` (edges implied by a longer path: the transitive
   reduction's complement). The pre-write cycle check already exists as `cycle_through`; it survives, and the work-item
   side stops building edges in four places: one `model::edges` builder feeds the check, `order`, `ready`,
   `top_unblock` and `goal_scope`, and the hand-written walk in `unblock.rs` is deleted (L10).
3. **Typed edges with a proposed state (D5).** New relation kinds on `backlog link`: `--waits-for` (orders),
   `--related` (never orders), `--supersedes` (never orders; the newer row names the older). A duplicate is a
   proposed `--merged-into`, not a new kind (point 10: no synonym of `mergedInto`). Any relation may be written with
   `--proposed --evidence <one line>`; a proposed edge carries its evidence and the digest of both rows' text and
   changes nothing in `ready`, `order` or `top-unblock`. `--accept` turns a proposed edge into a held one; `--remove`
   drops either. `backlog show` marks a proposed edge `stale` when either row's text digest changed since.
4. **Lazy review (D3).** No queue and no owner step. `backlog show` and the claim answer list the row's proposed
   edges; the supervisor at admit and the lead at claim keep (`--accept`) or drop (`--remove`) them, written in their
   skills. Edges people or agents write by hand stay effective at once, as today.
5. **Thrifty judging (D4).** Deterministic signals first (`backlog query suggest`): ids named in the text, directed
   phrases ("waits for p-…", "after p-…", "replaces p-…"), shared footprint paths, siblings of one parent with no order
   between them. Then the embedding search's top-k. A new row gets no judge of its own: `backlog add` answers related
   rows with a one-line reason and the adding agent decides edges. One inline judging pass over existing rows, cached
   by the pair digest, runs only if phase 03 shows implicit dependencies are not rare; otherwise it is dropped.
6. **The machine writes only `related` on its own (D5).** Everything blocking the machine finds is written
   `--proposed`.

## Outcome

The backlog has a correct, sufficiently complete edge graph: `ready` never offers a row that a held edge blocks,
`top-unblock` counts what finishing a row really frees over every ordering kind, each edge says why it exists, and the
machine finds candidate edges while a person or agent who takes the row confirms the blocking ones. The value order of
`ds-sknrxghtdg` can then read this graph.

## Acceptance criteria

1. [core] `packages/graph/contracts/graph.v1.json` declares `closure` and `redundant_edges` beside `cycle_through`;
   `cargo test -p fgos-graph` proves each on fixed graphs, and `top_unblock` and `goal_scope` in
   `packages/work-item/rust/src/query/unblock.rs` call them with no walk of their own
   (`rg -n "stack.pop" packages/work-item/rust/src/query/unblock.rs` finds nothing).
2. [core] `fgos backlog query top-unblock` gives the same picks as before on a graph with only `dependsOn`, and counts
   `waits-for` and `parent` edges when present (fixed test in `packages/work-item/rust/tests/query/unblock.rs`).
3. [core] `backlog link` accepts `--waits-for`, `--related`, `--supersedes`, `--proposed`, `--evidence`, `--accept`,
   recorded in `packages/work-item/contracts/backlog-door.v1.json`; a proposed `--depends-on` or `--waits-for` leaves
   `query ready` unchanged until `--accept` (test in `packages/work-item/rust/tests/query/ready.rs` and one wiring proof
   in `apps/fgos/tests/backlog_door.rs`).
4. [core] No code path writes a blocking edge without `--proposed` on the machine's behalf: `backlog add` and
   `backlog query suggest` write no edge (wiring proof), and the sweep of phase 08 writes ordering edges only with
   `--proposed` (its runbook in `core/skills/fgos-supervisor/SKILL.md` and the sweep report).
5. [core] Report `reports/measure-candidates.md` in this plan has recall@1/3/5/10 of declared `dependsOn` edges among
   the embedding search's neighbours, the implicit-dependency rate on a labelled sample, pkm `related` against plain
   vector search, and each deterministic signal's coverage and precision.
6. [core] `fgos backlog add` answers `related`: at most three rows, each with a one-line reason (wiring proof in
   `apps/fgos/tests/backlog_door.rs`).
7. [core] `fgos backlog query health` prints the graph quality numbers (rows with no edge, `ready` rows with an open
   neighbour, proposed edges waiting, stale proposed edges, redundant edges); the baseline is in
   `reports/measure-candidates.md`.
8. [core][live-proof: supervisor] After the release carrying this plan, the sweep (Host steps) has run and
   `fgos backlog query health` read again is recorded beside the baseline in `reports/sweep-261220.md`.
9. [debt-ok] `backlog add` also answers `suggestedArea` for a row with no area, from the `authority` space, when the
   area vocabulary maps to component ids (phase 06 checks; otherwise named debt).
10. [debt-ok] A wide corpus space (closed rows and plans) for cause-level duplicates and "already done" checks, added
    only if phase 03 shows the open-row space misses them; otherwise named debt with the measurement as evidence.

## Non-goals

- The value model and the next-work order (`ds-sknrxghtdg`); goals, strategic themes, attaching rows to goals
  (`ds-paus4buons`, plan `261220-1727-goal-chain-themes-and-goals`).
- A graph copy in pkm, pkm indexing edges, or opening pkm's graph tools (D1); the owner reviewing edges (D3).
- Any change to `parent` in `ready` (a parent still is not held by its children in `ready`); a judging executor or a
  pinned model (capability routing).
- Splitting or merging rows automatically (use case 15 reports candidates only, in phase 09's numbers).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `closure` and `redundant_edges` queries of the graph contract | graph | extends `graph.v1.json` queries; survivor: graph cycle_through (pre-write cycle check is reused, not rebuilt) |
| One ordering-edge builder for the work-item view | work-item | survivor: model::edges; retired: the edge lists in model/checks.rs, query/order.rs and the walk in query/unblock.rs |
| Relation kinds `waitsFor`, `related`, `supersedes`; proposed state, evidence, pair digest, `--accept` | work-item/backlog-door.v1 | extends `backlog link`; no new verb; a duplicate is a proposed `mergedInto` (no synonym kind) |
| `backlog query suggest` (deterministic edge candidates) | work-item | a read query beside `what-if`; writes nothing |
| `related` in the `backlog add` answer | work-item | reuses `nearest_rows` hits already computed by the add search plus `suggest`; survivor: add_env near search |
| `backlog query health` | work-item | a read query; numbers come from the graph crate's answers |
| Wide corpus space (conditional) | semantic-search-spaces | a new space entry in `spaces.v1.json` only if phase 03 justifies it; no mixing corpora in one index |
| Lazy review at admit and claim, sweep runbook | supervision | prose in the supervisor and lead skills; no new verb |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 01 | [Graph closure and redundant edges](phase-01-graph-closure.md) | - | packages/graph/rust/**, packages/graph/contracts/graph.v1.json, docs/platform/graph/spec.md | draft |
| 02 | [Typed edges with a proposed state](phase-02-typed-edges-proposed-state.md) | - | packages/work-item/rust/src/model/**, packages/work-item/rust/src/query/ready.rs, packages/work-item/rust/src/query/order.rs, packages/work-item/rust/tests/model/**, packages/work-item/rust/tests/query/ready.rs, packages/work-item/rust/src/render/**, packages/work-item/contracts/backlog-door.v1.json, packages/work-item/contracts/work-item-refusals.v1.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/tests/backlog_door.rs | draft |
| 03 | [Measure candidates and signals](phase-03-measure-candidates.md) | - | plans/261220-1731-backlog-meaning-graph/reports/measure-candidates.md, plans/261220-1731-backlog-meaning-graph/reports/measure/** | draft |
| 04 | [top-unblock and goal scope over the graph closure](phase-04-unblock-over-closure.md) | 01, 02 | packages/work-item/rust/src/query/unblock.rs, packages/work-item/rust/tests/query/unblock.rs, packages/work-item/rust/benches/query.rs | draft |
| 05 | [Deterministic edge suggestions](phase-05-suggest-query.md) | 02 | packages/work-item/rust/src/query/suggest.rs, packages/work-item/rust/src/query/mod.rs, packages/work-item/rust/tests/query/suggest.rs, packages/work-item/rust/tests/query/main.rs, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs | draft |
| 06 | [Related rows at add](phase-06-related-at-add.md) | 05 | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_door.rs, packages/work-item/contracts/backlog-door.v1.json, apps/fgos/tests/backlog_door.rs | draft |
| 07 | [Wide corpus space, if measured worth it](phase-07-wide-space.md) | 03 | packages/semantic-search/spaces.v1.json, packages/semantic-search/rust/**, packages/agent-context-engine/rust/src/store.rs, packages/agent-context-engine/rust/tests/store.rs, docs/platform/semantic-search/spec.md, plans/261220-1731-backlog-meaning-graph/reports/measure-wide-space.md | draft |
| 08 | [Lazy review and sweep runbook](phase-08-lazy-review-and-sweep.md) | 03, 05 | core/skills/fgos-lead/SKILL.md, core/skills/fgos-supervisor/SKILL.md, .agents/skills/**, plugins/fgOS/skills/**, plans/261220-1731-backlog-meaning-graph/reports/sweep-runbook.md | draft |
| 09 | [Graph health query](phase-09-health-query.md) | 04, 06 | packages/work-item/rust/src/query/health.rs, packages/work-item/rust/src/query/mod.rs, packages/work-item/rust/tests/query/health.rs, packages/work-item/rust/tests/query/main.rs, packages/work-item/contracts/backlog-door.v1.json, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/tests/backlog_door.rs | draft |
| 10 | [Integration: spec, changelog, combined gate](phase-10-integration.md) | 01, 02, 03, 04, 05, 06, 07, 08, 09 | docs/platform/work-state/spec.md, changelog.d/261220-1731-backlog-typed-edges.md, plans/261220-1731-backlog-meaning-graph/reports/integration.md | draft |

Waves come from `fgos resource-check --plan`: 01, 02 and 03 start at once (disjoint footprints); 04, 05 and 07 follow;
06 and 08 next; 09; then 10. The hot door files (`backlog-door.v1.json`, routes, manifest, `backlog_door.rs`,
`apps/fgos/tests/backlog_door.rs`) are written by 02, 05, 06 and 09 in that dependency chain, one writer per wave.
Capabilities: 01, 02, 04, 05, 06, 07, 09 `code:implement`; 03 and 08 `docs:write`; 10 `code:test`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land --branch backlog-meaning-graph/plan | lead |
| sweep over open rows after the release (criterion 8): candidates | fgos backlog query suggest | supervisor |
| sweep: write the machine's edges, `related` held, blocking ones proposed | fgos backlog link <row> --related <id> --evidence <line> / fgos backlog link <row> --depends-on <id> --proposed --evidence <line> | supervisor |
| sweep: numbers after | fgos backlog query health | supervisor |

The sweep runs only after a release carrying phases 02, 05 and 09 is activated; it follows
`reports/sweep-runbook.md` (phase 08) and writes only through the link door, so each edge is undone by
`fgos backlog link <row> --remove ...`.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Parallel by file boundary: the graph crate, the work-item edge model and the measurement start together; the door
files go through one dependency chain; one land at the end. No staged release: the event shape grows only by optional
fields an old reader ignores, and the whole change is undone by reverting the one land commit.

## Owner questions

None. D1-D5 settle every choice; the two conditional parts (the wide space, the one judging pass) are decided by
phase 03's numbers under D4 and the hand-off's open points 3, 4 and 7, with the rule written in phases 07 and 08.

## Outstanding questions

None

## Risks and rollback

- **`ready` changes for `waits-for`.** A held `waits-for` edge now blocks `ready` like `dependsOn`; no such edge
  exists today, so `ready` on the current store is unchanged. Proof point at validating: `query ready` on a copy of
  today's store before and after phase 02 gives the same ids.
- **Event shape grows.** New optional fields on `Links` (serde default); an old release ignores them, so a proposed
  edge written later is invisible to it, which is the safe side (it blocks nothing). Proof point: the fold replay test
  in `packages/work-item/rust/tests/model`.
- **`top_unblock` picks change** where `parent` edges exist (a parent now counts as freed by its children). `pull_order`
  in `packages/supervision` reads it; its owning test must stay green, and any changed pick is named in phase 04's
  report. Proof point at validating: `cargo test -p fgos-supervision pull_order`.
- **Overlap with plan `261220-1727-goal-chain-themes-and-goals`** on `packages/work-item/rust/**`, the door contract
  and `backlog_door.rs`: advice from the referee, met at land; neither waits for the other (the discussion's split).
- **Noise from suggestions.** Phase 03 measures precision per signal; a signal below the bar phase 05 states is not
  shipped.
- Rollback: revert the plan branch's land commit. Sweep edges in the store are removed with
  `fgos backlog link <row> --remove --<kind> <id>`; the sweep report lists each one.
