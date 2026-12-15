---
contract: plan-v1
title: "The work item record: an item's structured facts in the Event Store behind the one `fgos backlog` door, a fast view, three-layer status, goals; frontmatter and backlog.md rendered from it"
status: done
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
  - packages/supervision/rust/src/pending.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/supervision/rust/tests/wake.rs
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
  - core/instructions/writes-to-main.md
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
  - src/workflow/definition.mjs
  - domains/coding/workflows/feature.yaml
  - domains/coding/workflows/bugfix.yaml
  - test/workflow/definition.test.mjs
  - package.json
  - packages/git/contracts/mutation-census.v1.json
  - test/event-store/verbs.test.mjs
  - test/intake/discovery.test.mjs
  - src/intake/discovery.mjs
  - packages/event-store/contracts/consumers.v1.json
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-route-annotations.json
  - packages/host-runtime/rust/src/catalog.rs
  - test/rust-host/command-routes.test.mjs
  - test/rust-host/fixtures/store-declaration-vectors.json
  - packages/holder-lock/contracts/lock-registry.v1.json
  - test/holder-lock/registry-contract.test.mjs
  - packages/agent-context-engine/rust/src/store.rs
  - packages/agent-context-engine/rust/tests/store.rs
  - packages/holder-lock/contracts/lock-registry.schema.v1.json
  - src/verbs/state/edit.mjs
  - test/rust-host/vectors/envelope/version.json
  - test/direct/fgos-merge.test.mjs
  - test/direct/fgos-edit.test.mjs
  - packages/git/rust/src/publication.rs
  - packages/git/rust/src/remote.rs
  - packages/git/rust/tests/publication.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/src/wal.rs
  - packages/git/rust/tests/wal.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/supervision/rust/tests/discussion_source.rs
  - scripts/check-decision-citation-drift.baseline.json
  - packages/event-store/rust/src/**
  - packages/event-store/rust/tests/**
  - test/docs/agents-doctrine-anchors.test.mjs
  - test/skills/fgos-supervisor-idle-lead.test.mjs
  - packages/convention/rust/src/operations.rs
  - packages/convention/rust/tests/**
keepOpen:
  - p-xz3rns7o52
source:
  - plans/discussions/ds-3in4yb5thk-work-item-record/DISCUSSION.md
  - plans/discussions/ds-ubqlutna6r-domain-agnostic-item-component/DISCUSSION.md
  - plans/discussions/ds-aj3jnoasai-merge-slot-hold-time/DISCUSSION.md
  - p-xz3rns7o52
created: 2026-11-25
---

# The work item record

**Rewritten 2026-12-05** by order D37 of `ds-3in4yb5thk` (set A of that discussion), which replaces this plan's
earlier design (ds-ubqlutna6r: a new `portfolio` component reading files with a cache per commit). That earlier title
was "Portfolio component: one domain-agnostic owner of a project's initiatives and phases". What stands from it and
what was rewritten is in "Prior art" below. Every choice cites a D-id of `ds-3in4yb5thk` (D) or an A-id of
`ds-ubqlutna6r` (A); none is reopened.

**Amended 2026-12-07** by D2 of `ds-aj3jnoasai` (owner order: this plan takes it, no new item): no portfolio write
makes its own commit on main. `fgos backlog add` stops landing the new row's file (it rides the next portfolio land
through the pending mechanism); plan and discussion status, claim and phase progress become store facts written
directly (D27 (1)), replacing this plan's narrower "imported at land from the files"; an exclusive cross-machine claim
keeps a compare-and-swap; D-ADR0082 items 1, 5, 6 and 7 are superseded by the new record. Criteria 14-17, phase 17,
and the edits of phases 4, 5, 7, 8, 9, 11, 13, 15 and 16 carry it. Tagged "(D2)" below.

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
- the `work-state` component row is renamed `work-item`, alias `work-state` and its decision kind kept (D34);
- (D2) no portfolio write makes its own commit on main: a new row's file rides the next portfolio land; a plan's
  status, `lead`, `host` and phase progress and a discussion's status, `planner` and `host` are facts of their artifact
  in the same store, written through the same door and rendered into frontmatter at the checkpoint land; an exclusive
  claim of a plan or a discussion across machines is a compare-and-swap on origin that commits nothing to main. Main
  then takes code and settled text only.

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
14. `[core]` (D2) `fgos backlog add` makes no commit on main; the new row is visible to every session on the machine
   at once (`fgos backlog show <id>`) and its file reaches main with the next portfolio land:
   `apps/fgos/tests/backlog_door.rs` `add_makes_no_commit` and `cargo test -p fgos-supervision --test land`
   `pending_row_rides_next_portfolio_land` (phases 8, 9).
15. `[core]` (D2) A plan's status, `lead`, `host` and phase progress and a discussion's status, `planner` and `host`
   are written as store facts with no commit on main per change, and frontmatter (and a plan's phase-table status
   column) is rendered at the checkpoint land: `apps/fgos/tests/backlog_door.rs` `artifact_fact_write_makes_no_commit`,
   `cargo test -p fgos-supervision --test land` `checkpoint_renders_artifact_facts`, and admission and planner claim
   read and write facts: `cargo test -p fgos-supervision --test wake` `admission_reads_ready_from_the_record`
   (phases 8, 9, 17).
16. `[core]` (D2) Two concurrent claims of one plan, from two machines (two clones of one bare origin), end with one
   holder, the other refused `held-other-machine:<host>`: `apps/fgos/tests/backlog_door.rs`
   `two_machine_claims_end_with_one_holder` (phase 8).
17. `[debt-ok]` (D2) Counted over one week after release (`git log origin/main --first-parent`, each commit classed by
   its paths, as `ds-aj3jnoasai` §3 row 19): commits on main that carry only `plans/` paths fall below 10% of the
   week of 2026-12-01 (928 of 973); written to `reports/main-traffic-week.md` by whoever closes the debt (phase 16
   records it as named debt if the week has not passed).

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
- (D2) Settled authored text (a plan's body and phase files when written, a settled DISCUSSION.md, specs, decisions)
  keeps landing on main once at its checkpoint; only facts leave main. Discussion rounds stay on the discussion's own
  branch. The merge-slot hold time is plan `261207-1357-branch-land-gates-outside-merge-slot`, not this plan.
- (D2) Taking over another machine's claim: today's `held-other-machine` has no takeover, and this plan adds none.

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
- **Reused for D2.** The pending-widen store (`packages/supervision/rust/src/pending.rs`, one file per entry under
  `.fgos/runtime/pending-widens`, written by `supervisor widen`, carried into `plan.md` by the next land and cleared
  after publish: "A widen no longer lands a plan commit of its own") grows a second entry kind, a pending portfolio
  file, instead of a copy (D2 constraint). The Git Remote port's plain push (`push_refs`,
  `packages/git/rust/src/remote.rs`: a non-force push, so a second creation of an existing ref is rejected as
  non-fast-forward) is the compare-and-swap of the claim; the Event Store already pushes `refs/fgos/events/<machine>`
  through the same port, so the claim needs no new grant. Admission's catch-up check (`admit` in
  `apps/fgos/src/wiring/supervision.rs`) and `claim_planner` keep their refusal vocabulary (`held-other-machine:<host>`,
  `held-claimed:<planner>`, `admission-plan-stale`).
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
- **`add` makes no commit (D2, replaces "`add` still lands its file").** `add` writes its facts as one `created`
  event and the row's file (prose, whose truth stays markdown, D24) as a pending portfolio file in the grown pending
  store; the view shows the row at once. The next land that touches the portfolio (any `plans/backlog/`,
  `plans/discussions/` or plan file, branch or paths) carries every pending row file into its commit, beside the
  checkpoint render, and clears the entries after it is published, exactly as widens are carried. A pending row never
  waits on its own land; if no portfolio land comes, it stays visible through the store.
- **Artifact facts written directly (D2, replaces "Artifact status facts").** A plan's `status`, `lead`, `host` and
  each phase row's status, and a discussion's `status`, `planner` and `host`, are facts of their artifact in the same
  store (D27 (1)), addressed as `plan:<dir>` and `discussion:<ds-id>`, written with `fgos backlog set` and read with
  `fgos backlog show|query`. The planner flips `ready` through the door; the lead records phase progress through it;
  admission writes `running`, `lead`, `host`, `base` through it. Frontmatter and the phase-table status column are
  renders, written into the next checkpoint land. The plan body, phase files and a settled DISCUSSION.md still land as
  text. A hand edit of those fields in a landed file is imported by the reverse load like any frontmatter edit.
- **Cross-machine claim (D2 constraint, replaces D-ADR0082 item 7).** The exclusion moves from "the land push under
  the slot" to a create-only claim ref on origin: `fgos backlog claim plan:<dir>|discussion:<ds-id> --holder <role>`
  pushes a parentless claim commit (holder role, machine, time) to `refs/fgos/claims/<kind>/<id>` with a plain,
  non-force push. The first push wins; a second machine's push is rejected non-fast-forward and the door reads the
  holder from the remote ref and refuses `held-other-machine:<host>` (same machine, other holder: `held-claimed:<role>`).
  On success the door writes the claim fact (`lead`/`planner`, `host`) as an event. A successor on the holder's own
  machine moves the ref forward with a child commit (a fast-forward push). The holder's machine deletes the ref when
  the artifact reaches `done` or `withdrawn`. The claim ref holds exclusion only; the facts live in the store (one
  authority each). Rejected: an Event Store claim event with a tie-break after sync (the store has no online
  coordinator, so two machines could both start a lead before they see each other), and keeping the plan.md push
  under the slot (a commit on main per claim, against D2).
- **Order on `land.rs` (D2 constraint).** Phase 9 edits `packages/supervision/rust/src/land.rs`, as do phase 2 of
  `261207-1357-branch-land-gates-outside-merge-slot` and phase 9 of `261205-1653-stabilize-speed-resources-and-flaky-tests`.
  Phase 9 here starts only after both are `done` on main (a per-phase precondition, not a `blockedBy`).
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
| the superseding decision record for D-ADR0082 §1, §6 (structured facts) and, by D2, items 1, 5, 6, 7 | work-state | narrative in the area spec's decision history; id minted in phase 15 |
| (D2) pending portfolio file: a new row's file waiting for the next portfolio land | supervision | grows `pending.rs`'s store with a second entry kind. overlaps the `add` door's own land: survivor: supervision; retired: the land step of `add_backlog_row` in `apps/fgos/src/wiring/portfolio.rs` |
| (D2) plan and discussion facts (status, `lead`/`planner`, `host`, phase status) in the record | work-state | facts of their artifact (D27 (1)). overlaps plan frontmatter as truth: survivor: work-state; retired: admission's `publish_edit` of `plan.md` and `claim_planner`'s frontmatter write in `apps/fgos/src/wiring/supervision.rs` |
| (D2) `fgos backlog claim` and its create-only claim ref on origin | write-door | the one door grows (L10); the push goes through the Git Remote port's `push_refs` (git row), no new port |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Rename the work-state row to work-item](phase-01-rename-authority-row.md) | - | packages/component-authority/model/components.yaml, docs/platform/architecture-map.md, docs/platform/README.md, docs/platform/component-boundary.md, `packages/git/contracts/mutation-census.v1.json` | 1 | done |
| 2 | [Phase-size warning in the plan contract](phase-02-phase-size-warning.md) | - | core/skills/_shared/plan-contract.md, scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/**, `packages/git/contracts/mutation-census.v1.json` | 2 | done |
| 3 | [Layer b/c in the domain registry; statusLabels retired](phase-03-registry-status-layers.md) | - | domains/coding/registry.yaml, domains/coding/compiled.json, domains/marketing/**, src/state/domain-registry.mjs, src/state/store.mjs, src/state/frontier.mjs, src/state/work.mjs, packages/herdr-fgos-common/rust/src/fgos.rs, test/state/domain-registry.test.mjs, test/state/status-category.test.mjs, test/e2e/fixture-marketing-domain.test.mjs, `src/workflow/definition.mjs`, `domains/coding/workflows/feature.yaml`, `domains/coding/workflows/bugfix.yaml`, `test/workflow/definition.test.mjs`, `package.json`, `packages/git/contracts/mutation-census.v1.json` | 3 | done |
| 4 | [Record contracts v2](phase-04-record-contracts.md) | 1, 3 | packages/work-item/contracts/**, packages/portfolio/**, packages/component-authority/model/contracts.yaml | 4 | done |
| 5 | [Core crate: facts, transitions, stages, mapping, checks, fold](phase-05-core-crate.md) | 4 | packages/work-item/rust/src/lib.rs, packages/work-item/rust/src/model/**, packages/work-item/rust/Cargo.toml, packages/work-item/rust/tests/model/**, Cargo.toml, Cargo.lock | 5 | done |
| 6 | [Queries over the view](phase-06-queries.md) | 5 | packages/work-item/rust/src/query/**, packages/work-item/rust/tests/query/**, packages/work-item/rust/benches/** | 6 | done |
| 7 | [Render and reverse-load diff](phase-07-render-and-diff.md) | 5 | packages/work-item/rust/src/render/**, packages/work-item/rust/tests/render/** | 6 | done |
| 8 | [The grown fgos backlog door](phase-08-backlog-door.md) | 6, 7 | apps/fgos/**, packages/host-runtime/contracts/command-manifest.json, packages/supervision/rust/src/pending.rs, `packages/event-store/contracts/consumers.v1.json`, `packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-route-annotations.json`, `packages/host-runtime/rust/src/catalog.rs`, `test/rust-host/command-routes.test.mjs`, `test/rust-host/fixtures/store-declaration-vectors.json`, `packages/holder-lock/contracts/lock-registry.v1.json`, `test/holder-lock/registry-contract.test.mjs`, `packages/agent-context-engine/rust/src/store.rs`, `packages/agent-context-engine/rust/tests/store.rs`, `packages/holder-lock/contracts/lock-registry.schema.v1.json` | 7 | done |
| 8b | [The `claim` verb over the Git Remote port](phase-08b-claim-verb.md) | 8 | apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/backlog_host.rs, apps/fgos/tests/backlog_door.rs, apps/fgos/src/cli_projector.rs, apps/fgos/src/routing.rs, packages/host-runtime/contracts/command-manifest.json, `packages/git/rust/src/publication.rs`, `packages/git/rust/src/remote.rs`, `packages/git/rust/tests/publication.rs`, `packages/git/rust/src/wal.rs`, `packages/git/rust/tests/wal.rs`, `packages/git/rust/tests/refs_remote.rs` | 9 | done |
| 9 | [Checkpoint render, pending rows and reverse load at land](phase-09-land-render-and-reverse-load.md) | 8 | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs, packages/convention/contracts/**, `packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs` | 8 | done |
| 10 | [Retire Work's item authority and goal verbs](phase-10-retire-work-authority.md) | 8 | src/state/**, src/cli/command-registry.mjs, bin/fgos.mjs, test/state/**, test/cli/**, test/e2e/**, test/node-files-baseline.txt, core/skills/_shared/owner-communication.md, changelog.d/261205-work-goal-and-item-verbs-retired.md, `test/event-store/verbs.test.mjs`, `test/intake/discovery.test.mjs`, `src/intake/discovery.mjs`, `src/verbs/state/edit.mjs`, `test/rust-host/vectors/envelope/version.json`, `test/direct/fgos-merge.test.mjs`, `test/direct/fgos-edit.test.mjs` | 8 | done |
| 11 | [Heads record their own facts](phase-11-holders-record-facts.md) | 8, 17 | core/skills/**, domains/coding/skills/**, core/instructions/writes-to-main.md, AGENTS.md, .fgos/instructions/**, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/**, src/session-host/head-grants.mjs, test/session-host/**, .agents/skills/**, plugins/fgOS/skills/**, .claude/skills/** | 11 | done |
| 12 | [Integration kit: schema and guide block](phase-12-integration-kit.md) | 8 | packages/work-item/contracts/backlog-door.v1.json, core/instructions/work-item-door.md, core/instructions/index.yaml, AGENTS.md, .fgos/instructions/** | 8 | done |
| 13 | [Initial load and the 298 frozen items](phase-13-initial-load-and-frozen-import.md) | 9, 10 | plans/backlog/**, plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md | 9 | done |
| 14 | [Closed items move to the archive](phase-14-closed-items-archive.md) | 13 | plans/backlog/**, plans/backlog-archive/**, plans/**/*.md, docs/**, `scripts/check-decision-citation-drift.baseline.json` | 10 | done |
| 15 | [Spec, decision record, changelog](phase-15-docs-and-decision.md) | 9, 10 | docs/platform/work-state/**, docs/platform/system-overview/spec.md, docs/decisions/index.md, docs/reading-map.md, docs/platform/supervision/spec.md, docs/platform/event-store/spec.md, changelog.d/261205-work-item-record.md | 9 | done |
| 18 | [Fewer spawned children on the query read path](phase-18-query-read-path.md) | 8 | apps/fgos/src/wiring/backlog_host.rs, apps/fgos/src/wiring/backlog_door.rs, apps/fgos/src/wiring/identity_log.rs, apps/fgos/tests/backlog_door.rs, `packages/event-store/rust/src/**`, `packages/event-store/rust/tests/**` | 11 | done |
| 16 | [Integration](phase-16-integration.md) | 11, 12, 14, 15, 17, 18 | plans/261125-2137-domain-agnostic-item-component/reports/**, `test/docs/agents-doctrine-anchors.test.mjs`, `test/skills/fgos-supervisor-idle-lead.test.mjs`, `packages/convention/contracts/**`, `test/scripts/convention-conformance.test.mjs`, `packages/convention/rust/src/operations.rs`, `packages/convention/rust/tests/**`, `docs/platform/convention/spec.md` | 12 | done |
| 17 | [Admission, planner claim and plan readers on the record](phase-17-admission-and-claims-on-the-record.md) | 8b, 9, 13 | packages/supervision/rust/src/portfolio.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/portfolio.rs, packages/supervision/rust/tests/wake.rs, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, `packages/supervision/rust/tests/discussion_source.rs` | 10 | done |

Phase 11's grants were answered by the owner on q-2ce655f3sc (2026-12-05: A, grant at head level); no phase waits
on an owner answer except phase 15's mint (Host steps).

Layering: the contracts (4) land before the crate (5); the crate's pure modules (5, 6, 7) land before the door that
wires them (8); the door before its land hook (9), the retirements (10) and the kit (12); the
imports (13) need the door and the land hook; the archive move (14) runs after the import, alone with `docs/**` in
its wave; the spec (15) runs beside the import and before the archive move. (D2) The readers and writers of plan and
discussion facts in supervision (17) switch to the record only after the land hook renders those facts (9) and the
initial load has put every current plan and discussion status into the store (13); the heads' instructions (11)
switch after them, so no head writes a fact that the supervisor does not yet read.

Hot files: `Cargo.toml`/`Cargo.lock` only phase 5. `packages/host-runtime/contracts/command-manifest.json` phase 8
only (phase 10 removes `goal` from the Node registry, whose manifest row the host regenerates; if it needs a manifest
edit the phase records it and does it, being alone on that file in wave 8). Generated skill renders: phases 2
(wave 2) and 11 (wave 11) only; phase 10 edits `core/skills/_shared/owner-communication.md` and therefore must not
run `build:skills` in wave 8 — it leaves the render to phase 11, or, if phase 11 is still parked, phase 16 runs
`npm run build:skills` once on the integrated tree. `apps/fgos/**`: phase 8 (wave 7), phase 9 (wave 8, two
files only) and phase 17 (wave 10, two files only). `AGENTS.md` and `.fgos/instructions/**`: phase 12 (wave 8) and
phase 11 (wave 11). `packages/supervision/rust/src/land.rs`: phase 9 only, after the two other plans' phases (see
"Order on `land.rs`"). `src/state/**`: phase 3 (wave 3) and phase 10 (wave 8). `docs/**`: phase 1 (three files, wave 1),
phase 15 (wave 9), phase 14 (wave 10). `plans/backlog/**`: phases 13 (wave 9), 14 (wave 10).
Waves 1-3 hold one phase each (1, 2, 3): their lands each widen `packages/git/contracts/mutation-census.v1.json`
(criterion 13), so no two of them may share a wave.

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
| ask the supervisor to hold admissions while phase 17 lands and the record becomes the plan-status truth (phase 17) | fgos supervisor raise --kind coordination-help --input <file> | lead |
| full gate on the integrated tree (phase 16) | fgos release check --worktree <path> | lead |

`fgos can-i identity mint d-adr` answers `ask` for every head today (no row): at phase 15 the lead's call files one
owner question carrying the argv, and only phase 15 waits on it. Every other argv answers `allow` for `lead`.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| new head grants: allow `fgos backlog set/link/import` and read rows `show/query` in `head-permissions.v1.json` (phase 11) | q-2ce655f3sc (answered 2026-12-05: A, grant at head level) |

Not beyond the rule, with the reverse path (D2): the claim refs `refs/fgos/claims/<kind>/<id>` on origin are pushed
through the existing Remote grant the Event Store already uses (no new grant); the reverse path is deleting those refs
on origin and restoring the plan.md admission write by `git revert` of phase 17. Also: the store writes of phases 8 and 13 are events on the machine ref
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
| (D2) A plan's status in the store and in its rendered frontmatter disagree between checkpoints, and a reader of the file acts on the stale one | high | phase 17 moves every supervision reader of plan and discussion status to the record (`rg -n "read_plan\|status_in" packages/supervision apps/fgos/src/wiring` names each); the check script and `fgos resource-check` keep reading files and only judge shape, so they tolerate a lagging render |
| (D2) Two machines both start a lead because the claim push and the admission are not one step | high | phase 8's `two_machine_claims_end_with_one_holder` and phase 17's `admission_starts_nothing_without_the_claim`: no session starts before the claim push succeeded |
| (D2) A pending row is lost if the machine dies before a portfolio land | medium | the row's facts are already an event on the machine ref (synced by the Event Store); phase 9's test `pending_row_rides_next_portfolio_land`; the store's view still shows the row, and `fgos backlog show` names a pending file |
| The archive move leaves a broken link | low | phase 14 runs a link check over `plans/` and `docs/` before and after; zero new broken links |

Rollback: each phase lands as its own commit set; `git revert` in reverse wave order. Store events are compensated
by later events or by retiring the stream (see Unattended run). Nothing outside the repository and the machine's
event ref changes.

## Outstanding questions

None
